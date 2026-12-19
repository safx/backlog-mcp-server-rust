//! Backlog request quotas for read, update, search, and icon operations.
//!
//! The default `client` feature provides `RateLimitApi`. With a custom HTTP client,
//! build a request with [`GetRateLimitParams`] and decode the response as
//! [`GetRateLimitResponse`] using [`backlog_api_core::parse_response`].

pub mod api;
pub mod models;

pub use api::{get_rate_limit, GetRateLimitParams};
#[cfg(feature = "client")]
pub use api::{rate_limit_api, RateLimitApi};
pub use models::{GetRateLimitResponse, RateLimitInfo, RateLimitResponse};
