#[cfg(feature = "client")]
pub mod activity_api;
#[cfg(feature = "client")]
pub use activity_api::ActivityApi;

pub mod get_activity;
pub use get_activity::GetActivityParams;
