use crate::{BacklogApiErrorResponse, Error, Result};
use serde::de::DeserializeOwned;

/// A type that represents a downloaded file's metadata and content.
#[derive(Debug, Clone)]
pub struct DownloadedFile {
    pub filename: String,
    pub content_type: String,
    pub bytes: bytes::Bytes,
}

/// Turns the body of a non-2xx response into an error, parsing Backlog's error body when there
/// is one.
pub fn error_from_status(status: u16, body: String) -> Error {
    match serde_json::from_str::<BacklogApiErrorResponse>(&body) {
        Ok(parsed_errors) => {
            let summary = parsed_errors
                .errors
                .iter()
                .map(|e| e.message.clone())
                .collect::<Vec<String>>()
                .join("; ");
            Error::HttpStatus {
                status,
                errors: parsed_errors.errors,
                errors_summary: summary,
            }
        }
        Err(_) => Error::UnparseableErrorResponse { status, body },
    }
}

/// Parses the JSON response to a request built by
/// [`IntoRequest::to_http_request`](crate::IntoRequest::to_http_request): the body as `T` on a
/// 2xx status, otherwise Backlog's error.
pub fn parse_response<T: DeserializeOwned>(status: u16, body: &[u8]) -> Result<T> {
    if !(200..300).contains(&status) {
        return Err(error_from_status(
            status,
            String::from_utf8_lossy(body).into_owned(),
        ));
    }
    // Through `Value` like the reqwest client's `JsonResponse`: deserializing the bytes directly
    // would reject bodies it accepts, such as ones with a duplicated key.
    let value: serde_json::Value = serde_json::from_slice(body)?;
    Ok(serde_json::from_value(value)?)
}

/// Parses the response to a request built by
/// [`IntoRequest::to_http_request`](crate::IntoRequest::to_http_request) for an API that answers
/// 204 No Content, where [`parse_response`] would fail on the empty body.
pub fn parse_no_content_response(status: u16, body: &[u8]) -> Result<()> {
    let body_text = || String::from_utf8_lossy(body).into_owned();
    match status {
        204 => Ok(()),
        200..=299 => Err(Error::UnexpectedStatus {
            status,
            body: body_text(),
        }),
        _ => Err(error_from_status(status, body_text())),
    }
}

/// Builds the [`DownloadedFile`] from the response to a request built by
/// [`IntoDownloadRequest::to_http_request`](crate::IntoDownloadRequest::to_http_request).
pub fn parse_download_response(
    status: u16,
    headers: &http::HeaderMap,
    body: bytes::Bytes,
) -> Result<DownloadedFile> {
    if !(200..300).contains(&status) {
        return Err(error_from_status(
            status,
            String::from_utf8_lossy(&body).into_owned(),
        ));
    }

    // Extract filename from Content-Disposition
    let filename = headers
        .get(http::header::CONTENT_DISPOSITION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| {
            // Simple parser for `filename="name.ext"` or `filename*=UTF-8''name.ext`
            if let Some(start) = value.find("filename=\"") {
                let remainder = &value[start + 10..];
                remainder.find('"').map(|end| remainder[..end].to_string())
            } else if let Some(start) = value.find("filename*=UTF-8''") {
                let remainder = &value[start + 17..];
                // This doesn't handle URL decoding, but it's a start
                Some(remainder.to_string())
            } else {
                None
            }
        })
        .unwrap_or_else(|| "downloaded_file".to_string()); // Default filename

    // Extract Content-Type
    let content_type = headers
        .get(http::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("application/octet-stream") // Default content type
        .to_string();

    Ok(DownloadedFile {
        filename,
        content_type,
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
