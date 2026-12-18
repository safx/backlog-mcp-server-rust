use backlog_api_core::Result;
use backlog_client::Client;
use backlog_core::identifier::ActivityId;

use super::get_activity::{GetActivityParams, GetActivityResponse};

/// Fetches individual activities using a configured Backlog client.
#[derive(Debug, Clone)]
pub struct ActivityApi(Client);

impl ActivityApi {
    /// Creates a new `ActivityApi` instance with the given HTTP client.
    pub fn new(client: Client) -> Self {
        Self(client)
    }

    /// Fetches an activity and its notifications from `GET /api/v2/activities/:activityId`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails, Backlog returns an error status,
    /// or the response cannot be decoded as an activity.
    pub async fn get_activity(
        &self,
        activity_id: impl Into<ActivityId>,
    ) -> Result<GetActivityResponse> {
        let params = GetActivityParams {
            activity_id: activity_id.into(),
        };
        self.0.execute(params).await
    }
}
