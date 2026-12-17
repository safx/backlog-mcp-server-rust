use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_api_macros::ToFormParams;
use backlog_core::ProjectIdOrKey;
use serde::Serialize;

pub type UpdateStatusOrderResponse = Vec<backlog_domain_models::Status>;

#[derive(Debug, Clone, ToFormParams)]
pub struct UpdateStatusOrderParams {
    #[form(skip)]
    pub project_id_or_key: ProjectIdOrKey,
    #[form(array, name = "statusId")]
    pub status_ids: Vec<backlog_core::identifier::StatusId>,
}

impl UpdateStatusOrderParams {
    pub fn new(
        project_id_or_key: impl Into<ProjectIdOrKey>,
        status_ids: Vec<backlog_core::identifier::StatusId>,
    ) -> Self {
        Self {
            project_id_or_key: project_id_or_key.into(),
            status_ids,
        }
    }
}

impl IntoRequest for UpdateStatusOrderParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Patch
    }

    fn path(&self) -> String {
        format!(
            "/api/v2/projects/{}/statuses/updateDisplayOrder",
            self.project_id_or_key
        )
    }

    fn to_form(&self) -> impl Serialize {
        Vec::<(String, String)>::from(self)
    }
}
