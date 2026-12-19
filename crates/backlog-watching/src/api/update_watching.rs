use super::form::WatchingForm;
use crate::models::Watching;
use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::identifier::WatchingId;
use serde::Serialize;

/// Parameters for the Update Watching API.
///
/// This API updates the note of an existing watching.
#[derive(Debug, Clone)]
pub struct UpdateWatchingParams {
    /// The ID of the watching to update.
    pub watching_id: WatchingId,
    /// `None` omits the field. An empty string sends `note=` to clear the note.
    pub note: Option<String>,
}

impl UpdateWatchingParams {
    /// Creates a new instance with the specified watching ID.
    pub fn new(watching_id: impl Into<WatchingId>) -> Self {
        Self {
            watching_id: watching_id.into(),
            note: None,
        }
    }

    /// Sets the note for the watching.
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    fn form(&self) -> WatchingForm<'_> {
        WatchingForm {
            issue_id_or_key: None,
            note: self.note.as_deref(),
        }
    }
}

impl From<&UpdateWatchingParams> for Vec<(String, String)> {
    fn from(params: &UpdateWatchingParams) -> Self {
        params.form().to_owned_pairs()
    }
}

impl IntoRequest for UpdateWatchingParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Patch
    }

    fn path(&self) -> String {
        super::watching_path(self.watching_id, "")
    }

    fn to_form(&self) -> impl Serialize {
        self.form()
    }
}

/// Response type for Update Watching API
pub type UpdateWatchingResponse = Watching;

#[cfg(test)]
#[path = "update_watching_test.rs"]
mod tests;
