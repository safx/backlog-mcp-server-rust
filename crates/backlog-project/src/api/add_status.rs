use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::ProjectIdOrKey;
use serde::Serialize;

pub type AddStatusResponse = backlog_domain_models::Status;

#[derive(Debug, Clone, Serialize)]
pub struct AddStatusParams {
    #[serde(skip)]
    pub project_id_or_key: ProjectIdOrKey,
    pub name: String,
    pub color: backlog_domain_models::StatusColor,
}

impl AddStatusParams {
    pub fn new(
        project_id_or_key: impl Into<ProjectIdOrKey>,
        name: impl Into<String>,
        color: backlog_domain_models::StatusColor,
    ) -> Self {
        Self {
            project_id_or_key: project_id_or_key.into(),
            name: name.into(),
            color,
        }
    }
}

impl IntoRequest for AddStatusParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        format!("/api/v2/projects/{}/statuses", self.project_id_or_key)
    }

    fn to_form(&self) -> impl Serialize {
        self
    }
}
