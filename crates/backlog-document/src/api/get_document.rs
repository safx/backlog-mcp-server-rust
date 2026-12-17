use crate::models::DocumentDetail;
use backlog_api_core::IntoRequest;
use backlog_core::identifier::DocumentId;

/// Response type for getting a specific document
pub type GetDocumentResponse = DocumentDetail;

/// Parameters for getting a specific document
///
/// Corresponds to `GET /api/v2/documents/:documentId`.
#[derive(Debug, Clone, PartialEq)]
pub struct GetDocumentParams {
    pub document_id: DocumentId,
}

impl GetDocumentParams {
    pub fn new(document_id: impl Into<DocumentId>) -> Self {
        Self {
            document_id: document_id.into(),
        }
    }
}

impl IntoRequest for GetDocumentParams {
    fn path(&self) -> String {
        super::document_path(&self.document_id, "")
    }
}
