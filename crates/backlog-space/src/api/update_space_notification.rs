use super::NOTIFICATION_PATH;
use crate::models::SpaceNotification;
use backlog_api_core::{HttpMethod, IntoRequest};
use serde::Serialize;

/// The notification returned after an update.
pub type UpdateSpaceNotificationResponse = SpaceNotification;

/// Replaces the notification displayed in the space.
#[derive(Debug, Clone)]
pub struct UpdateSpaceNotificationParams {
    /// An empty string clears the notification.
    pub content: String,
}

impl UpdateSpaceNotificationParams {
    /// Sets the complete notification text.
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
        }
    }

    fn content_pair(&self) -> (&'static str, &str) {
        ("content", &self.content)
    }

    /// Returns the unescaped form pairs as owned strings.
    pub fn to_form(&self) -> Vec<(String, String)> {
        let (key, value) = self.content_pair();
        vec![(key.to_owned(), value.to_owned())]
    }
}

impl From<&UpdateSpaceNotificationParams> for Vec<(String, String)> {
    fn from(params: &UpdateSpaceNotificationParams) -> Self {
        params.to_form()
    }
}

impl IntoRequest for UpdateSpaceNotificationParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Put
    }

    fn path(&self) -> String {
        NOTIFICATION_PATH.to_owned()
    }

    fn to_form(&self) -> impl Serialize {
        vec![self.content_pair()]
    }
}
