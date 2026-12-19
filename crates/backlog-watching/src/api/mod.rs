use backlog_core::identifier::WatchingId;

mod get_watching;
pub use get_watching::{GetWatchingParams, GetWatchingResponse};

#[cfg(feature = "client")]
mod watching_api;
#[cfg(feature = "client")]
pub use watching_api::WatchingApi;

#[cfg(feature = "writable")]
mod add_watching;
#[cfg(feature = "writable")]
mod delete_watching;
#[cfg(feature = "writable")]
mod form;
#[cfg(feature = "writable")]
mod mark_as_read;
#[cfg(feature = "writable")]
mod update_watching;

#[cfg(feature = "writable")]
pub use self::{
    add_watching::{AddWatchingParams, AddWatchingResponse},
    delete_watching::{DeleteWatchingParams, DeleteWatchingResponse},
    mark_as_read::MarkAsReadParams,
    update_watching::{UpdateWatchingParams, UpdateWatchingResponse},
};

const WATCHINGS: &str = "/api/v2/watchings";

fn watching_path(id: WatchingId, suffix: &str) -> String {
    format!("{WATCHINGS}/{id}{suffix}")
}

// GET and DELETE expose an empty object through IntoRequest::to_query.
#[derive(serde::Serialize)]
struct QueryParams {}
