use crate::models::Webhook;
use backlog_api_core::IntoRequest;
use backlog_core::ProjectIdOrKey;
use serde::Serialize;

pub type GetWebhookListResponse = Vec<Webhook>;

#[derive(Debug, Clone)]
pub struct GetWebhookListParams {
    pub project_id_or_key: ProjectIdOrKey,
}

impl IntoRequest for GetWebhookListParams {
    fn path(&self) -> String {
        super::webhooks_path(&self.project_id_or_key, "")
    }

    fn to_query(&self) -> impl Serialize {
        // Preserve the empty map shape without initializing a hash seed.
        std::collections::BTreeMap::<String, String>::new()
    }
}
