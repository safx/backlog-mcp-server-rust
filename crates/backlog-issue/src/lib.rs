//! Backlog issue queries, updates and response models.
//!
//! Enable `client` (the default) to send requests through the Backlog client.
//! Enable `writable` for operations that modify issues. Without `client`,
//! [`backlog_api_core::IntoRequest`] still builds HTTP requests.
//!
//! # Examples
//!
//! ```
//! # fn main() -> backlog_api_core::Result<()> {
//! use backlog_api_core::IntoRequest;
//! use backlog_core::id::ProjectId;
//! use backlog_issue::GetIssueListParamsBuilder;
//!
//! let params = GetIssueListParamsBuilder::default()
//!     .project_id(vec![ProjectId::new(42)])
//!     .keyword("release")
//!     .build()?;
//! let request = params.to_http_request(&"https://example.backlog.com".parse()?)?;
//! assert_eq!(request.uri().path(), "/api/v2/issues");
//! # Ok(())
//! # }
//! ```

pub mod api;
pub mod models;

#[cfg(feature = "client")]
pub use api::IssueApi;
#[cfg(feature = "writable")]
pub use api::{
    AddCommentNotificationParams, AddCommentNotificationResponse, AddCommentParams,
    AddCommentParamsBuilder, AddCommentResponse, AddIssueParams, AddIssueParamsBuilder,
    AddIssueResponse, AddIssueWithApiDateParams, AddIssueWithApiDateParamsBuilder,
    AddIssueWithApiDateResponse, AddRecentlyViewedIssueParams, AddRecentlyViewedIssueResponse,
    AddRelatedIssueParams, AddRelatedIssueResponse, DeleteAttachmentParams,
    DeleteAttachmentResponse, DeleteCommentParams, DeleteCommentResponse, DeleteIssueParams,
    DeleteIssueResponse, DeleteRelatedIssueParams, DeleteRelatedIssueResponse,
    LinkSharedFilesToIssueParams, LinkSharedFilesToIssueParamsBuilder,
    LinkSharedFilesToIssueResponse, UnlinkSharedFileParams, UnlinkSharedFileResponse,
    UpdateCommentParams, UpdateCommentResponse, UpdateIssueParams, UpdateIssueParamsBuilder,
    UpdateIssueResponse,
};
pub use api::{
    CommentOrder, CountCommentParams, CountCommentResponse, CountIssueParams,
    CountIssueParamsBuilder, CountIssueResponse, GetAttachmentFileParams,
    GetAttachmentFileParamsBuilder, GetAttachmentListParams, GetAttachmentListResponse,
    GetCommentListParams, GetCommentListParamsBuilder, GetCommentListResponse,
    GetCommentNotificationsParams, GetCommentNotificationsResponse, GetCommentParams,
    GetCommentResponse, GetIssueListParams, GetIssueListParamsBuilder, GetIssueListResponse,
    GetIssueParams, GetIssueResponse, GetParticipantListParams, GetParticipantListResponse,
    GetRecentlyViewedIssuesParams, GetRecentlyViewedIssuesParamsBuilder,
    GetRecentlyViewedIssuesResponse, GetRelatedIssuesParams, GetRelatedIssuesResponse,
    GetSharedFileListParams, GetSharedFileListResponse, RecentlyViewedIssue,
};
pub use models::{
    Attachment, AttachmentInfo, ChangeLogEntry, Comment, CustomField, CustomFieldInfo,
    CustomFieldInput, CustomFieldListItem, CustomFieldTypeId, CustomFieldValue,
    CustomFieldWithValue, ExternalFileLink, FileContent, InitialDate, Issue, ListItem,
    NotificationForComment, ParentChildCondition, RelatedIssue, SharedFile,
};
