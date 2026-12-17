use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::{ApiDate, ProjectIdOrKey};
use serde::Serialize;

pub type UpdateVersionResponse = backlog_domain_models::Milestone;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateVersionParams {
    #[serde(skip)]
    pub project_id_or_key: ProjectIdOrKey,
    #[serde(skip)]
    pub version_id: backlog_core::identifier::MilestoneId,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<ApiDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_due_date: Option<ApiDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
}

impl UpdateVersionParams {
    pub fn new(
        project_id_or_key: impl Into<ProjectIdOrKey>,
        version_id: impl Into<backlog_core::identifier::MilestoneId>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            project_id_or_key: project_id_or_key.into(),
            version_id: version_id.into(),
            name: name.into(),
            description: None,
            start_date: None,
            release_due_date: None,
            archived: None,
        }
    }
}

impl IntoRequest for UpdateVersionParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Patch
    }

    fn path(&self) -> String {
        format!(
            "/api/v2/projects/{}/versions/{}",
            self.project_id_or_key, self.version_id
        )
    }

    fn to_form(&self) -> impl Serialize {
        self
    }
}
