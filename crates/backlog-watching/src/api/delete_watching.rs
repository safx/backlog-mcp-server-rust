use crate::models::Watching;
use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::identifier::WatchingId;
use serde::Serialize;

/// Parameters for the Delete Watching API.
///
/// This API deletes an existing watching.
#[derive(Debug, Clone)]
pub struct DeleteWatchingParams {
    /// The ID of the watching to delete.
    pub watching_id: WatchingId,
}

impl DeleteWatchingParams {
    /// Creates a new instance with the specified watching ID.
    pub fn new(watching_id: impl Into<WatchingId>) -> Self {
        Self {
            watching_id: watching_id.into(),
        }
    }
}

impl IntoRequest for DeleteWatchingParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Delete
    }

    fn path(&self) -> String {
        super::watching_path(self.watching_id, "")
    }

    fn to_query(&self) -> impl Serialize {
        super::QueryParams {}
    }
}

/// Response type for Delete Watching API
pub type DeleteWatchingResponse = Watching;

#[cfg(test)]
#[path = "delete_watching_test.rs"]
mod tests;
