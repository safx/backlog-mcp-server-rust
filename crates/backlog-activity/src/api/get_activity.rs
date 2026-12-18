use backlog_api_core::IntoRequest;
use backlog_core::{activity::Activity, identifier::ActivityId};
use serde::Serialize;
use std::collections::BTreeMap;

/// An activity with its associated notifications.
pub type GetActivityResponse = Activity;

/// Parameters for fetching a single activity by ID.
///
/// Corresponds to `GET /api/v2/activities/:activityId`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GetActivityParams {
    /// The activity ID from the activity feed.
    pub activity_id: ActivityId,
}

impl IntoRequest for GetActivityParams {
    fn path(&self) -> String {
        format!("/api/v2/activities/{}", self.activity_id)
    }

    fn to_query(&self) -> impl Serialize {
        // Preserve `{}` in JSON without initializing a hash seed for an empty query.
        BTreeMap::<String, String>::new()
    }
}
