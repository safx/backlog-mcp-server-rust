use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::{IssueIdOrKey, identifier::AttachmentId};

use crate::models::Attachment;

/// Response type for delete attachment operations.
pub type DeleteAttachmentResponse = Attachment;

/// Parameters for deleting an attachment from an issue.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeleteAttachmentParams {
    /// Issue ID or key used in the request path.
    pub issue_id_or_key: IssueIdOrKey,
    /// ID of the attachment on this issue.
    pub attachment_id: AttachmentId,
}

impl DeleteAttachmentParams {
    /// Creates new parameters for deleting an attachment.
    #[must_use]
    pub fn new(
        issue_id_or_key: impl Into<IssueIdOrKey>,
        attachment_id: impl Into<AttachmentId>,
    ) -> Self {
        Self {
            issue_id_or_key: issue_id_or_key.into(),
            attachment_id: attachment_id.into(),
        }
    }
}

impl IntoRequest for DeleteAttachmentParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Delete
    }

    fn path(&self) -> String {
        format!(
            "/api/v2/issues/{}/attachments/{}",
            self.issue_id_or_key, self.attachment_id
        )
    }
}
