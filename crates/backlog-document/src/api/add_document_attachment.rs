use crate::DocumentAttachment;
use backlog_api_core::IntoUploadRequest;
use backlog_core::identifier::DocumentId;
use std::path::PathBuf;

/// The attachment record returned by `POST /api/v2/documents/:documentId/attachments`.
///
/// It has the same shape as the entries of a document's `attachments`.
pub type AddDocumentAttachmentResponse = DocumentAttachment;

/// Parameters for `POST /api/v2/documents/:documentId/attachments`.
///
/// The file is sent as the multipart `file` field under its own file name.
#[derive(Debug, Clone)]
pub struct AddDocumentAttachmentParams {
    pub document_id: DocumentId,
    pub file_path: PathBuf,
}

impl AddDocumentAttachmentParams {
    pub fn new(document_id: impl Into<DocumentId>, file_path: impl Into<PathBuf>) -> Self {
        Self {
            document_id: document_id.into(),
            file_path: file_path.into(),
        }
    }
}

impl IntoUploadRequest for AddDocumentAttachmentParams {
    fn path(&self) -> String {
        format!("/api/v2/documents/{}/attachments", self.document_id)
    }

    fn file_path(&self) -> &PathBuf {
        &self.file_path
    }
}
