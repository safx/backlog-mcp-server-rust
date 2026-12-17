use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::{IssueIdOrKey, identifier::CommentId};

use crate::models::Comment;

/// Response type for delete comment operations.
pub type DeleteCommentResponse = Comment;

/// Parameters for deleting a comment from an issue.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeleteCommentParams {
    /// Issue ID or key used in the request path.
    pub issue_id_or_key: IssueIdOrKey,
    /// ID of the comment on this issue.
    pub comment_id: CommentId,
}

impl DeleteCommentParams {
    /// Creates new parameters for deleting a comment.
    #[must_use]
    pub fn new(issue_id_or_key: impl Into<IssueIdOrKey>, comment_id: impl Into<CommentId>) -> Self {
        Self {
            issue_id_or_key: issue_id_or_key.into(),
            comment_id: comment_id.into(),
        }
    }
}

impl IntoRequest for DeleteCommentParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Delete
    }

    fn path(&self) -> String {
        format!(
            "/api/v2/issues/{}/comments/{}",
            self.issue_id_or_key, self.comment_id
        )
    }
}
