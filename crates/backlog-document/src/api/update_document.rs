use super::document_form::DocumentForm;
use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::identifier::DocumentId;
use serde::Serialize;

use crate::models::DocumentResponse;

/// Response type for updating document metadata.
///
/// Corresponds to `PATCH /api/v2/documents/:documentId`.
pub type UpdateDocumentResponse = DocumentResponse;

/// Parameters for updating document title and emoji.
///
/// Corresponds to `PATCH /api/v2/documents/:documentId`.
///
/// `None` leaves a field unchanged; `Some("")` clears it.
/// The API requires at least one of `title` or `emoji`.
#[derive(Debug, Clone)]
pub struct UpdateDocumentParams {
    /// Document ID (path parameter)
    pub document_id: DocumentId,

    /// New title; empty string clears it
    pub title: Option<String>,

    /// New emoji; empty string removes it
    pub emoji: Option<String>,
}

impl UpdateDocumentParams {
    /// Creates a new instance with the specified document ID.
    pub fn new(document_id: impl Into<DocumentId>) -> Self {
        Self {
            document_id: document_id.into(),
            title: None,
            emoji: None,
        }
    }

    /// Sets the document title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the emoji icon.
    pub fn emoji(mut self, emoji: impl Into<String>) -> Self {
        self.emoji = Some(emoji.into());
        self
    }

    fn form(&self) -> DocumentForm<'_> {
        DocumentForm {
            title: self.title.as_deref(),
            emoji: self.emoji.as_deref(),
            ..DocumentForm::default()
        }
    }

    /// Returns the unescaped form pairs as owned strings.
    pub fn to_form(&self) -> Vec<(String, String)> {
        self.form().into_owned_pairs()
    }
}

impl From<&UpdateDocumentParams> for Vec<(String, String)> {
    fn from(params: &UpdateDocumentParams) -> Self {
        params.to_form()
    }
}

impl IntoRequest for UpdateDocumentParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Patch
    }

    fn path(&self) -> String {
        super::document_path(&self.document_id, "")
    }

    fn to_form(&self) -> impl Serialize {
        self.form().into_pairs()
    }
}
