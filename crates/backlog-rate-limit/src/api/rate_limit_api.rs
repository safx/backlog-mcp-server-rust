use super::GetRateLimitParams;
use crate::models::GetRateLimitResponse;
use backlog_api_core::Result;
use backlog_client::Client;

/// Retrieves the request quotas for the configured credentials.
#[derive(Debug, Clone)]
pub struct RateLimitApi {
    client: Client,
}

impl RateLimitApi {
    /// Uses the supplied client's base URL and credentials.
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    /// Fetches the current quotas from `GET /api/v2/rateLimit`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails, the server rejects it, or the
    /// response cannot be decoded as [`GetRateLimitResponse`].
    ///
    /// # Example
    ///
    /// ```no_run
    /// use backlog_rate_limit::RateLimitApi;
    /// use backlog_client::Client;
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = Client::new("https://example.backlog.jp")?
    ///     .with_api_key("your_api_key");
    /// let api = RateLimitApi::new(client);
    ///
    /// let rate_limit = api.get_rate_limit().await?;
    /// println!("Remaining read operations: {}", rate_limit.rate_limit.read.remaining);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_rate_limit(&self) -> Result<GetRateLimitResponse> {
        self.client.execute(GetRateLimitParams::new()).await
    }
}
