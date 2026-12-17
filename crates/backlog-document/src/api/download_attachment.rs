use super::DOCUMENTS_PATH;
use backlog_api_core::IntoDownloadRequest;
use backlog_core::identifier::{DocumentAttachmentId, DocumentId};

/// Parameters for downloading document attachment
///
/// Corresponds to `GET /api/v2/documents/:documentId/attachments/:attachmentId`.
#[derive(Debug, Clone, PartialEq)]
pub struct DownloadAttachmentParams {
    pub document_id: DocumentId,
    pub attachment_id: DocumentAttachmentId,
}

impl DownloadAttachmentParams {
    pub fn new(
        document_id: impl Into<DocumentId>,
        attachment_id: impl Into<DocumentAttachmentId>,
    ) -> Self {
        Self {
            document_id: document_id.into(),
            attachment_id: attachment_id.into(),
        }
    }
}

impl IntoDownloadRequest for DownloadAttachmentParams {
    fn path(&self) -> String {
        format!(
            "{DOCUMENTS_PATH}/{}/attachments/{}",
            self.document_id, self.attachment_id
        )
    }
}
