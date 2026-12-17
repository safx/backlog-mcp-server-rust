use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::{ProjectIdOrKey, id::TeamId};
use backlog_domain_models::Team;
use serde::Serialize;

/// Parameters for adding a team to a project.
#[derive(Debug, Clone, Serialize)]
pub struct AddProjectTeamParams {
    #[serde(skip)]
    pub project_id_or_key: ProjectIdOrKey,
    #[serde(rename = "teamId")]
    pub team_id: TeamId,
}

impl IntoRequest for AddProjectTeamParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        format!("/api/v2/projects/{}/teams", self.project_id_or_key)
    }

    fn to_form(&self) -> impl Serialize {
        self
    }
}

/// Response type for adding a team to a project.
pub type AddProjectTeamResponse = Team;
