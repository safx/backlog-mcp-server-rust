use super::form::WatchingForm;
use crate::models::Watching;
use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::IssueIdOrKey;
use serde::Serialize;

/// Parameters for the Add Watching API.
///
/// This API adds a new watching for a specific issue.
#[derive(Debug, Clone)]
pub struct AddWatchingParams {
    /// The ID or key of the issue to watch.
    pub issue_id_or_key: IssueIdOrKey,
    /// Optional note for the watching.
    pub note: Option<String>,
}

impl AddWatchingParams {
    /// Creates a new instance with the specified issue ID or key.
    pub fn new(issue_id_or_key: impl Into<IssueIdOrKey>) -> Self {
        Self {
            issue_id_or_key: issue_id_or_key.into(),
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
            issue_id_or_key: Some(&self.issue_id_or_key),
            note: self.note.as_deref(),
        }
    }
}

impl From<&AddWatchingParams> for Vec<(String, String)> {
    fn from(params: &AddWatchingParams) -> Self {
        params.form().to_owned_pairs()
    }
}

impl IntoRequest for AddWatchingParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        super::WATCHINGS.to_owned()
    }

    fn to_form(&self) -> impl Serialize {
        self.form()
    }
}

/// Response type for Add Watching API
pub type AddWatchingResponse = Watching;

#[cfg(test)]
#[path = "add_watching_test.rs"]
mod tests;
