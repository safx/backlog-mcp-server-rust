use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::identifier::NotificationId;
use serde::Serialize;

#[derive(Debug, Clone)]
pub struct MarkNotificationAsReadParams {
    notification_id: NotificationId,
}

impl MarkNotificationAsReadParams {
    pub fn new(notification_id: impl Into<NotificationId>) -> Self {
        Self {
            notification_id: notification_id.into(),
        }
    }
}

impl IntoRequest for MarkNotificationAsReadParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        format!("/api/v2/notifications/{}/markAsRead", self.notification_id)
    }

    fn to_form(&self) -> impl Serialize {
        Vec::<(String, String)>::new()
    }
}
