//! Fetch a single Backlog activity by ID.
//!
//! The default `client` feature provides `ActivityApi::get_activity`.
//! To use your own HTTP client, call
//! [`IntoRequest::to_http_request`](backlog_api_core::IntoRequest::to_http_request)
//! on [`GetActivityParams`]. Use [`backlog_api_core::parse_response`] to decode
//! the result as [`GetActivityResponse`](api::get_activity::GetActivityResponse).

pub mod api;

#[cfg(feature = "client")]
pub use api::ActivityApi;

pub use api::GetActivityParams;
