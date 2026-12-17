use crate::models::RelatedIssue;
use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::{IssueIdOrKey, identifier::IssueId};

/// Relationship removed from the issue.
pub type DeleteRelatedIssueResponse = RelatedIssue;

/// An issue and the related issue to unlink.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeleteRelatedIssueParams {
    /// Issue ID or key used in the request path.
    pub issue_id_or_key: IssueIdOrKey,
    /// ID of the issue to unlink.
    pub related_issue_id: IssueId,
}

impl DeleteRelatedIssueParams {
    /// Builds the request parameters from the supplied identifiers.
    #[must_use]
    pub fn new(
        issue_id_or_key: impl Into<IssueIdOrKey>,
        related_issue_id: impl Into<IssueId>,
    ) -> Self {
        Self {
            issue_id_or_key: issue_id_or_key.into(),
            related_issue_id: related_issue_id.into(),
        }
    }
}

impl IntoRequest for DeleteRelatedIssueParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Delete
    }

    fn path(&self) -> String {
        format!(
            "/api/v2/issues/{}/relatedIssues/{}",
            self.issue_id_or_key, self.related_issue_id
        )
    }
}
