//! Add and remove stars on Backlog resources.
//!
//! Enable `writable` for the request parameters. The default `client` feature
//! provides `StarApi`, whose write methods require `writable` as well.
//! With a custom HTTP client, use `IntoRequest::to_http_request` and
//! `parse_no_content_response` from `backlog-api-core`.

pub mod api;

#[cfg(feature = "client")]
pub use api::StarApi;

#[cfg(feature = "writable")]
pub use api::{AddStarParams, DeleteStarParams, StarTarget};
