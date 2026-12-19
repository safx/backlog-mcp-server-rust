use backlog_api_core::ApiRateLimit;
use serde::{Deserialize, Serialize};

/// Response from `GET /api/v2/rateLimit`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RateLimitResponse {
    /// Quotas grouped by operation in the `rateLimit` field.
    #[serde(rename = "rateLimit")]
    pub rate_limit: RateLimitInfo,
}

/// Each [`ApiRateLimit`] reports the limit, remaining requests, and reset time
/// in Unix seconds for one operation category.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RateLimitInfo {
    /// Read operations.
    pub read: ApiRateLimit,
    /// Write operations, including deletions.
    pub update: ApiRateLimit,
    /// Search operations.
    pub search: ApiRateLimit,
    /// Icon requests.
    pub icon: ApiRateLimit,
}

/// Alias for `RateLimitResponse` used by `get_rate_limit` API.
pub type GetRateLimitResponse = RateLimitResponse;
