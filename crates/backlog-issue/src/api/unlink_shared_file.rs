use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::{IssueIdOrKey, identifier::SharedFileId};

use crate::models::SharedFile;

/// Response type for unlink shared file operations.
pub type UnlinkSharedFileResponse = SharedFile;

/// Parameters for unlinking a shared file from an issue.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnlinkSharedFileParams {
    /// Issue ID or key used in the request path.
    pub issue_id_or_key: IssueIdOrKey,
    /// ID of the file to unlink.
    pub shared_file_id: SharedFileId,
}

impl UnlinkSharedFileParams {
    /// Creates new parameters for unlinking a shared file.
    #[must_use]
    pub fn new(
        issue_id_or_key: impl Into<IssueIdOrKey>,
        shared_file_id: impl Into<SharedFileId>,
    ) -> Self {
        Self {
            issue_id_or_key: issue_id_or_key.into(),
            shared_file_id: shared_file_id.into(),
        }
    }
}

impl IntoRequest for UnlinkSharedFileParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Delete
    }

    fn path(&self) -> String {
        format!(
            "/api/v2/issues/{}/sharedFiles/{}",
            self.issue_id_or_key, self.shared_file_id
        )
    }
}
