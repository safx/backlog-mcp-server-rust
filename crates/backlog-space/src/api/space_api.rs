use backlog_api_core::Result;
use backlog_client::Client;

use super::{
    GetLicenceParams, GetLicenceResponse, GetSpaceDiskUsageParams, GetSpaceDiskUsageResponse,
    GetSpaceLogoParams, GetSpaceLogoResponse, GetSpaceNotificationParams,
    GetSpaceNotificationResponse, GetSpaceParams, GetSpaceRecentUpdatesParams,
    GetSpaceRecentUpdatesResponse, GetSpaceResponse,
};
#[cfg(feature = "writable")]
use super::{
    UpdateSpaceNotificationParams, UpdateSpaceNotificationResponse, UploadAttachmentParams,
    UploadAttachmentResponse,
};

/// Sends requests for the space configured on the Backlog client.
///
/// Backlog errors with a structured response produce [`backlog_api_core::Error::HttpStatus`].
/// Other unsuccessful responses produce [`backlog_api_core::Error::UnparseableErrorResponse`].
pub struct SpaceApi(Client);

impl SpaceApi {
    /// Uses the supplied client for all space operations.
    pub fn new(client: Client) -> Self {
        Self(client)
    }

    /// Gets the name, owner and settings of the space.
    ///
    /// `GET /api/v2/space`
    ///
    /// # Errors
    ///
    /// Returns an error on transport failure, an unsuccessful status or invalid space data.
    pub async fn get_space(&self, params: GetSpaceParams) -> Result<GetSpaceResponse> {
        self.0.execute(params).await
    }

    /// Downloads the space logo and its file metadata.
    ///
    /// `GET /api/v2/space/image`
    ///
    /// # Errors
    ///
    /// Returns an error if the server rejects the download or the transfer fails.
    pub async fn get_space_logo(&self, params: GetSpaceLogoParams) -> Result<GetSpaceLogoResponse> {
        self.0.download_file(params).await
    }

    /// Gets storage usage for the space and its projects.
    ///
    /// `GET /api/v2/space/diskUsage`
    ///
    /// # Errors
    ///
    /// Returns an error if the usage report cannot be fetched or decoded.
    pub async fn get_space_disk_usage(
        &self,
        params: GetSpaceDiskUsageParams,
    ) -> Result<GetSpaceDiskUsageResponse> {
        self.0.execute(params).await
    }

    /// Gets the features and limits of the space licence.
    ///
    /// `GET /api/v2/space/licence`
    ///
    /// # Errors
    ///
    /// Returns an error if the licence cannot be fetched or decoded.
    pub async fn get_licence(&self, params: GetLicenceParams) -> Result<GetLicenceResponse> {
        self.0.execute(params).await
    }

    /// Gets the current space notification and when it was updated.
    ///
    /// `GET /api/v2/space/notification`
    ///
    /// # Errors
    ///
    /// Returns an error if the notification cannot be fetched or decoded.
    pub async fn get_space_notification(
        &self,
        params: GetSpaceNotificationParams,
    ) -> Result<GetSpaceNotificationResponse> {
        self.0.execute(params).await
    }

    /// Lists recent activity matching the supplied filters.
    ///
    /// `GET /api/v2/space/activities`
    ///
    /// # Errors
    ///
    /// Returns an error if the activity query cannot be sent, is rejected or returns invalid data.
    pub async fn get_space_recent_updates(
        &self,
        params: GetSpaceRecentUpdatesParams,
    ) -> Result<GetSpaceRecentUpdatesResponse> {
        self.0.execute(params).await
    }
}

#[cfg(feature = "writable")]
impl SpaceApi {
    /// Replaces the space notification and returns the updated notification.
    ///
    /// `PUT /api/v2/space/notification`
    ///
    /// # Errors
    ///
    /// Returns an error if the update cannot be sent, is rejected or returns invalid data.
    pub async fn update_space_notification(
        &self,
        params: UpdateSpaceNotificationParams,
    ) -> Result<UpdateSpaceNotificationResponse> {
        self.0.execute(params).await
    }

    /// Uploads a local file and returns its attachment ID, name and size.
    ///
    /// `POST /api/v2/space/attachment`
    ///
    /// # Errors
    ///
    /// Returns [`backlog_api_core::Error::FileRead`] if the file cannot be read.
    /// The upload can also fail during the request or while decoding the response.
    pub async fn upload_attachment(
        &self,
        params: UploadAttachmentParams,
    ) -> Result<UploadAttachmentResponse> {
        self.0.upload_file(params).await
    }
}
