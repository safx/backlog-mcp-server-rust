use super::form::WebhookForm;
use crate::models::Webhook;
use backlog_api_core::{Error as ApiError, HttpMethod, IntoRequest};
use backlog_core::{
    ProjectIdOrKey,
    id::{ActivityTypeId, WebhookId},
};
use derive_builder::Builder;
use serde::Serialize;

pub type UpdateWebhookResponse = Webhook;

/// Only fields set to `Some` are included in the update. An empty list sends no activity IDs.
#[derive(Debug, Clone, Builder)]
#[builder(build_fn(error = "ApiError"))]
pub struct UpdateWebhookParams {
    pub project_id_or_key: ProjectIdOrKey,

    pub webhook_id: WebhookId,

    #[builder(default, setter(into, strip_option))]
    pub name: Option<String>,

    #[builder(default, setter(into, strip_option))]
    pub description: Option<String>,

    #[builder(default, setter(into, strip_option))]
    pub hook_url: Option<String>,

    #[builder(default, setter(strip_option))]
    pub all_event: Option<bool>,

    #[builder(default, setter(strip_option))]
    pub activity_type_ids: Option<Vec<ActivityTypeId>>,
}

impl UpdateWebhookParams {
    fn form(&self) -> WebhookForm<'_> {
        WebhookForm {
            text: [
                ("name", self.name.as_deref()),
                ("description", self.description.as_deref()),
                ("hookUrl", self.hook_url.as_deref()),
            ],
            all_event: self.all_event,
            activity_type_ids: self.activity_type_ids.as_deref(),
        }
    }

    /// Returns unescaped form fields in request order, preserving repeated keys.
    pub fn to_form(&self) -> Vec<(String, String)> {
        self.form().into_owned_pairs()
    }
}

impl From<&UpdateWebhookParams> for Vec<(String, String)> {
    fn from(params: &UpdateWebhookParams) -> Self {
        params.to_form()
    }
}

impl IntoRequest for UpdateWebhookParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Patch
    }

    fn path(&self) -> String {
        super::webhook_path(&self.project_id_or_key, self.webhook_id)
    }

    fn to_form(&self) -> impl Serialize {
        self.form().into_pairs()
    }
}
