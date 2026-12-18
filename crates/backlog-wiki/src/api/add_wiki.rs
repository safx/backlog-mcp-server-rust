use crate::models::WikiDetail;
use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::identifier::ProjectId;
use serde::Serialize;
use std::borrow::Cow;

/// Type alias for the response of `add_wiki` API.
pub type AddWikiResponse = WikiDetail;

/// Parameters for adding a new wiki page.
///
/// Corresponds to `POST /api/v2/wikis`.
#[derive(Debug, Clone)]
pub struct AddWikiParams {
    pub project_id: ProjectId,
    pub name: String,
    pub content: String,
    pub mail_notify: Option<bool>,
}

impl AddWikiParams {
    /// Creates a new instance of `AddWikiParams` with required parameters.
    pub fn new(project_id: ProjectId, name: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            project_id,
            name: name.into(),
            content: content.into(),
            mail_notify: None,
        }
    }

    /// Sets the mail notification flag.
    pub fn mail_notify(mut self, mail_notify: bool) -> Self {
        self.mail_notify = Some(mail_notify);
        self
    }

    fn page_fields(&self) -> impl Iterator<Item = (&'static str, &str)> {
        let notify = self
            .mail_notify
            .map(|enabled| ("mailNotify", if enabled { "true" } else { "false" }));
        [
            ("name", self.name.as_str()),
            ("content", self.content.as_str()),
        ]
        .into_iter()
        .chain(notify)
    }

    /// Returns the unescaped page fields. Only the HTTP request appends `projectId`.
    pub fn to_form(&self) -> Vec<(String, String)> {
        self.page_fields()
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect()
    }
}

impl From<&AddWikiParams> for Vec<(String, String)> {
    fn from(params: &AddWikiParams) -> Self {
        params.to_form()
    }
}

impl IntoRequest for AddWikiParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        super::path::WIKIS.to_owned()
    }

    fn to_form(&self) -> impl Serialize {
        self.page_fields()
            .map(|(key, value)| (key, Cow::Borrowed(value)))
            .chain([("projectId", Cow::Owned(self.project_id.to_string()))])
            .collect::<Vec<_>>()
    }
}
