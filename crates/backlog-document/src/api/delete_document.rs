use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::identifier::DocumentId;
use serde::Serialize;

use crate::models::DocumentResponse;

/// Response type for deleting a document.
///
/// Corresponds to `DELETE /api/v2/documents/:documentId`.
pub type DeleteDocumentResponse = DocumentResponse;

/// Parameters for deleting a document.
///
/// Corresponds to `DELETE /api/v2/documents/:documentId`.
#[derive(Debug, Clone)]
pub struct DeleteDocumentParams {
    /// Document ID to delete
    pub document_id: DocumentId,
}

impl DeleteDocumentParams {
    /// Creates a new instance with the specified document ID.
    pub fn new(document_id: impl Into<DocumentId>) -> Self {
        Self {
            document_id: document_id.into(),
        }
    }
}

impl IntoRequest for DeleteDocumentParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Delete
    }

    fn path(&self) -> String {
        super::document_path(&self.document_id, "")
    }

    fn to_form(&self) -> impl Serialize {
        // No body for DELETE request
        Vec::<(String, String)>::new()
    }
}
