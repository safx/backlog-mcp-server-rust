use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::ProjectIdOrKey;
use backlog_domain_models::Project;

pub type DeleteProjectResponse = Project;

#[derive(Debug, Clone)]
pub struct DeleteProjectParams {
    project_id_or_key: ProjectIdOrKey,
}

impl DeleteProjectParams {
    pub fn new(project_id_or_key: impl Into<ProjectIdOrKey>) -> Self {
        Self {
            project_id_or_key: project_id_or_key.into(),
        }
    }
}

impl IntoRequest for DeleteProjectParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Delete
    }

    fn path(&self) -> String {
        format!("/api/v2/projects/{}", self.project_id_or_key)
    }
}
