use backlog_api_core::Result;
use backlog_client::Client;

use super::{
    DownloadPullRequestAttachmentParams, DownloadPullRequestAttachmentResponse,
    GetPullRequestAttachmentListParams, GetPullRequestAttachmentListResponse,
    GetPullRequestCommentCountParams, GetPullRequestCommentCountResponse,
    GetPullRequestCommentListParams, GetPullRequestCommentListResponse, GetPullRequestCountParams,
    GetPullRequestCountResponse, GetPullRequestListParams, GetPullRequestListResponse,
    GetPullRequestParams, GetPullRequestResponse, GetRepositoryListParams,
    GetRepositoryListResponse, GetRepositoryParams, GetRepositoryResponse,
};

#[cfg(feature = "writable")]
use super::{
    AddPullRequestCommentParams, AddPullRequestCommentResponse, AddPullRequestParams,
    AddPullRequestResponse, DeletePullRequestAttachmentParams, DeletePullRequestAttachmentResponse,
    UpdatePullRequestCommentParams, UpdatePullRequestCommentResponse, UpdatePullRequestParams,
    UpdatePullRequestResponse,
};

/// Lists Git repositories and manages their pull requests.
#[derive(Debug, Clone)]
pub struct GitApi(Client);

impl GitApi {
    /// Creates a new `GitApi`.
    ///
    /// This is typically called by `BacklogApiClient::git()`.
    ///
    /// # Arguments
    ///
    /// * `client` - An instance of the generic `backlog_client::Client`.
    pub fn new(client: Client) -> Self {
        Self(client)
    }

    /// Fetches the list of Git repositories for a given project.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/git/repositories`.
    ///
    /// # Errors
    ///
    /// Returns an error if the project is inaccessible or the repository list cannot be
    /// fetched or decoded.
    pub async fn get_repository_list(
        &self,
        params: GetRepositoryListParams,
    ) -> Result<GetRepositoryListResponse> {
        self.0.execute(params).await
    }

    /// Fetches a single Git repository by its ID or name.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/git/repositories/:repoIdOrName`.
    ///
    /// # Errors
    ///
    /// Returns an error if the repository cannot be found, accessed or decoded.
    pub async fn get_repository(
        &self,
        params: GetRepositoryParams,
    ) -> Result<GetRepositoryResponse> {
        self.0.execute(params).await
    }

    /// Fetches the list of pull requests for a given repository.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/git/repositories/:repoIdOrName/pullRequests`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the list cannot be decoded.
    pub async fn get_pull_request_list(
        &self,
        params: GetPullRequestListParams,
    ) -> Result<GetPullRequestListResponse> {
        self.0.execute(params).await
    }

    /// Fetches a single pull request by its number.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/git/repositories/:repoIdOrName/pullRequests/:number`.
    ///
    /// # Errors
    ///
    /// Returns an error if the pull request cannot be found, accessed or decoded.
    pub async fn get_pull_request(
        &self,
        params: GetPullRequestParams,
    ) -> Result<GetPullRequestResponse> {
        self.0.execute(params).await
    }

    /// Fetches the count of pull requests in a repository.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/git/repositories/:repoIdOrName/pullRequests/count`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the count cannot be decoded.
    pub async fn get_pull_request_count(
        &self,
        params: GetPullRequestCountParams,
    ) -> Result<GetPullRequestCountResponse> {
        self.0.execute(params).await
    }

    /// Fetches the list of comments for a pull request.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/git/repositories/:repoIdOrName/pullRequests/:number/comments`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the comments cannot be decoded.
    pub async fn get_pull_request_comment_list(
        &self,
        params: GetPullRequestCommentListParams,
    ) -> Result<GetPullRequestCommentListResponse> {
        self.0.execute(params).await
    }

    /// Fetches the count of comments for a pull request.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/git/repositories/:repoIdOrName/pullRequests/:number/comments/count`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the comment count cannot be decoded.
    pub async fn get_pull_request_comment_count(
        &self,
        params: GetPullRequestCommentCountParams,
    ) -> Result<GetPullRequestCommentCountResponse> {
        self.0.execute(params).await
    }

    /// Fetches the list of attachments for a pull request.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/git/repositories/:repoIdOrName/pullRequests/:number/attachments`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the attachment list cannot be decoded.
    pub async fn get_pull_request_attachment_list(
        &self,
        params: GetPullRequestAttachmentListParams,
    ) -> Result<GetPullRequestAttachmentListResponse> {
        self.0.execute(params).await
    }

    /// Downloads an attachment from a pull request.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/git/repositories/:repoIdOrName/pullRequests/:number/attachments/:attachmentId`.
    ///
    /// # Errors
    ///
    /// Returns an error if the attachment is inaccessible or the download fails.
    pub async fn download_pull_request_attachment(
        &self,
        params: DownloadPullRequestAttachmentParams,
    ) -> Result<DownloadPullRequestAttachmentResponse> {
        self.0.download_file(params).await
    }

    /// Creates a new pull request.
    ///
    /// Corresponds to `POST /api/v2/projects/:projectIdOrKey/git/repositories/:repoIdOrName/pullRequests`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails, Backlog rejects the branches or the response
    /// cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn add_pull_request(
        &self,
        params: AddPullRequestParams,
    ) -> Result<AddPullRequestResponse> {
        self.0.execute(params).await
    }

    /// Adds a comment to a pull request.
    ///
    /// Corresponds to `POST /api/v2/projects/:projectIdOrKey/git/repositories/:repoIdOrName/pullRequests/:number/comments`.
    ///
    /// # Errors
    ///
    /// Returns an error if the comment cannot be posted or the response cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn add_pull_request_comment(
        &self,
        params: AddPullRequestCommentParams,
    ) -> Result<AddPullRequestCommentResponse> {
        self.0.execute(params).await
    }

    /// Updates a pull request.
    ///
    /// Corresponds to `PATCH /api/v2/projects/:projectIdOrKey/git/repositories/:repoIdOrName/pullRequests/:number`.
    ///
    /// # Errors
    ///
    /// Returns an error if the update fails or the updated pull request cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn update_pull_request(
        &self,
        params: UpdatePullRequestParams,
    ) -> Result<UpdatePullRequestResponse> {
        self.0.execute(params).await
    }

    /// Updates a pull request comment.
    ///
    /// Corresponds to `PATCH /api/v2/projects/:projectIdOrKey/git/repositories/:repoIdOrName/pullRequests/:number/comments/:commentId`.
    ///
    /// # Errors
    ///
    /// Returns an error if the update fails or the updated comment cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn update_pull_request_comment(
        &self,
        params: UpdatePullRequestCommentParams,
    ) -> Result<UpdatePullRequestCommentResponse> {
        self.0.execute(params).await
    }

    /// Deletes an attachment from a pull request.
    ///
    /// Corresponds to `DELETE /api/v2/projects/:projectIdOrKey/git/repositories/:repoIdOrName/pullRequests/:number/attachments/:attachmentId`.
    ///
    /// # Errors
    ///
    /// Returns an error if deletion fails or the attachment metadata cannot be decoded.
    #[cfg(feature = "writable")]
    pub async fn delete_pull_request_attachment(
        &self,
        params: DeletePullRequestAttachmentParams,
    ) -> Result<DeletePullRequestAttachmentResponse> {
        self.0.execute(params).await
    }
}
