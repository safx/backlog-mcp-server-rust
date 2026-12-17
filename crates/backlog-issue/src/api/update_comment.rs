use crate::models::Comment;
use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_api_macros::ToFormParams;
use backlog_core::{IssueIdOrKey, identifier::CommentId};
use serde::Serialize;

/// Comment after the update.
pub type UpdateCommentResponse = Comment;

/// Target comment and replacement text.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, ToFormParams)]
pub struct UpdateCommentParams {
    /// Issue ID or key used in the request path.
    #[form(skip)]
    pub issue_id_or_key: IssueIdOrKey,
    /// ID of the comment on this issue.
    #[form(skip)]
    pub comment_id: CommentId,
    /// Body of the comment.
    pub content: String,
}

impl UpdateCommentParams {
    /// Replaces a specific comment with the supplied text.
    #[must_use]
    pub fn new(
        issue_id_or_key: impl Into<IssueIdOrKey>,
        comment_id: impl Into<CommentId>,
        content: impl Into<String>,
    ) -> Self {
        Self {
            issue_id_or_key: issue_id_or_key.into(),
            comment_id: comment_id.into(),
            content: content.into(),
        }
    }
}

impl IntoRequest for UpdateCommentParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Patch
    }

    fn path(&self) -> String {
        format!(
            "/api/v2/issues/{}/comments/{}",
            self.issue_id_or_key, self.comment_id
        )
    }

    fn to_form(&self) -> impl Serialize {
        let params: Vec<(String, String)> = self.into();
        params
    }
}
