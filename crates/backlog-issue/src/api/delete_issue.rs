use crate::models::Issue;
use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::IssueIdOrKey;

/// Response type for deleting an issue
pub type DeleteIssueResponse = Issue;

/// Parameters for deleting a specific issue.
/// Corresponds to `DELETE /api/v2/issues/:issueIdOrKey`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeleteIssueParams {
    /// Issue ID or key used in the request path.
    pub issue_id_or_key: IssueIdOrKey,
}

impl DeleteIssueParams {
    /// Builds the request parameters from the supplied identifiers.
    #[must_use]
    pub fn new(issue_id_or_key: impl Into<IssueIdOrKey>) -> Self {
        Self {
            issue_id_or_key: issue_id_or_key.into(),
        }
    }
}

impl IntoRequest for DeleteIssueParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Delete
    }

    fn path(&self) -> String {
        format!("/api/v2/issues/{}", self.issue_id_or_key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use backlog_core::IssueKey;
    use std::str::FromStr;

    #[test]
    fn test_delete_issue_params_new() {
        let issue_key = IssueKey::from_str("TEST-123").unwrap();
        let params = DeleteIssueParams::new(issue_key.clone());
        assert_eq!(params.issue_id_or_key, IssueIdOrKey::Key(issue_key));
    }

    #[test]
    fn test_delete_issue_params_into_request() {
        let issue_key = IssueKey::from_str("TEST-123").unwrap();
        let params = DeleteIssueParams::new(issue_key);

        assert_eq!(params.method(), HttpMethod::Delete);
        assert_eq!(params.path(), "/api/v2/issues/TEST-123");
    }
}
