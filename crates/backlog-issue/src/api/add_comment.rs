use crate::models::Comment;
use backlog_api_core::{Error as ApiError, HttpMethod, IntoRequest};
use backlog_api_macros::ToFormParams;
use backlog_core::{
    IssueIdOrKey,
    identifier::{AttachmentId, UserId},
};
use derive_builder::Builder;
use serde::Serialize;

/// Response type for adding a comment
pub type AddCommentResponse = Comment;

/// Content and optional notifications and attachments for a new comment.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Builder, ToFormParams)]
#[builder(derive(Debug), build_fn(error = "ApiError"))]
pub struct AddCommentParams {
    /// Issue ID or key used in the request path.
    #[builder(setter(into))]
    #[form(skip)]
    pub issue_id_or_key: IssueIdOrKey,
    /// Body of the comment.
    #[builder(setter(into))]
    pub content: String,
    /// Members to notify about the change.
    #[builder(default, setter(into, strip_option))]
    #[form(array, name = "notifiedUserId")]
    pub notified_user_id: Option<Vec<UserId>>,
    /// Uploaded attachments to associate with the issue.
    #[builder(default, setter(into, strip_option))]
    #[form(array, name = "attachmentId")]
    pub attachment_id: Option<Vec<AttachmentId>>,
}

impl AddCommentParams {
    /// Starts building the request parameters.
    #[must_use]
    pub fn builder() -> AddCommentParamsBuilder {
        AddCommentParamsBuilder::default()
    }
}

impl IntoRequest for AddCommentParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        format!("/api/v2/issues/{}/comments", self.issue_id_or_key)
    }

    fn to_form(&self) -> impl Serialize {
        let params: Vec<(String, String)> = self.into();
        params
    }
}
