use crate::models::Webhook;
use backlog_api_core::IntoRequest;
use backlog_core::{ProjectIdOrKey, id::WebhookId};
use serde::Serialize;

pub type GetWebhookResponse = Webhook;

#[derive(Debug, Clone)]
pub struct GetWebhookParams {
    pub project_id_or_key: ProjectIdOrKey,
    pub webhook_id: WebhookId,
}

impl IntoRequest for GetWebhookParams {
    fn path(&self) -> String {
        super::webhook_path(&self.project_id_or_key, self.webhook_id)
    }

    fn to_query(&self) -> impl Serialize {
        // The single-webhook query serializes as an empty sequence.
        Vec::<(String, String)>::new()
    }
}
