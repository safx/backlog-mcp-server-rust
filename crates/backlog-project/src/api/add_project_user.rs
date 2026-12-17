use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::{ProjectIdOrKey, User};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct AddProjectUserParams {
    #[serde(skip)]
    pub project_id_or_key: ProjectIdOrKey,
    #[serde(rename = "userId")]
    pub user_id: u32,
}

impl AddProjectUserParams {
    pub fn new(project_id_or_key: impl Into<ProjectIdOrKey>, user_id: u32) -> Self {
        Self {
            project_id_or_key: project_id_or_key.into(),
            user_id,
        }
    }
}

pub type AddProjectUserResponse = User;

impl IntoRequest for AddProjectUserParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        format!("/api/v2/projects/{}/users", self.project_id_or_key)
    }

    fn to_form(&self) -> impl Serialize {
        self
    }
}
