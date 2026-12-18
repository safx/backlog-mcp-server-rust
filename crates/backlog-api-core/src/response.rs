use crate::{BacklogApiErrorResponse, Error, Result};
use serde::de::DeserializeOwned;
use std::borrow::Cow;

/// A type that represents a downloaded file's metadata and content.
#[derive(Debug, Clone)]
pub struct DownloadedFile {
    pub filename: String,
    pub content_type: String,
    pub bytes: bytes::Bytes,
}

/// Parses a Backlog error response, retaining the original text if decoding fails.
pub fn error_from_status(status: u16, body: String) -> Error {
    parse_error(status, Cow::Owned(body))
}

fn parse_error(status: u16, body: Cow<'_, str>) -> Error {
    let Ok(BacklogApiErrorResponse { errors }) = serde_json::from_str(&body) else {
        return Error::UnparseableErrorResponse {
            status,
            body: body.into_owned(),
        };
    };

    let mut errors_summary = String::new();
    for (index, error) in errors.iter().enumerate() {
        if index != 0 {
            errors_summary.push_str("; ");
        }
        errors_summary.push_str(&error.message);
    }
    Error::HttpStatus {
        status,
        errors,
        errors_summary,
    }
}

fn check_success(status: u16, body: &[u8]) -> Result<()> {
    if (200..300).contains(&status) {
        Ok(())
    } else {
        Err(parse_error(status, String::from_utf8_lossy(body)))
    }
}

/// Decodes a successful JSON response to [`crate::IntoRequest::to_http_request`].
///
/// # Errors
///
/// Returns the API error for non-2xx responses or [`Error::Json`] if the body
/// cannot be decoded as `T`. For a 204 response use [`parse_no_content_response`].
pub fn parse_response<T: DeserializeOwned>(status: u16, body: &[u8]) -> Result<T> {
    check_success(status, body)?;
    // Match the reqwest client's JsonResponse, including its last-value-wins
    // behavior for duplicate keys that direct deserialization into T may reject.
    let value: serde_json::Value = serde_json::from_slice(body)?;
    Ok(serde_json::from_value(value)?)
}

/// Accepts a 204 No Content response without inspecting its body.
///
/// # Errors
///
/// Returns [`Error::UnexpectedStatus`] for other 2xx responses and the API
/// error for non-2xx responses.
pub fn parse_no_content_response(status: u16, body: &[u8]) -> Result<()> {
    check_success(status, body)?;
    if status == 204 {
        Ok(())
    } else {
        Err(Error::UnexpectedStatus {
            status,
            body: String::from_utf8_lossy(body).into_owned(),
        })
    }
}

// A quoted filename takes precedence even when the extended form appears
// first. Preserve the raw extended value, including percent escapes.
fn download_filename(disposition: &str) -> Option<&str> {
    if let Some((_, quoted)) = disposition.split_once("filename=\"") {
        return quoted.split_once('"').map(|(name, _)| name);
    }
    disposition
        .split_once("filename*=UTF-8''")
        .map(|(_, name)| name)
}

/// Builds a [`DownloadedFile`] from a successful download response.
///
/// Missing or unreadable headers default to `downloaded_file` and
/// `application/octet-stream`.
///
/// # Errors
///
/// Returns the API error for non-2xx responses.
pub fn parse_download_response(
    status: u16,
    headers: &http::HeaderMap,
    body: bytes::Bytes,
) -> Result<DownloadedFile> {
    check_success(status, &body)?;

    let filename = headers
        .get(http::header::CONTENT_DISPOSITION)
        .and_then(|value| value.to_str().ok())
        .and_then(download_filename)
        .unwrap_or("downloaded_file");
    let content_type = headers
        .get(http::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("application/octet-stream");

    Ok(DownloadedFile {
        filename: filename.to_owned(),
        content_type: content_type.to_owned(),
        bytes: body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Deserialize, PartialEq)]
    struct Issue {
        id: u64,
    }

    #[test]
    fn test_parse_response_returns_body_on_success() {
        let issue: Issue = parse_response(200, br#"{"id": 1}"#).unwrap();
        assert_eq!(issue, Issue { id: 1 });
    }

    #[test]
    fn test_parse_response_accepts_duplicated_key_like_reqwest_client() {
        let issue: Issue = parse_response(200, br#"{"id": 1, "id": 2}"#).unwrap();
        assert_eq!(issue, Issue { id: 2 });
    }

    #[test]
    fn test_parse_response_parses_backlog_error_body() {
        let body =
            br#"{"errors":[{"message":"No such issue. (key:TEST-1)","code":6,"moreInfo":""}]}"#;
        let error = parse_response::<Issue>(404, body).unwrap_err();
        match error {
            Error::HttpStatus {
                status,
                errors,
                errors_summary,
            } => {
                assert_eq!(status, 404);
                assert_eq!(errors.len(), 1);
                assert_eq!(errors[0].code, 6);
                assert_eq!(errors_summary, "No such issue. (key:TEST-1)");
            }
            other => panic!("expected HttpStatus, got {other:?}"),
        }
    }

    #[test]
    fn test_parse_response_keeps_unparseable_error_body() {
        let error = parse_response::<Issue>(502, b"Bad Gateway").unwrap_err();
        match error {
            Error::UnparseableErrorResponse { status, body } => {
                assert_eq!(status, 502);
                assert_eq!(body, "Bad Gateway");
            }
            other => panic!("expected UnparseableErrorResponse, got {other:?}"),
        }
    }

    // All three response decoders must expose the same Backlog error as the client.
    fn response_errors(status: u16, body: &'static [u8]) -> [Error; 4] {
        [
            error_from_status(status, String::from_utf8_lossy(body).into_owned()),
            parse_response::<Issue>(status, body).unwrap_err(),
            parse_no_content_response(status, body).unwrap_err(),
            parse_download_response(
                status,
                &http::HeaderMap::new(),
                bytes::Bytes::from_static(body),
            )
            .unwrap_err(),
        ]
    }

    #[test]
    fn error_summaries_keep_empty_messages_order_and_details() {
        let body = br#"{"errors":[
            {"message":"","code":1,"moreInfo":""},
            {"message":"second","code":2,"moreInfo":null},
            {"message":"second","code":3,"moreInfo":"details"},
            {"message":"","code":4}
        ]}"#;
        for error in response_errors(400, body) {
            assert_eq!(
                error.to_string(),
                "Backlog API Error (HTTP 400): ; second; second; "
            );
            let Error::HttpStatus {
                status,
                errors,
                errors_summary,
            } = error
            else {
                panic!("unexpected error: {error:?}");
            };
            assert_eq!(status, 400);
            assert_eq!(errors_summary, "; second; second; ");
            assert_eq!(errors.len(), 4);
            assert_eq!(errors[0].more_info.as_deref(), Some(""));
            assert_eq!(errors[1].more_info, None);
            assert_eq!(errors[2].more_info.as_deref(), Some("details"));
            assert_eq!(errors[3].more_info, None);
            assert_eq!(errors[2].message, "second");
            assert_eq!(errors[2].code, 3);
        }
    }

    #[test]
    fn empty_error_array_still_yields_http_status() {
        for error in response_errors(300, br#"{"errors":[]}"#) {
            assert!(
                matches!(error, Error::HttpStatus {status: 300, errors, errors_summary}
                if errors.is_empty() && errors_summary.is_empty())
            );
        }
    }

    #[test]
    fn non_utf8_errors_use_lossy_text_before_parsing() {
        for error in response_errors(502, b"bad\xffbody") {
            assert!(
                matches!(error, Error::UnparseableErrorResponse { status: 502, body }
                if body == "bad\u{fffd}body")
            );
        }
        for error in response_errors(403, b"{\"errors\":[{\"code\":1,\"message\":\"a\xffb\"}]}") {
            assert!(matches!(error, Error::HttpStatus { errors_summary, .. }
                if errors_summary == "a\u{fffd}b"));
        }
    }

    #[test]
    fn success_statuses_depend_on_the_expected_response() {
        assert_eq!(
            parse_response::<Issue>(299, br#"{"id":9}"#).unwrap(),
            Issue { id: 9 }
        );
        assert!(matches!(
            parse_response::<Issue>(204, b""),
            Err(Error::Json(_))
        ));
        assert!(parse_no_content_response(204, b"ignored").is_ok());
        assert!(
            matches!(parse_no_content_response(299, b"\xff"), Err(Error::UnexpectedStatus {status: 299, body})
            if body == "\u{fffd}")
        );
    }

    #[test]
    fn test_parse_no_content_response_accepts_204() {
        assert!(parse_no_content_response(204, b"").is_ok());
    }

    #[test]
    fn test_parse_no_content_response_rejects_other_success_status() {
        let error = parse_no_content_response(200, b"{}").unwrap_err();
        assert!(
            matches!(error, Error::UnexpectedStatus { status: 200, .. }),
            "got {error:?}"
        );
    }

    #[test]
    fn test_parse_no_content_response_parses_backlog_error_body() {
        let body = br#"{"errors":[{"message":"No such star.","code":6,"moreInfo":""}]}"#;
        let error = parse_no_content_response(404, body).unwrap_err();
        assert!(
            matches!(error, Error::HttpStatus { status: 404, .. }),
            "got {error:?}"
        );
    }

    fn download_headers(
        content_disposition: Option<&str>,
        content_type: Option<&str>,
    ) -> http::HeaderMap {
        let mut headers = http::HeaderMap::new();
        if let Some(value) = content_disposition {
            headers.insert(
                http::header::CONTENT_DISPOSITION,
                http::HeaderValue::from_str(value).unwrap(),
            );
        }
        if let Some(value) = content_type {
            headers.insert(
                http::header::CONTENT_TYPE,
                http::HeaderValue::from_str(value).unwrap(),
            );
        }
        headers
    }

    #[test]
    fn test_parse_download_response_reads_quoted_filename_and_type() {
        let headers = download_headers(Some("attachment; filename=\"a b.png\""), Some("image/png"));
        let file =
            parse_download_response(200, &headers, bytes::Bytes::from_static(b"png")).unwrap();
        assert_eq!(file.filename, "a b.png");
        assert_eq!(file.content_type, "image/png");
        assert_eq!(file.bytes.as_ref(), b"png");
    }

    #[test]
    fn test_parse_download_response_reads_extended_filename() {
        let headers = download_headers(Some("attachment; filename*=UTF-8''report.pdf"), None);
        let file = parse_download_response(200, &headers, bytes::Bytes::new()).unwrap();
        assert_eq!(file.filename, "report.pdf");
        assert_eq!(file.content_type, "application/octet-stream");
    }

    #[test]
    fn download_names_preserve_quoted_precedence_and_raw_extended_values() {
        for (disposition, expected) in [
            (
                r#"attachment; filename*=UTF-8''first; filename="second"; size=3"#,
                "second",
            ),
            (r#"attachment; filename="""#, ""),
            (
                r#"attachment; filename="unterminated; filename*=UTF-8''other"#,
                "downloaded_file",
            ),
            (
                "attachment; filename*=UTF-8''a%20b.txt; size=3",
                "a%20b.txt; size=3",
            ),
            ("attachment; filename=unquoted", "downloaded_file"),
        ] {
            let headers = download_headers(Some(disposition), None);
            let file = parse_download_response(206, &headers, bytes::Bytes::new()).unwrap();
            assert_eq!(file.filename, expected, "{disposition}");
        }
    }

    #[test]
    fn non_text_download_headers_use_defaults() {
        let mut headers = http::HeaderMap::new();
        for name in [
            http::header::CONTENT_DISPOSITION,
            http::header::CONTENT_TYPE,
        ] {
            headers.insert(name, http::HeaderValue::from_bytes(b"\xff").unwrap());
        }
        let file = parse_download_response(200, &headers, bytes::Bytes::new()).unwrap();
        assert_eq!(file.filename, "downloaded_file");
        assert_eq!(file.content_type, "application/octet-stream");
    }

    #[test]
    fn test_parse_download_response_defaults_filename() {
        let file =
            parse_download_response(200, &http::HeaderMap::new(), bytes::Bytes::new()).unwrap();
        assert_eq!(file.filename, "downloaded_file");
    }

    #[test]
    fn test_parse_download_response_parses_backlog_error_body() {
        let body = br#"{"errors":[{"message":"No such attachment.","code":6,"moreInfo":""}]}"#;
        let error = parse_download_response(
            404,
            &http::HeaderMap::new(),
            bytes::Bytes::from_static(body),
        )
        .unwrap_err();
        assert!(
            matches!(error, Error::HttpStatus { status: 404, .. }),
            "got {error:?}"
        );
    }

    #[test]
    fn test_parse_response_reports_invalid_json_on_success() {
        let error = parse_response::<Issue>(200, b"not json").unwrap_err();
        assert!(matches!(error, Error::Json(_)), "got {error:?}");
    }
}
