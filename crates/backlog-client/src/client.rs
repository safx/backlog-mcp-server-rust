use backlog_api_core::{
    API_KEY_HEADER, DownloadedFile, Error as ApiError, IntoDownloadRequest, IntoRequest,
    IntoUploadRequest, Result, error_from_status, join_api_path, parse_download_response,
    parse_no_content_response,
};
use reqwest::header::LOCATION;
use std::time::Duration;
use tokio::fs;
use url::Url;

/// Same limit as reqwest's default policy.
const MAX_REDIRECTS: usize = 10;

/// Follows redirects only within the origin of the first request.
///
/// On a cross-origin redirect reqwest drops only the standard credential headers
/// (`Authorization`, `Cookie`, ...), so the API key header would be sent to the other host.
/// [`Client::download_file`] follows a stopped redirect itself, without credentials.
fn redirect_policy() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|attempt| {
        let same_origin = attempt
            .previous()
            .first()
            .is_some_and(|first| first.origin() == attempt.url().origin());
        if !same_origin {
            attempt.stop()
        } else if attempt.previous().len() > MAX_REDIRECTS {
            attempt.error("too many redirects")
        } else {
            attempt.follow()
        }
    })
}

/// Timeout for establishing a TCP/TLS connection.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Idle read timeout: aborts if no bytes are read for this long, but does not
/// cap total transfer time, so large attachment downloads are not affected.
const READ_TIMEOUT: Duration = Duration::from_secs(30);

fn http_client(redirect: reqwest::redirect::Policy) -> reqwest::Result<reqwest::Client> {
    reqwest::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .read_timeout(READ_TIMEOUT)
        .redirect(redirect)
        .build()
}

/// The target of a redirect that [`redirect_policy`] stopped because it leaves the origin.
fn cross_origin_redirect(response: &reqwest::Response) -> Option<Url> {
    if !matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
        return None;
    }
    let location = response.headers().get(LOCATION)?.to_str().ok()?;
    let target = response.url().join(location).ok()?;
    (target.origin() != response.url().origin()).then_some(target)
}

/// Turns a non-2xx response into an error, parsing Backlog's error body when there is one.
async fn error_for_status(response: reqwest::Response) -> Result<reqwest::Response> {
    if response.status().is_success() {
        return Ok(response);
    }
    let status = response.status().as_u16();
    let error_body_text = response
        .text()
        .await
        .unwrap_or_else(|e| format!("Failed to read error body: {e}"));
    Err(error_from_status(status, error_body_text))
}

/// A trait for converting HTTP responses into different output types
pub trait IntoResponse {
    type Output;

    /// Convert a reqwest::Response into the desired output type
    #[allow(clippy::wrong_self_convention)]
    fn from_response(
        self,
        response: reqwest::Response,
    ) -> impl std::future::Future<Output = Result<Self::Output>> + Send;
}

/// A marker type to indicate JSON response deserialization
#[derive(Debug)]
pub struct JsonResponse<T>(std::marker::PhantomData<T>);

impl<T> Default for JsonResponse<T> {
    fn default() -> Self {
        Self(std::marker::PhantomData)
    }
}

impl<T> JsonResponse<T> {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<T> IntoResponse for JsonResponse<T>
where
    T: serde::de::DeserializeOwned + Send,
{
    type Output = T;

    async fn from_response(self, response: reqwest::Response) -> Result<Self::Output> {
        let json_value = response.json::<serde_json::Value>().await?;
        let entity = serde_json::from_value(json_value)?;
        Ok(entity)
    }
}

/// A marker type to indicate file download response
#[derive(Debug)]
pub struct FileResponse;

/// Response handler for 204 No Content responses
#[derive(Debug)]
pub struct NoContentResponse;

impl IntoResponse for NoContentResponse {
    type Output = ();

    async fn from_response(self, response: reqwest::Response) -> Result<Self::Output> {
        let status = response.status().as_u16();
        let body = if response.status() == reqwest::StatusCode::NO_CONTENT {
            String::new()
        } else {
            response
                .text()
                .await
                .unwrap_or_else(|e| format!("Failed to read error body: {e}"))
        };
        parse_no_content_response(status, body.as_bytes())
    }
}

impl IntoResponse for FileResponse {
    type Output = DownloadedFile;

    async fn from_response(self, response: reqwest::Response) -> Result<Self::Output> {
        let status = response.status().as_u16();
        let headers = response.headers().clone();
        let bytes = response.bytes().await.map_err(ApiError::from)?;
        parse_download_response(status, &headers, bytes)
    }
}

#[derive(Debug, Clone)]
pub struct Client {
    base_url: Url,
    client: reqwest::Client,
    /// Never sends credentials, so its redirects need no origin check.
    anonymous_client: reqwest::Client,
    auth_token: Option<String>,
    api_key: Option<String>,
}

impl Client {
    /// Creates a new Backlog API client
    pub fn new(base_url: &str) -> Result<Self> {
        Ok(Self {
            base_url: Url::parse(base_url)?,
            client: http_client(redirect_policy())?,
            anonymous_client: http_client(reqwest::redirect::Policy::limited(MAX_REDIRECTS))?,
            auth_token: None,
            api_key: None,
        })
    }

    /// Sets the authentication token for the client
    pub fn with_auth_token(mut self, token: impl Into<String>) -> Self {
        self.auth_token = Some(token.into());
        self
    }

    pub fn with_api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    /// Executes a request using the IntoRequest trait
    pub async fn execute<T, P>(&self, params: P) -> Result<T>
    where
        T: serde::de::DeserializeOwned + Send,
        P: IntoRequest,
    {
        let request = params.into_request(&self.client, &self.base_url)?;
        self.execute_unified(request, JsonResponse::<T>::new())
            .await
    }

    /// Downloads a file using the IntoDownloadRequest trait
    ///
    /// A redirect to another origin is followed with a new request that carries no credentials:
    /// user and team icons are served by Nulab's account service. JSON requests do not follow
    /// one, since a Backlog API response that leaves the space is not one they can use.
    pub async fn download_file<P>(&self, params: P) -> Result<DownloadedFile>
    where
        P: IntoDownloadRequest,
    {
        let request = params.into_request(&self.client, &self.base_url)?;
        let mut response = self.send(request).await?;
        if let Some(target) = cross_origin_redirect(&response) {
            response = self.anonymous_client.get(target).send().await?;
        }
        FileResponse
            .from_response(error_for_status(response).await?)
            .await
    }

    /// Executes a request that returns 204 No Content
    pub async fn execute_no_content<P>(&self, params: P) -> Result<()>
    where
        P: IntoRequest,
    {
        let request = params.into_request(&self.client, &self.base_url)?;
        self.execute_unified(request, NoContentResponse).await
    }

    /// Uploads a file using the IntoUploadRequest trait
    pub async fn upload_file<P, T>(&self, params: P) -> Result<T>
    where
        P: IntoUploadRequest,
        T: serde::de::DeserializeOwned + Send,
    {
        let url = join_api_path(&self.base_url, &params.path())?;
        let file_path = params.file_path().clone();
        let field_name = params.file_field_name().to_string();
        let additional_fields = params.additional_fields();

        // ファイル読み込み
        let file_content = fs::read(&file_path).await.map_err(|e| ApiError::FileRead {
            path: file_path.to_string_lossy().to_string(),
            message: e.to_string(),
        })?;

        let filename = file_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("attachment")
            .to_string();

        // Multipart form構築
        let file_part = reqwest::multipart::Part::bytes(file_content).file_name(filename);

        let mut form = reqwest::multipart::Form::new().part(field_name.clone(), file_part);

        // 追加フィールドがあれば追加
        for (key, value) in additional_fields {
            form = form.text(key, value);
        }

        let request = self
            .client
            .post(url)
            .multipart(form)
            .build()
            .map_err(|e| ApiError::RequestBuild(format!("Failed to build request: {e}")))?;

        self.execute_unified(request, JsonResponse::<T>::new())
            .await
    }

    /// Unified method for executing requests with customizable response handling
    pub async fn execute_unified<R>(
        &self,
        request: reqwest::Request,
        response_handler: R,
    ) -> Result<R::Output>
    where
        R: IntoResponse,
    {
        let response = self.send(request).await?;
        response_handler
            .from_response(error_for_status(response).await?)
            .await
    }

    /// Sends a request with the client's credentials.
    async fn send(&self, mut request: reqwest::Request) -> Result<reqwest::Response> {
        if let Some(token) = &self.auth_token {
            let headers = request.headers_mut();
            headers.insert(
                reqwest::header::AUTHORIZATION,
                format!("Bearer {token}")
                    .parse()
                    .map_err(|e| ApiError::InvalidAuthToken(format!("Invalid auth token: {e}")))?,
            );
        }

        // Sent as a header, not the `apiKey` query parameter: reqwest puts the request URL into
        // its error messages, which reach callers and logs.
        if let Some(key) = &self.api_key {
            let mut value = reqwest::header::HeaderValue::from_str(key)
                .map_err(|e| ApiError::InvalidAuthToken(format!("Invalid API key: {e}")))?;
            value.set_sensitive(true);
            request.headers_mut().insert(API_KEY_HEADER, value);
        }

        Ok(self.client.execute(request).await?)
    }
}
