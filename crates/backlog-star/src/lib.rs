pub mod api;

#[cfg(feature = "client")]
pub use api::StarApi;

#[cfg(feature = "writable")]
pub use api::{AddStarParams, DeleteStarParams, StarTarget};
