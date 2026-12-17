#[cfg(feature = "writable")]
use super::{
    AddCommentNotificationParams, AddCommentNotificationResponse, AddCommentParams,
    AddCommentResponse, AddIssueParams, AddIssueResponse, AddRecentlyViewedIssueParams,
    AddRecentlyViewedIssueResponse, AddRelatedIssueParams, AddRelatedIssueResponse,
    DeleteAttachmentParams, DeleteAttachmentResponse, DeleteCommentParams, DeleteCommentResponse,
    DeleteIssueParams, DeleteIssueResponse, DeleteRelatedIssueParams, DeleteRelatedIssueResponse,
    LinkSharedFilesToIssueParams, LinkSharedFilesToIssueResponse, UnlinkSharedFileParams,
    UnlinkSharedFileResponse, UpdateCommentParams, UpdateCommentResponse, UpdateIssueParams,
    UpdateIssueResponse,
};
use super::{
    CountCommentParams, CountCommentResponse, CountIssueParams, CountIssueResponse,
    GetAttachmentFileParams, GetAttachmentListParams, GetAttachmentListResponse,
    GetCommentListParams, GetCommentListResponse, GetCommentNotificationsParams,
    GetCommentNotificationsResponse, GetCommentParams, GetCommentResponse, GetIssueListParams,
    GetIssueListResponse, GetIssueParams, GetIssueResponse, GetParticipantListParams,
    GetParticipantListResponse, GetRecentlyViewedIssuesParams, GetRecentlyViewedIssuesResponse,
    GetRelatedIssuesParams, GetRelatedIssuesResponse, GetSharedFileListParams,
    GetSharedFileListResponse,
};
use backlog_api_core::Result;
use backlog_client::{Client, DownloadedFile};
use std::fmt;

/// Sends issue and comment requests through a configured Backlog client.
#[derive(Clone)]
pub struct IssueApi(Client);

impl fmt::Debug for IssueApi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The client holds credentials that must not appear in diagnostic output.
        f.debug_struct("IssueApi").finish_non_exhaustive()
    }
}

impl IssueApi {
    /// Uses the supplied client's base URL and authentication settings.
    #[must_use]
    pub fn new(client: Client) -> Self {
        Self(client)
    }

    /// Get issue by its ID or key.
    ///
    /// Corresponds to `GET /api/v2/issues/:issueIdOrKey`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn get_issue(&self, params: GetIssueParams) -> Result<GetIssueResponse> {
        self.0.execute(params).await
    }

    /// Get a list of issues with optional parameters.
    ///
    /// Corresponds to `GET /api/v2/issues`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn get_issue_list(&self, params: GetIssueListParams) -> Result<GetIssueListResponse> {
        self.0.execute(params).await
    }

    /// Count issues based on the provided parameters.
    ///
    /// Corresponds to `GET /api/v2/issues/count`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn count_issue(&self, params: CountIssueParams) -> Result<CountIssueResponse> {
        self.0.execute(params).await
    }

    /// Add a new issue with the provided parameters.
    ///
    /// Corresponds to `POST /api/v2/issues`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn add_issue(&self, params: AddIssueParams) -> Result<AddIssueResponse> {
        self.0.execute(params).await
    }

    /// Delete an issue by its ID or key.
    ///
    /// Corresponds to `DELETE /api/v2/issues/:issueIdOrKey`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn delete_issue(&self, params: DeleteIssueParams) -> Result<DeleteIssueResponse> {
        self.0.execute(params).await
    }

    /// Update an existing issue by its ID or key.
    ///
    /// Corresponds to `PATCH /api/v2/issues/:issueIdOrKey`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn update_issue(&self, params: UpdateIssueParams) -> Result<UpdateIssueResponse> {
        self.0.execute(params).await
    }

    /// Add a new comment to an existing issue.
    ///
    /// Corresponds to `POST /api/v2/issues/:issueIdOrKey/comments`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn add_comment(&self, params: AddCommentParams) -> Result<AddCommentResponse> {
        self.0.execute(params).await
    }

    /// Update an existing comment on an issue.
    ///
    /// Corresponds to `PATCH /api/v2/issues/:issueIdOrKey/comments/:commentId`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn update_comment(
        &self,
        params: UpdateCommentParams,
    ) -> Result<UpdateCommentResponse> {
        self.0.execute(params).await
    }

    /// Delete a comment from an issue.
    ///
    /// Corresponds to `DELETE /api/v2/issues/:issueIdOrKey/comments/:commentId`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn delete_comment(
        &self,
        params: DeleteCommentParams,
    ) -> Result<DeleteCommentResponse> {
        self.0.execute(params).await
    }

    /// Delete an attachment from an issue.
    ///
    /// Corresponds to `DELETE /api/v2/issues/:issueIdOrKey/attachments/:attachmentId`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn delete_attachment(
        &self,
        params: DeleteAttachmentParams,
    ) -> Result<DeleteAttachmentResponse> {
        self.0.execute(params).await
    }

    /// Get a list of comments for an issue by its ID or key.
    ///
    /// Corresponds to `GET /api/v2/issues/:issueIdOrKey/comments`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn get_comment_list(
        &self,
        params: GetCommentListParams,
    ) -> Result<GetCommentListResponse> {
        self.0.execute(params).await
    }

    /// Count comments for an issue by its ID or key.
    ///
    /// Corresponds to `GET /api/v2/issues/:issueIdOrKey/comments/count`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn count_comment(&self, params: CountCommentParams) -> Result<CountCommentResponse> {
        self.0.execute(params).await
    }

    /// Get a specific comment for an issue by its ID or key and comment ID.
    ///
    /// Corresponds to `GET /api/v2/issues/:issueIdOrKey/comments/:commentId`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn get_comment(&self, params: GetCommentParams) -> Result<GetCommentResponse> {
        self.0.execute(params).await
    }

    /// Get a list of notifications for a specific comment.
    ///
    /// Corresponds to `GET /api/v2/issues/:issueIdOrKey/comments/:commentId/notifications`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn get_comment_notifications(
        &self,
        params: GetCommentNotificationsParams,
    ) -> Result<GetCommentNotificationsResponse> {
        self.0.execute(params).await
    }

    /// Add notifications to a specific comment.
    ///
    /// Corresponds to `POST /api/v2/issues/:issueIdOrKey/comments/:commentId/notifications`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn add_comment_notification(
        &self,
        params: AddCommentNotificationParams,
    ) -> Result<AddCommentNotificationResponse> {
        self.0.execute(params).await
    }

    /// Get a list of attachments for an issue by its ID or key.
    ///
    /// Corresponds to `GET /api/v2/issues/:issueIdOrKey/attachments`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn get_attachment_list(
        &self,
        params: GetAttachmentListParams,
    ) -> Result<GetAttachmentListResponse> {
        self.0.execute(params).await
    }

    /// Get a list of participants in an issue.
    ///
    /// Corresponds to `GET /api/v2/issues/:issueIdOrKey/participants`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn get_participant_list(
        &self,
        params: GetParticipantListParams,
    ) -> Result<GetParticipantListResponse> {
        self.0.execute(params).await
    }

    /// Get a list of shared files linked to an issue.
    ///
    /// Corresponds to `GET /api/v2/issues/:issueIdOrKey/sharedFiles`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn get_shared_file_list(
        &self,
        params: GetSharedFileListParams,
    ) -> Result<GetSharedFileListResponse> {
        self.0.execute(params).await
    }

    /// Link shared files to an issue.
    ///
    /// Corresponds to `POST /api/v2/issues/:issueIdOrKey/sharedFiles`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn link_shared_files_to_issue(
        &self,
        params: LinkSharedFilesToIssueParams,
    ) -> Result<LinkSharedFilesToIssueResponse> {
        self.0.execute(params).await
    }

    /// Unlink a shared file from an issue.
    ///
    /// Corresponds to `DELETE /api/v2/issues/:issueIdOrKey/sharedFiles/:id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn unlink_shared_file(
        &self,
        params: UnlinkSharedFileParams,
    ) -> Result<UnlinkSharedFileResponse> {
        self.0.execute(params).await
    }

    /// Get a list of related issues.
    ///
    /// Corresponds to `GET /api/v2/issues/:issueIdOrKey/relatedIssues`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn get_related_issues(
        &self,
        params: GetRelatedIssuesParams,
    ) -> Result<GetRelatedIssuesResponse> {
        self.0.execute(params).await
    }

    /// Add a related issue.
    ///
    /// Corresponds to `POST /api/v2/issues/:issueIdOrKey/relatedIssues`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn add_related_issue(
        &self,
        params: AddRelatedIssueParams,
    ) -> Result<AddRelatedIssueResponse> {
        self.0.execute(params).await
    }

    /// Remove a related issue.
    ///
    /// Corresponds to `DELETE /api/v2/issues/:issueIdOrKey/relatedIssues/:relatedIssueId`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn delete_related_issue(
        &self,
        params: DeleteRelatedIssueParams,
    ) -> Result<DeleteRelatedIssueResponse> {
        self.0.execute(params).await
    }

    /// Get a specific attachment file by issue ID or key and attachment ID.
    ///
    /// Corresponds to `GET /api/v2/issues/:issueIdOrKey/attachments/:attachmentId`.
    ///
    /// # Errors
    ///
    /// Returns an error if the download fails or the file response is invalid.
    pub async fn get_attachment_file(
        &self,
        params: GetAttachmentFileParams,
    ) -> Result<DownloadedFile> {
        self.0.download_file(params).await
    }

    /// Get recently viewed issues for the current user.
    ///
    /// Corresponds to `GET /api/v2/users/myself/recentlyViewedIssues`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn get_recently_viewed_issues(
        &self,
        params: GetRecentlyViewedIssuesParams,
    ) -> Result<GetRecentlyViewedIssuesResponse> {
        self.0.execute(params).await
    }

    /// Add an issue to the recently viewed list.
    ///
    /// Corresponds to `POST /api/v2/users/myself/recentlyViewedIssues`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn add_recently_viewed_issue(
        &self,
        params: AddRecentlyViewedIssueParams,
    ) -> Result<AddRecentlyViewedIssueResponse> {
        self.0.execute(params).await
    }
}
