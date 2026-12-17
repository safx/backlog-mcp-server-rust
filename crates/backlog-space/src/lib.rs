//! Backlog space information, activity, notifications and attachments.
//!
//! Read requests work without the default features. Use
//! [`IntoRequest::to_http_request`](backlog_api_core::IntoRequest::to_http_request)
//! to build a request for another HTTP client. Logo downloads use
//! [`IntoDownloadRequest`](backlog_api_core::IntoDownloadRequest).
//!
//! The default `client` feature provides `SpaceApi`. Enable `writable` for
//! notification updates and attachment uploads. Their parameters are available
//! even when `client` is disabled.

pub mod api;
pub mod models;

pub use api::*;
pub use models::*;
