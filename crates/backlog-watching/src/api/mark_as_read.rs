use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::identifier::WatchingId;
use serde::Serialize;

/// Parameters for the Mark as Read API.
///
/// This API marks a watching as read.
#[derive(Debug, Clone)]
pub struct MarkAsReadParams {
    /// The ID of the watching to mark as read.
    pub watching_id: WatchingId,
}

impl MarkAsReadParams {
    /// Creates a new instance with the specified watching ID.
    pub fn new(watching_id: impl Into<WatchingId>) -> Self {
        Self {
            watching_id: watching_id.into(),
        }
    }
}

impl IntoRequest for MarkAsReadParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        super::watching_path(self.watching_id, "/markAsRead")
    }

    fn to_form(&self) -> impl Serialize {
        Vec::<(String, String)>::new()
    }
}

#[cfg(test)]
#[path = "mark_as_read_test.rs"]
mod tests;
