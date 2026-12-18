use crate::{Error, HttpMethod, Result};
#[cfg(feature = "reqwest")]
use reqwest::Client as ReqwestClient;
use serde::Serialize;
use std::{borrow::Cow, path::PathBuf};
use url::Url;

/// Header that carries the API key (<https://developer.nulab.com/ja/docs/backlog/auth/>).
pub const API_KEY_HEADER: &str = "backlog-api-key";

/// Joins an API path onto the base URL.
///
/// # Errors
///
/// Returns [`Error::UrlConstruction`] for `.` and `..` segments that `Url::join`
/// would resolve to a different path, or [`Error::Url`] if joining fails.
pub fn join_api_path(base_url: &Url, path: &str) -> Result<Url> {
    if has_dot_segment(path) {
        return Err(Error::UrlConstruction(format!(
            "path must not contain '.' or '..' segments: {path}"
        )));
    }
    Ok(base_url.join(path)?)
}

fn has_dot_segment(path: &str) -> bool {
    const IGNORED: [char; 3] = ['\t', '\n', '\r'];

    // Match the URL parser's input cleanup, but always join the original path.
    // Trim the whole input before separating the query and fragment.
    let input = path.trim_matches(|c: char| c <= ' ');
    let path = input.split_once(['?', '#']).map_or(input, |(path, _)| path);
    let path = if path.contains(IGNORED) {
        Cow::Owned(path.replace(IGNORED, ""))
    } else {
        Cow::Borrowed(path)
    };

    // For HTTP URLs the parser treats backslashes as path separators too.
    path.split(['/', '\\']).any(|segment| {
        matches!(segment, "." | "..")
            || segment.eq_ignore_ascii_case("%2e")
            || segment.eq_ignore_ascii_case(".%2e")
            || segment.eq_ignore_ascii_case("%2e.")
            || segment.eq_ignore_ascii_case("%2e%2e")
    })
}

/// A request with its parameters already encoded.
///
/// Both HTTP backends use the same URL, headers and body.
/// A missing body is distinct from an explicitly empty form in `reqwest`.
struct EncodedRequest {
    method: http::Method,
    url: Url,
    headers: http::HeaderMap,
    body: Option<Vec<u8>>,
}

impl EncodedRequest {
    fn into_http_request(self) -> Result<http::Request<Vec<u8>>> {
        let mut request = http::Request::builder()
            .method(self.method)
            .uri(self.url.as_str())
            .body(self.body.unwrap_or_default())
            .map_err(|error| Error::RequestBuild(error.to_string()))?;
        *request.headers_mut() = self.headers;
        Ok(request)
    }

    #[cfg(feature = "reqwest")]
    fn into_reqwest_request(self, client: &ReqwestClient) -> Result<reqwest::Request> {
        let mut builder = client.request(self.method, self.url).headers(self.headers);
        if let Some(body) = self.body {
            builder = builder.body(body);
        }
        Ok(builder.build()?)
    }
}

/// Appends `query` to `url` the way reqwest's `RequestBuilder::query` does, including dropping
/// the `?` when the query is empty.
fn append_query(url: &mut Url, query: &impl Serialize) -> Result<()> {
    {
        let mut pairs = url.query_pairs_mut();
        query
            .serialize(serde_urlencoded::Serializer::new(&mut pairs))
            .map_err(|error| Error::SerializationError(error.to_string()))?;
    }
    if url.query() == Some("") {
        url.set_query(None);
    }
    Ok(())
}

fn encode_request<P: IntoRequest + ?Sized>(params: &P, base_url: &Url) -> Result<EncodedRequest> {
    params.validate_request()?;
    let mut url = join_api_path(base_url, &params.path())?;
    let method = params.method();
    let mut headers = http::HeaderMap::new();
    headers.insert(
        http::header::ACCEPT,
        http::HeaderValue::from_static("application/json"),
    );
    let body = match method {
        HttpMethod::Get => {
            append_query(&mut url, &params.to_query())?;
            None
        }
        HttpMethod::Delete | HttpMethod::Post | HttpMethod::Put | HttpMethod::Patch => {
            let form = serde_urlencoded::to_string(params.to_form())
                .map_err(|error| Error::SerializationError(error.to_string()))?;
            headers.insert(
                http::header::CONTENT_TYPE,
                http::HeaderValue::from_static("application/x-www-form-urlencoded"),
            );
            Some(form.into_bytes())
        }
    };
    Ok(EncodedRequest {
        method: method.to_http_method(),
        url,
        headers,
        body,
    })
}

fn encode_download_request<P: IntoDownloadRequest + ?Sized>(
    params: &P,
    base_url: &Url,
) -> Result<EncodedRequest> {
    Ok(EncodedRequest {
        method: http::Method::GET,
        url: join_api_path(base_url, &params.path())?,
        headers: http::HeaderMap::new(),
        body: None,
    })
}

/// Builds a Backlog API request with a query for GET or a form body for other methods.
pub trait IntoRequest {
    /// Returns the HTTP method. The default is GET.
    fn method(&self) -> HttpMethod {
        HttpMethod::Get
    }

    /// Returns the URL path for this request.
    fn path(&self) -> String;

    /// Returns the query parameters to append to GET requests.
    fn to_query(&self) -> impl Serialize {
        &()
    }

    /// Returns the form body for POST, PUT, PATCH and DELETE requests.
    fn to_form(&self) -> impl Serialize {
        &()
    }

    /// Checks the parameters before either request builder constructs the URL.
    ///
    /// # Errors
    ///
    /// Implementations can reject invalid parameters. The default accepts all values.
    fn validate_request(&self) -> Result<()> {
        Ok(())
    }

    /// Builds an [`http::Request`] against `base_url`. Parse the response with
    /// [`crate::parse_response`] or [`crate::parse_no_content_response`].
    ///
    /// This method does not attach credentials. Set [`API_KEY_HEADER`] for an API key
    /// or `Authorization: Bearer <token>` for OAuth. Never forward credentials
    /// when following a redirect to another origin.
    ///
    /// # Errors
    ///
    /// Returns an error if validation, URL construction, parameter serialization
    /// or request building fails.
    fn to_http_request(&self, base_url: &Url) -> Result<http::Request<Vec<u8>>> {
        encode_request(self, base_url)?.into_http_request()
    }

    /// Builds a [`reqwest::Request`] using the same encoding as [`Self::to_http_request`].
    ///
    /// # Errors
    ///
    /// Returns an error if validation, URL construction, parameter serialization
    /// or request building fails.
    #[cfg(feature = "reqwest")]
    fn into_request(self, client: &ReqwestClient, base_url: &Url) -> Result<reqwest::Request>
    where
        Self: Sized,
    {
        encode_request(&self, base_url)?.into_reqwest_request(client)
    }
}

/// Builds a GET request for a binary download.
pub trait IntoDownloadRequest {
    /// Returns the URL path for this download request.
    fn path(&self) -> String;

    /// Builds an [`http::Request`] against `base_url`. Parse the response with
    /// [`crate::parse_download_response`].
    ///
    /// Attach credentials as described in [`IntoRequest::to_http_request`].
    /// For redirects to another origin, such as user and team icon downloads,
    /// create a new request without credentials.
    ///
    /// # Errors
    ///
    /// Returns an error if URL construction or request building fails.
    fn to_http_request(&self, base_url: &Url) -> Result<http::Request<Vec<u8>>> {
        encode_download_request(self, base_url)?.into_http_request()
    }

    /// Builds a [`reqwest::Request`] for a binary download.
    ///
    /// # Errors
    ///
    /// Returns an error if URL construction or request building fails.
    #[cfg(feature = "reqwest")]
    fn into_request(self, client: &ReqwestClient, base_url: &Url) -> Result<reqwest::Request>
    where
        Self: Sized,
    {
        encode_download_request(&self, base_url)?.into_reqwest_request(client)
    }
}

/// Supplies the file and additional fields for a `multipart/form-data` upload.
pub trait IntoUploadRequest {
    /// Returns the URL path for this upload request.
    fn path(&self) -> String;

    /// Returns the file path to upload.
    fn file_path(&self) -> &PathBuf;

    /// Returns the form field name for the file. The default is `file`.
    fn file_field_name(&self) -> &str {
        "file"
    }

    /// Returns additional form fields to include in the multipart request.
    fn additional_fields(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_request_is_a_get_without_query_or_body() -> Result<()> {
        struct TestParams;

        impl IntoRequest for TestParams {
            fn path(&self) -> String {
                "/test".to_owned()
            }
        }

        let request = TestParams.to_http_request(&base_url())?;
        assert_eq!(request.method(), http::Method::GET);
        assert_eq!(request.uri(), "https://example.backlog.jp/test");
        assert_eq!(request.body(), b"");
        #[cfg(feature = "reqwest")]
        assert!(
            TestParams
                .into_request(&ReqwestClient::new(), &base_url())?
                .body()
                .is_none()
        );
        Ok(())
    }

    #[test]
    fn upload_defaults_to_file_without_extra_fields() {
        struct TestUploadParams {
            file_path: PathBuf,
        }

        impl IntoUploadRequest for TestUploadParams {
            fn path(&self) -> String {
                "/test/upload".to_string()
            }

            fn file_path(&self) -> &PathBuf {
                &self.file_path
            }
        }

        let params = TestUploadParams {
            file_path: PathBuf::from("/test/file.txt"),
        };

        assert_eq!(params.file_path(), std::path::Path::new("/test/file.txt"));
        assert_eq!(params.file_field_name(), "file");
        assert_eq!(params.additional_fields(), []);
    }

    #[test]
    fn test_into_upload_request_with_custom_field_name() {
        struct CustomUploadParams {
            file_path: PathBuf,
        }

        impl IntoUploadRequest for CustomUploadParams {
            fn path(&self) -> String {
                "/custom/upload".to_string()
            }

            fn file_path(&self) -> &PathBuf {
                &self.file_path
            }

            fn file_field_name(&self) -> &'static str {
                "custom_file"
            }
        }

        let params = CustomUploadParams {
            file_path: PathBuf::from("/test/custom.txt"),
        };

        assert_eq!(params.file_field_name(), "custom_file");
    }

    #[test]
    fn test_into_upload_request_with_additional_fields() {
        struct UploadWithMetadata {
            file_path: PathBuf,
            description: String,
        }

        impl IntoUploadRequest for UploadWithMetadata {
            fn path(&self) -> String {
                "/metadata/upload".to_string()
            }

            fn file_path(&self) -> &PathBuf {
                &self.file_path
            }

            fn additional_fields(&self) -> Vec<(String, String)> {
                vec![
                    ("description".to_string(), self.description.clone()),
                    ("type".to_string(), "document".to_string()),
                ]
            }
        }

        let params = UploadWithMetadata {
            file_path: PathBuf::from("/test/doc.pdf"),
            description: "Test document".to_string(),
        };

        let fields = params.additional_fields();
        assert_eq!(fields.len(), 2);
        assert_eq!(
            fields[0],
            ("description".to_string(), "Test document".to_string())
        );
        assert_eq!(fields[1], ("type".to_string(), "document".to_string()));
    }

    struct ListParams {
        ids: Vec<u32>,
    }

    impl IntoRequest for ListParams {
        fn path(&self) -> String {
            "/api/v2/items".to_string()
        }

        fn to_query(&self) -> impl Serialize {
            self.ids
                .iter()
                .map(|id| ("id[]".to_string(), id.to_string()))
                .collect::<Vec<_>>()
        }
    }

    struct AddParams {
        name: String,
    }

    impl IntoRequest for AddParams {
        fn method(&self) -> HttpMethod {
            HttpMethod::Post
        }

        fn path(&self) -> String {
            "/api/v2/items".to_string()
        }

        fn to_form(&self) -> impl Serialize {
            vec![("name".to_string(), self.name.clone())]
        }
    }

    struct EmptyIdsParams;

    impl IntoRequest for EmptyIdsParams {
        fn path(&self) -> String {
            "/api/v2/items".to_string()
        }

        fn validate_request(&self) -> Result<()> {
            Err(Error::Validation(backlog_core::Error::InvalidParameter(
                "ids must not be empty".to_string(),
            )))
        }
    }

    struct TraversalParams;

    impl IntoRequest for TraversalParams {
        fn path(&self) -> String {
            "/api/v2/projects/../admin".to_string()
        }
    }

    struct IconParams;

    impl IntoDownloadRequest for IconParams {
        fn path(&self) -> String {
            "/api/v2/users/1/icon".to_string()
        }
    }

    fn base_url() -> Url {
        Url::parse("https://example.backlog.jp").unwrap()
    }

    #[test]
    fn test_to_http_request_encodes_array_query() {
        let request = ListParams { ids: vec![1, 2] }
            .to_http_request(&base_url())
            .unwrap();

        assert_eq!(request.method(), http::Method::GET);
        assert_eq!(
            request.uri(),
            "https://example.backlog.jp/api/v2/items?id%5B%5D=1&id%5B%5D=2"
        );
        assert_eq!(request.headers()[http::header::ACCEPT], "application/json");
        assert!(request.headers().get(http::header::CONTENT_TYPE).is_none());
        assert_eq!(request.body(), b"");
    }

    #[test]
    fn test_to_http_request_omits_empty_query() {
        let request = ListParams { ids: vec![] }
            .to_http_request(&base_url())
            .unwrap();

        assert_eq!(request.uri(), "https://example.backlog.jp/api/v2/items");
    }

    #[test]
    fn test_to_http_request_encodes_form_body() {
        let request = AddParams {
            name: "a b&c".to_string(),
        }
        .to_http_request(&base_url())
        .unwrap();

        assert_eq!(request.method(), http::Method::POST);
        assert_eq!(request.uri(), "https://example.backlog.jp/api/v2/items");
        assert_eq!(
            request.headers()[http::header::CONTENT_TYPE],
            "application/x-www-form-urlencoded"
        );
        assert_eq!(request.body().as_slice(), b"name=a+b%26c");
    }

    #[test]
    fn join_api_path_checks_the_segments_seen_by_the_url_parser() {
        for segment in [".", "%2e", "%2E"] {
            for second in ["", ".", "%2e", "%2E"] {
                let path = format!("/projects/foo/{segment}{second}/files");
                let error = join_api_path(&base_url(), &path).unwrap_err();
                assert!(matches!(error, Error::UrlConstruction(message)
                    if message == format!("path must not contain '.' or '..' segments: {path}")));
            }
        }
        for path in [
            " \u{1}../a",
            "/a/.. \0",
            "/a/%\t2e.\r/b",
            "/a/.\n./b",
            r"/a\%2E.\b",
            "/a/..?x=1",
            "/a/.#section",
        ] {
            assert!(
                matches!(
                    join_api_path(&base_url(), path),
                    Err(Error::UrlConstruction(_))
                ),
                "{path:?}"
            );
        }
    }

    #[test]
    fn join_api_path_accepts_dotted_names_and_ignores_query_and_fragment() -> Result<()> {
        for path in [
            "/.hidden/a.b/.../..suffix",
            "/%252E/%2e%2E%2e",
            "/a?key=/../b",
            "/a#/../b",
            "/a/..%20",
            "/a/b//c/",
        ] {
            let url = join_api_path(&base_url(), path)?;
            assert_eq!(url.as_str(), format!("https://example.backlog.jp{path}"));
        }
        assert_eq!(join_api_path(&base_url(), "/a/\tx\ny\r")?.path(), "/a/xy");
        Ok(())
    }

    #[test]
    fn only_get_appends_query_pairs_to_the_existing_url() -> Result<()> {
        struct Params(HttpMethod);

        impl IntoRequest for Params {
            fn method(&self) -> HttpMethod {
                self.0
            }

            fn path(&self) -> String {
                "/items?existing=1".to_owned()
            }

            fn to_query(&self) -> impl Serialize {
                [("id[]", "2"), ("id[]", "2"), ("text", "")]
            }

            fn to_form(&self) -> impl Serialize {
                [("tag[]", "a+b"), ("tag[]", "b c"), ("name", "")]
            }
        }

        #[cfg(feature = "reqwest")]
        let client = ReqwestClient::new();
        for method in [
            HttpMethod::Get,
            HttpMethod::Post,
            HttpMethod::Put,
            HttpMethod::Patch,
            HttpMethod::Delete,
        ] {
            let params = Params(method);
            let request = params.to_http_request(&base_url())?;
            assert_eq!(request.method(), method.to_http_method());
            assert_eq!(request.headers()[http::header::ACCEPT], "application/json");
            if method == HttpMethod::Get {
                assert_eq!(
                    request.uri().query(),
                    Some("existing=1&id%5B%5D=2&id%5B%5D=2&text=")
                );
                assert_eq!(request.body(), b"");
            } else {
                assert_eq!(request.uri().query(), Some("existing=1"));
                assert_eq!(request.body(), b"tag%5B%5D=a%2Bb&tag%5B%5D=b+c&name=");
                assert_eq!(
                    request.headers()[http::header::CONTENT_TYPE],
                    "application/x-www-form-urlencoded"
                );
            }
            #[cfg(feature = "reqwest")]
            assert_same_request(&request, &params.into_request(&client, &base_url())?);
        }
        Ok(())
    }

    #[test]
    fn test_to_http_request_refuses_dot_segments() {
        let result = TraversalParams.to_http_request(&base_url());

        assert!(
            matches!(result, Err(Error::UrlConstruction(_))),
            "got {result:?}"
        );
    }

    #[test]
    fn test_to_http_request_runs_validate_request() {
        let result = EmptyIdsParams.to_http_request(&base_url());

        assert!(
            matches!(result, Err(Error::Validation(_))),
            "got {result:?}"
        );
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn test_into_request_runs_validate_request() {
        let result = EmptyIdsParams.into_request(&reqwest::Client::new(), &base_url());

        assert!(
            matches!(result, Err(Error::Validation(_))),
            "got {result:?}"
        );
    }

    #[test]
    fn test_download_to_http_request_is_a_bare_get() {
        let request = IconParams.to_http_request(&base_url()).unwrap();

        assert_eq!(request.method(), http::Method::GET);
        assert_eq!(
            request.uri(),
            "https://example.backlog.jp/api/v2/users/1/icon"
        );
        assert!(request.headers().is_empty());
        assert_eq!(request.body(), b"");
    }

    #[cfg(feature = "reqwest")]
    fn assert_same_request(
        http_request: &http::Request<Vec<u8>>,
        reqwest_request: &reqwest::Request,
    ) {
        assert_eq!(http_request.method(), reqwest_request.method());
        assert_eq!(
            http_request.uri().to_string(),
            reqwest_request.url().as_str()
        );
        assert_eq!(http_request.headers(), reqwest_request.headers());
        let reqwest_body = reqwest_request
            .body()
            .and_then(|body| body.as_bytes())
            .unwrap_or_default();
        assert_eq!(http_request.body().as_slice(), reqwest_body);
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn test_to_http_request_encodes_like_reqwest_builder() {
        let client = reqwest::Client::new();

        let list = ListParams { ids: vec![1, 2] };
        let expected = client
            .get(join_api_path(&base_url(), &list.path()).unwrap())
            .header("Accept", "application/json")
            .query(&list.to_query())
            .build()
            .unwrap();
        assert_same_request(&list.to_http_request(&base_url()).unwrap(), &expected);

        let add = AddParams {
            name: "a b&c".to_string(),
        };
        let expected = client
            .post(join_api_path(&base_url(), &add.path()).unwrap())
            .header("Accept", "application/json")
            .form(&add.to_form())
            .build()
            .unwrap();
        assert_same_request(&add.to_http_request(&base_url()).unwrap(), &expected);
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn test_into_request_matches_to_http_request() {
        let client = reqwest::Client::new();

        let http_request = ListParams { ids: vec![1, 2] }
            .to_http_request(&base_url())
            .unwrap();
        let reqwest_request = ListParams { ids: vec![1, 2] }
            .into_request(&client, &base_url())
            .unwrap();
        assert_same_request(&http_request, &reqwest_request);

        let http_request = IconParams.to_http_request(&base_url()).unwrap();
        let reqwest_request = IconParams.into_request(&client, &base_url()).unwrap();
        assert_same_request(&http_request, &reqwest_request);
    }
}
