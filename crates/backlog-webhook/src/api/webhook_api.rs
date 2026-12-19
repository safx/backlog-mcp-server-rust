#[cfg(feature = "writable")]
use super::{
    AddWebhookParams, AddWebhookParamsBuilder, AddWebhookResponse, DeleteWebhookParams,
    DeleteWebhookResponse, UpdateWebhookParams, UpdateWebhookParamsBuilder, UpdateWebhookResponse,
};
use super::{GetWebhookListParams, GetWebhookListResponse, GetWebhookParams, GetWebhookResponse};
use backlog_api_core::Result;
use backlog_client::Client;
use backlog_core::{ProjectIdOrKey, id::WebhookId};

#[derive(Debug, Clone)]
pub struct WebhookApi(Client);

impl WebhookApi {
    pub fn new(client: Client) -> Self {
        Self(client)
    }

    /// List the webhooks in a project.
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/webhooks`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn get_webhook_list(
        &self,
        project_id_or_key: impl Into<ProjectIdOrKey>,
    ) -> Result<GetWebhookListResponse> {
        let params = GetWebhookListParams {
            project_id_or_key: project_id_or_key.into(),
        };
        self.0.execute(params).await
    }

    /// Get webhook information.
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/webhooks/:webhookId`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn get_webhook(
        &self,
        project_id_or_key: impl Into<ProjectIdOrKey>,
        webhook_id: impl Into<WebhookId>,
    ) -> Result<GetWebhookResponse> {
        let params = GetWebhookParams {
            project_id_or_key: project_id_or_key.into(),
            webhook_id: webhook_id.into(),
        };
        self.0.execute(params).await
    }
}

#[cfg(feature = "writable")]
impl WebhookApi {
    /// Start an update for an existing webhook.
    /// Corresponds to `PATCH /api/v2/projects/:projectIdOrKey/webhooks/:webhookId`.
    pub fn update_webhook(
        &self,
        project_id_or_key: impl Into<ProjectIdOrKey>,
        webhook_id: impl Into<WebhookId>,
    ) -> UpdateWebhookParamsBuilder {
        let mut builder = UpdateWebhookParamsBuilder::default();
        builder
            .project_id_or_key(project_id_or_key.into())
            .webhook_id(webhook_id.into());
        builder
    }

    /// Send the changes prepared with [`Self::update_webhook`].
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn execute_update_webhook(
        &self,
        params: UpdateWebhookParams,
    ) -> Result<UpdateWebhookResponse> {
        self.0.execute(params).await
    }

    /// Start building a webhook for a project.
    /// Corresponds to `POST /api/v2/projects/:projectIdOrKey/webhooks`.
    pub fn add_webhook(
        &self,
        project_id_or_key: impl Into<ProjectIdOrKey>,
    ) -> AddWebhookParamsBuilder {
        let mut builder = AddWebhookParamsBuilder::default();
        builder.project_id_or_key(project_id_or_key);
        builder
    }

    /// Create the webhook prepared with [`Self::add_webhook`].
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn execute_add_webhook(
        &self,
        params: AddWebhookParams,
    ) -> Result<AddWebhookResponse> {
        self.0.execute(params).await
    }

    /// Delete a webhook from a project.
    /// Corresponds to `DELETE /api/v2/projects/:projectIdOrKey/webhooks/:webhookId`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the response cannot be decoded.
    pub async fn delete_webhook(
        &self,
        project_id_or_key: impl Into<ProjectIdOrKey>,
        webhook_id: impl Into<WebhookId>,
    ) -> Result<DeleteWebhookResponse> {
        let params = DeleteWebhookParams::new(project_id_or_key, webhook_id);
        self.0.execute(params).await
    }
}
