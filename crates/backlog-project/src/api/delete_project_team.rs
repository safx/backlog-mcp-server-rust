use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::{ProjectIdOrKey, id::TeamId};
use backlog_domain_models::Team;
use serde::Serialize;

/// Parameters for deleting a team from a project.
#[derive(Debug, Clone, Serialize)]
pub struct DeleteProjectTeamParams {
    #[serde(skip)]
    pub project_id_or_key: ProjectIdOrKey,
    #[serde(rename = "teamId")]
    pub team_id: TeamId,
}

impl IntoRequest for DeleteProjectTeamParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Delete
    }

    fn path(&self) -> String {
        format!("/api/v2/projects/{}/teams", self.project_id_or_key)
    }

    fn to_form(&self) -> impl Serialize {
        self
    }
}

/// Response type for deleting a team from a project.
pub type DeleteProjectTeamResponse = Team;
