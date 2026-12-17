use backlog_api_core::IntoUploadRequest;
use serde::Deserialize;
use std::path::PathBuf;

/// Metadata returned by the attachment upload endpoint.
pub type UploadAttachmentResponse = AttachmentInfo;

/// Identifies a file uploaded to the space.
#[derive(Debug, Clone, Deserialize)]
pub struct AttachmentInfo {
    pub id: u32,
    pub name: String,
    /// Size in bytes.
    pub size: u64,
}

/// A local file to upload as a multipart attachment.
#[derive(Debug, Clone)]
pub struct UploadAttachmentParams {
    pub file_path: PathBuf,
}

impl UploadAttachmentParams {
    /// Stores the path until the client reads the file for upload.
    pub fn new(file_path: PathBuf) -> Self {
        Self { file_path }
    }
}

impl IntoUploadRequest for UploadAttachmentParams {
    fn path(&self) -> String {
        "/api/v2/space/attachment".to_string()
    }

    fn file_path(&self) -> &PathBuf {
        &self.file_path
    }
}
