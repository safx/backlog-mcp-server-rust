use backlog_core::{ProjectIdOrKey, id::WebhookId};
use std::fmt::Display;

#[cfg(feature = "writable")]
pub mod add_webhook;
#[cfg(feature = "writable")]
pub mod delete_webhook;
#[cfg(feature = "writable")]
mod form;
pub mod get_webhook;
pub mod get_webhook_list;
#[cfg(feature = "writable")]
pub mod update_webhook;
#[cfg(feature = "client")]
pub mod webhook_api;

#[cfg(feature = "writable")]
pub use add_webhook::{AddWebhookParams, AddWebhookParamsBuilder, AddWebhookResponse};
#[cfg(feature = "writable")]
pub use delete_webhook::{DeleteWebhookParams, DeleteWebhookResponse};
pub use get_webhook::{GetWebhookParams, GetWebhookResponse};
pub use get_webhook_list::{GetWebhookListParams, GetWebhookListResponse};
#[cfg(feature = "writable")]
pub use update_webhook::{UpdateWebhookParams, UpdateWebhookParamsBuilder, UpdateWebhookResponse};
#[cfg(feature = "client")]
pub use webhook_api::WebhookApi;

fn webhooks_path(project: &ProjectIdOrKey, suffix: impl Display) -> String {
    format!("/api/v2/projects/{project}/webhooks{suffix}")
}

fn webhook_path(project: &ProjectIdOrKey, id: WebhookId) -> String {
    webhooks_path(project, format_args!("/{id}"))
}
