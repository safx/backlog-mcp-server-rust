use backlog_api_core::IntoRequest;
use serde::Serialize;

/// Parameters for `GET /api/v2/rateLimit`. The request takes no query parameters.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetRateLimitParams;

impl GetRateLimitParams {
    /// Creates a request for the current rate limits.
    pub fn new() -> Self {
        Self
    }
}

impl IntoRequest for GetRateLimitParams {
    fn path(&self) -> String {
        "/api/v2/rateLimit".to_string()
    }

    fn to_query(&self) -> impl Serialize {
        self
    }
}
