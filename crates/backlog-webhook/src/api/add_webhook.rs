use super::form::WebhookForm;
use crate::models::Webhook;
use backlog_api_core::{Error as ApiError, HttpMethod, IntoRequest};
use backlog_core::{ProjectIdOrKey, id::ActivityTypeId};
use derive_builder::Builder;
use serde::Serialize;

pub type AddWebhookResponse = Webhook;

/// A new webhook requires a name and a destination URL.
#[derive(Debug, Clone, Builder)]
#[builder(build_fn(error = "ApiError"), setter(into))]
pub struct AddWebhookParams {
    pub project_id_or_key: ProjectIdOrKey,

    pub name: String,

    pub hook_url: String,

    #[builder(default, setter(strip_option))]
    pub description: Option<String>,

    #[builder(default, setter(strip_option))]
    pub all_event: Option<bool>,

    #[builder(default, setter(strip_option))]
    pub activity_type_ids: Option<Vec<ActivityTypeId>>,
}

impl AddWebhookParams {
    fn form(&self) -> WebhookForm<'_> {
        WebhookForm {
            text: [
                ("name", Some(&self.name)),
                ("hookUrl", Some(&self.hook_url)),
                ("description", self.description.as_deref()),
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

impl From<&AddWebhookParams> for Vec<(String, String)> {
    fn from(params: &AddWebhookParams) -> Self {
        params.to_form()
    }
}

impl IntoRequest for AddWebhookParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        super::webhooks_path(&self.project_id_or_key, "")
    }

    fn to_form(&self) -> impl Serialize {
        self.form().into_pairs()
    }
}
