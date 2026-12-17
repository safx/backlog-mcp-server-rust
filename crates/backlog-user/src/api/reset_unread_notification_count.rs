use backlog_api_core::{HttpMethod, IntoRequest};
use serde::Serialize;

#[derive(Debug, Clone, Default)]
pub struct ResetUnreadNotificationCountParams;

impl ResetUnreadNotificationCountParams {
    pub fn new() -> Self {
        Self
    }
}

impl IntoRequest for ResetUnreadNotificationCountParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        "/api/v2/notifications/markAsRead".to_string()
    }

    fn to_form(&self) -> impl Serialize {
        Vec::<(String, String)>::new()
    }
}
