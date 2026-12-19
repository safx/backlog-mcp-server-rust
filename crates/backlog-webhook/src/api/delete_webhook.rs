use crate::models::Webhook;
use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::{ProjectIdOrKey, id::WebhookId};

/// Response type for deleting a webhook
pub type DeleteWebhookResponse = Webhook;

/// Parameters for deleting a specific webhook.
/// Corresponds to `DELETE /api/v2/projects/:projectIdOrKey/webhooks/:webhookId`.
#[derive(Debug, Clone)]
pub struct DeleteWebhookParams {
    pub project_id_or_key: ProjectIdOrKey,
    pub webhook_id: WebhookId,
}

impl DeleteWebhookParams {
    pub fn new(
        project_id_or_key: impl Into<ProjectIdOrKey>,
        webhook_id: impl Into<WebhookId>,
    ) -> Self {
        Self {
            project_id_or_key: project_id_or_key.into(),
            webhook_id: webhook_id.into(),
        }
    }
}

impl IntoRequest for DeleteWebhookParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Delete
    }

    fn path(&self) -> String {
        super::webhook_path(&self.project_id_or_key, self.webhook_id)
    }
}
