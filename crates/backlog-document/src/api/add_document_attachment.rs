use backlog_api_core::IntoUploadRequest;
use backlog_core::identifier::DocumentId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// The attachment record returned by `POST /api/v2/documents/:documentId/attachments`.
///
/// Unlike [`crate::DocumentAttachment`], `id` is a string here and users are bare IDs.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AddDocumentAttachmentResponse {
    pub id: String,
    pub document_id: DocumentId,
    pub name: String,
    pub size: u64,
    pub created_user_id: Option<u32>,
    pub created: DateTime<Utc>,
    pub updated_user_id: Option<u32>,
    pub updated: DateTime<Utc>,
}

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
