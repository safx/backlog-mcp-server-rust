pub mod common;

#[cfg(any(feature = "document", feature = "wiki"))]
mod attachment_download;

#[cfg(feature = "project")]
pub mod activity;

#[cfg(feature = "document")]
pub mod document;

#[cfg(feature = "issue")]
pub mod issue;

#[cfg(feature = "project")]
pub mod project;

#[cfg(feature = "git")]
pub mod git;
#[cfg(feature = "rate-limit")]
pub mod rate_limit;
#[cfg(feature = "space")]
pub mod space;
#[cfg(all(feature = "star", feature = "star_writable"))]
pub mod star;
#[cfg(feature = "team")]
pub mod team;
#[cfg(feature = "user")]
pub mod user;
#[cfg(feature = "watching")]
pub mod watching;
#[cfg(feature = "webhook")]
pub mod webhook;
#[cfg(feature = "wiki")]
pub mod wiki;
