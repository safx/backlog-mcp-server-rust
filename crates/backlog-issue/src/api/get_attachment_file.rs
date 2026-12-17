use backlog_api_core::{Error as ApiError, IntoDownloadRequest};
use backlog_core::{IssueIdOrKey, identifier::AttachmentId};
use derive_builder::Builder;

/// Issue and attachment identifiers for downloading a file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Builder)]
#[builder(derive(Debug), build_fn(error = "ApiError"))]
pub struct GetAttachmentFileParams {
    /// Issue ID or key used in the request path.
    #[builder(setter(into))]
    pub issue_id_or_key: IssueIdOrKey,
    /// ID of the attachment on this issue.
    #[builder(setter(into))]
    pub attachment_id: AttachmentId,
}

impl GetAttachmentFileParams {
    /// Starts building the request parameters.
    #[must_use]
    pub fn builder() -> GetAttachmentFileParamsBuilder {
        GetAttachmentFileParamsBuilder::default()
    }

    /// Builds the request parameters from the supplied identifiers.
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

impl IntoDownloadRequest for GetAttachmentFileParams {
    fn path(&self) -> String {
        format!(
            "/api/v2/issues/{}/attachments/{}",
            self.issue_id_or_key, self.attachment_id
        )
    }
}
