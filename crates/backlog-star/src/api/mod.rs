#[cfg(feature = "client")]
mod star_api;
#[cfg(feature = "client")]
pub use star_api::StarApi;

#[cfg(feature = "writable")]
const STARS_PATH: &str = "/api/v2/stars";

#[cfg(feature = "writable")]
mod add_star;
#[cfg(feature = "writable")]
pub use add_star::{AddStarParams, StarTarget};

#[cfg(feature = "writable")]
mod delete_star;
#[cfg(feature = "writable")]
pub use delete_star::DeleteStarParams;
