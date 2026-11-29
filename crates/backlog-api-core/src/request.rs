use crate::{Error, HttpMethod, Result};
#[cfg(feature = "reqwest")]
use reqwest::Client as ReqwestClient;
use serde::Serialize;
use std::path::PathBuf;
use url::Url;

/// Header that carries the API key (<https://developer.nulab.com/ja/docs/backlog/auth/>).
pub const API_KEY_HEADER: &str = "backlog-api-key";

/// Joins an API path onto the base URL.
///
/// `Url::join` resolves `.` and `..` segments, including `%2e` spellings, segments separated
/// by `\`, and segments split by tab or newline characters (which the URL parser removes). A
/// path built from caller input could therefore reach a different resource than the one its
/// parts were checked against, so such paths are refused rather than normalized.
pub fn join_api_path(base_url: &Url, path: &str) -> Result<Url> {
    // Apply the URL parser's input cleanup first, so the segments checked are the ones it sees.
    let parsed_form: String = path
        .trim_matches(|c: char| c <= ' ')
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();
    let path_part = parsed_form.split(['?', '#']).next().unwrap_or_default();
    let has_dot_segment = path_part.split(['/', '\\']).any(|segment| {
        let segment = segment.to_ascii_lowercase().replace("%2e", ".");
        segment == "." || segment == ".."
    });
    if has_dot_segment {
        return Err(Error::UrlConstruction(format!(
            "path must not contain '.' or '..' segments: {path}"
        )));
    }
    Ok(base_url.join(path)?)
}

/// A request with its parameters already encoded.
///
/// [`IntoRequest::to_http_request`] and [`IntoRequest::into_request`] both convert this one value,
/// so a request sent through another HTTP client carries the same URL, headers and body as one
/// sent through reqwest.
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
    let serialized = {
        let mut pairs = url.query_pairs_mut();
        query
            .serialize(serde_urlencoded::Serializer::new(&mut pairs))
            .map(|_| ())
    };
    serialized.map_err(|error| Error::SerializationError(error.to_string()))?;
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

/// A trait for converting request parameters into a complete HTTP request.
///
/// This trait provides a unified interface for converting parameter types
/// into ready-to-execute requests, including URL path construction,
/// HTTP method selection, and body serialization.
///
pub trait IntoRequest {
    /// Returns the HTTP method for this request.
    fn method(&self) -> HttpMethod {
        HttpMethod::Get
    }

    /// Returns the URL path for this request.
    fn path(&self) -> String;

    /// Returns query parameters for GET/DELETE requests.
    fn to_query(&self) -> impl Serialize {
        &()
    }

    /// Returns form data for POST/PATCH requests.
    fn to_form(&self) -> impl Serialize {
        &()
    }

    /// Checks the parameters before the request is built. [`IntoRequest::to_http_request`] and
    /// `into_request` both call it, so neither path sends a request it rejects.
    fn validate_request(&self) -> Result<()> {
        Ok(())
    }

    /// Converts the parameter into an `http::Request`, for sending with an HTTP client other
    /// than reqwest. Parse the response with [`crate::parse_response`], or with
    /// [`crate::parse_no_content_response`] for an API that answers 204 No Content.
    ///
    /// The request carries no credentials: add the API key as the [`API_KEY_HEADER`] header or an
    /// OAuth token as `Authorization: Bearer <token>`, and do not follow a redirect to another
    /// origin with it, since the header would go along.
    ///
    /// # Arguments
    /// * `base_url` - The base URL for the API (e.g., `https://example.backlog.jp`)
    fn to_http_request(&self, base_url: &Url) -> Result<http::Request<Vec<u8>>> {
        encode_request(self, base_url)?.into_http_request()
    }

    /// Converts the parameter into a complete HTTP request.
    ///
    /// # Arguments
    /// * `client` - The reqwest client to use for building the request
    /// * `base_url` - The base URL for the API (e.g., "https://example.backlog.jp")
    ///
    /// Returns a ready-to-execute reqwest::Request object.
    #[cfg(feature = "reqwest")]
    fn into_request(self, client: &ReqwestClient, base_url: &Url) -> Result<reqwest::Request>
    where
        Self: Sized,
    {
        encode_request(&self, base_url)?.into_reqwest_request(client)
    }
}

/// A trait for converting request parameters into a download request.
///
/// Similar to IntoRequest but specifically designed for file download operations
/// that return binary data instead of JSON.
pub trait IntoDownloadRequest {
    /// Returns the URL path for this download request.
    fn path(&self) -> String;

    /// Converts the parameter into an `http::Request` GET for downloading, for sending with an
    /// HTTP client other than reqwest. Parse the response with [`crate::parse_download_response`].
    ///
    /// The request carries no credentials: add the API key as the [`API_KEY_HEADER`] header or an
    /// OAuth token as `Authorization: Bearer <token>`, and follow a redirect to another origin
    /// (user and team icons redirect to Nulab's account service) with a new request that carries
    /// none.
    ///
    /// # Arguments
    /// * `base_url` - The base URL for the API (e.g., `https://example.backlog.jp`)
    fn to_http_request(&self, base_url: &Url) -> Result<http::Request<Vec<u8>>> {
        encode_download_request(self, base_url)?.into_http_request()
    }

    /// Converts the parameter into a complete HTTP GET request for downloading.
    ///
    /// # Arguments
    /// * `client` - The reqwest client to use for building the request
    /// * `base_url` - The base URL for the API (e.g., "https://example.backlog.jp")
    ///
    /// Returns a ready-to-execute reqwest::Request object for file download.
    #[cfg(feature = "reqwest")]
    fn into_request(self, client: &ReqwestClient, base_url: &Url) -> Result<reqwest::Request>
    where
        Self: Sized,
    {
        encode_download_request(&self, base_url)?.into_reqwest_request(client)
    }
}

/// A trait for converting request parameters into an upload request.
///
/// Similar to IntoRequest but specifically designed for file upload operations
/// that use multipart/form-data encoding.
pub trait IntoUploadRequest {
    /// Returns the URL path for this upload request.
    fn path(&self) -> String;

    /// Returns the file path to upload.
    fn file_path(&self) -> &PathBuf;

    /// Returns the form field name for the file (default: "file").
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
    fn test_into_request_trait_compiles() {
        // This is a compilation test to ensure the trait is defined correctly
        #[allow(dead_code)]
        struct TestParams;

        impl IntoRequest for TestParams {
            fn path(&self) -> String {
                "/test".to_string()
            }
        }

        // If this compiles, the trait definition is correct
    }

    #[test]
    fn test_into_upload_request_trait_compiles() {
        use std::path::PathBuf;

        #[allow(dead_code)]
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

        // Test default implementations
        let params = TestUploadParams {
            file_path: PathBuf::from("/test/file.txt"),
        };

        assert_eq!(params.file_field_name(), "file");
        assert_eq!(params.additional_fields().len(), 0);
    }

    #[test]
    fn test_into_upload_request_with_custom_field_name() {
        use std::path::PathBuf;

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

            fn file_field_name(&self) -> &str {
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
        use std::path::PathBuf;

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
        assert!(request.body().is_empty());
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
        assert!(request.body().is_empty());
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
