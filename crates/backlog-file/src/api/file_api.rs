use super::{GetFileParams, GetSharedFilesListParams, GetSharedFilesListResponse};
use backlog_api_core::Result;
use backlog_client::{Client, DownloadedFile};

/// Lists project directories and downloads shared files.
pub struct FileApi(Client);

impl FileApi {
    /// Uses the supplied client's base URL and credentials.
    pub fn new(client: Client) -> Self {
        Self(client)
    }

    /// Gets the list of shared files for a project directory.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/files/metadata/:path`.
    ///
    /// # Errors
    ///
    /// Returns an error if the path contains a `.` or `..` segment, the request
    /// fails, or the response cannot be decoded as a list of shared files.
    pub async fn get_shared_files_list(
        &self,
        params: GetSharedFilesListParams,
    ) -> Result<GetSharedFilesListResponse> {
        self.0.execute(params).await
    }

    /// Downloads a shared file by its ID.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/files/:sharedFileId`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response body cannot be read.
    pub async fn get_file(&self, params: GetFileParams) -> Result<DownloadedFile> {
        self.0.download_file(params).await
    }
}
