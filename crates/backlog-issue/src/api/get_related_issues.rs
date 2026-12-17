use crate::models::RelatedIssue;
use backlog_api_core::IntoRequest;
use backlog_core::IssueIdOrKey;

/// Issues linked to the requested issue.
pub type GetRelatedIssuesResponse = Vec<RelatedIssue>;

/// Issue whose related issues should be listed.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GetRelatedIssuesParams {
    /// Issue ID or key used in the request path.
    pub issue_id_or_key: IssueIdOrKey,
}

impl GetRelatedIssuesParams {
    /// Builds the request parameters from the supplied identifiers.
    #[must_use]
    pub fn new(issue_id_or_key: impl Into<IssueIdOrKey>) -> Self {
        Self {
            issue_id_or_key: issue_id_or_key.into(),
        }
    }
}

impl IntoRequest for GetRelatedIssuesParams {
    fn path(&self) -> String {
        format!("/api/v2/issues/{}/relatedIssues", self.issue_id_or_key)
    }
}
