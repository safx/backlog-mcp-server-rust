use backlog_api_core::IntoRequest;
use backlog_api_macros::ToFormParams;
use backlog_core::activity::Activity;
use backlog_core::identifier::{ActivityId, ActivityTypeId};
use serde::Serialize;

/// Activities returned in the order supplied by Backlog.
pub type GetSpaceRecentUpdatesResponse = Vec<Activity>;

/// Filters for the space activity feed. The default sends no query string.
#[derive(Debug, Clone, Default, ToFormParams)]
pub struct GetSpaceRecentUpdatesParams {
    /// Each ID adds an `activityTypeId[]` pair in input order. An empty list omits the filter.
    #[form(array, name = "activityTypeId")]
    pub activity_type_ids: Option<Vec<ActivityTypeId>>,

    pub min_id: Option<ActivityId>,
    pub max_id: Option<ActivityId>,

    pub count: Option<u32>,
    pub order: Option<String>,
}

impl IntoRequest for GetSpaceRecentUpdatesParams {
    fn path(&self) -> String {
        "/api/v2/space/activities".to_string()
    }

    fn to_query(&self) -> impl Serialize {
        self.to_form()
    }
}
