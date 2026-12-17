use super::document_form::DocumentForm;
use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::identifier::{DocumentId, ProjectId};
use serde::Serialize;

use crate::models::DocumentResponse;

/// Response type for adding a document.
///
/// Corresponds to `POST /api/v2/documents`.
pub type AddDocumentResponse = DocumentResponse;

/// Parameters for adding a new document.
///
/// Corresponds to `POST /api/v2/documents`.
#[derive(Debug, Clone)]
pub struct AddDocumentParams {
    /// Project ID (sent as form data, not in path)
    pub project_id: ProjectId,

    /// Document title
    pub title: Option<String>,

    /// Document content (supports Markdown)
    pub content: Option<String>,

    /// Emoji icon displayed beside the title
    pub emoji: Option<String>,

    /// Parent document ID for hierarchical placement
    pub parent_id: Option<DocumentId>,

    /// Placement order (true = end of siblings, false = beginning)
    pub add_last: Option<bool>,
}

impl AddDocumentParams {
    /// Creates a new instance with the specified project ID.
    pub fn new(project_id: impl Into<ProjectId>) -> Self {
        Self {
            project_id: project_id.into(),
            title: None,
            content: None,
            emoji: None,
            parent_id: None,
            add_last: None,
        }
    }

    /// Sets the document title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the document content.
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Sets the emoji icon.
    pub fn emoji(mut self, emoji: impl Into<String>) -> Self {
        self.emoji = Some(emoji.into());
        self
    }

    /// Sets the parent document ID for hierarchical placement.
    pub fn parent_id(mut self, parent_id: impl Into<DocumentId>) -> Self {
        self.parent_id = Some(parent_id.into());
        self
    }

    /// Sets the placement order.
    pub fn add_last(mut self, add_last: bool) -> Self {
        self.add_last = Some(add_last);
        self
    }

    fn form(&self) -> DocumentForm<'_> {
        DocumentForm {
            title: self.title.as_deref(),
            content: self.content.as_deref(),
            emoji: self.emoji.as_deref(),
            parent_id: self.parent_id.as_ref(),
            add_last: self.add_last,
            project_id: None,
        }
    }

    /// Returns the unescaped form pairs as owned strings.
    /// The HTTP request appends `projectId` after these fields.
    pub fn to_form(&self) -> Vec<(String, String)> {
        self.form().into_owned_pairs()
    }
}

impl From<&AddDocumentParams> for Vec<(String, String)> {
    fn from(params: &AddDocumentParams) -> Self {
        params.to_form()
    }
}

impl IntoRequest for AddDocumentParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        super::DOCUMENTS_PATH.to_owned()
    }

    fn to_form(&self) -> impl Serialize {
        DocumentForm {
            project_id: Some(self.project_id),
            ..self.form()
        }
        .into_pairs()
    }
}
