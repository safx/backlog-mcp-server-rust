use super::project_form::ProjectForm;
use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::{ProjectIdOrKey, TextFormattingRule};
use backlog_domain_models::Project;
use serde::Serialize;

pub type UpdateProjectResponse = Project;

#[derive(Debug, Clone)]
pub struct UpdateProjectParams {
    project_id_or_key: ProjectIdOrKey,
    pub name: Option<String>,
    pub key: Option<String>,
    pub chart_enabled: Option<bool>,
    pub use_resolved_for_chart: Option<bool>,
    pub subtasking_enabled: Option<bool>,
    pub project_leader_can_edit_project_leader: Option<bool>,
    pub use_wiki: Option<bool>,
    pub use_file_sharing: Option<bool>,
    pub use_wiki_tree_view: Option<bool>,
    pub use_subversion: Option<bool>,
    pub use_git: Option<bool>,
    pub use_original_image_size_at_wiki: Option<bool>,
    pub text_formatting_rule: Option<TextFormattingRule>,
    pub archived: Option<bool>,
    pub use_dev_attributes: Option<bool>,
}

impl UpdateProjectParams {
    pub fn new(project_id_or_key: impl Into<ProjectIdOrKey>) -> Self {
        Self {
            project_id_or_key: project_id_or_key.into(),
            name: None,
            key: None,
            chart_enabled: None,
            use_resolved_for_chart: None,
            subtasking_enabled: None,
            project_leader_can_edit_project_leader: None,
            use_wiki: None,
            use_file_sharing: None,
            use_wiki_tree_view: None,
            use_subversion: None,
            use_git: None,
            use_original_image_size_at_wiki: None,
            text_formatting_rule: None,
            archived: None,
            use_dev_attributes: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn chart_enabled(mut self, enabled: bool) -> Self {
        self.chart_enabled = Some(enabled);
        self
    }

    pub fn use_resolved_for_chart(mut self, use_resolved: bool) -> Self {
        self.use_resolved_for_chart = Some(use_resolved);
        self
    }

    pub fn subtasking_enabled(mut self, enabled: bool) -> Self {
        self.subtasking_enabled = Some(enabled);
        self
    }

    pub fn project_leader_can_edit_project_leader(mut self, can_edit: bool) -> Self {
        self.project_leader_can_edit_project_leader = Some(can_edit);
        self
    }

    pub fn use_wiki(mut self, use_wiki: bool) -> Self {
        self.use_wiki = Some(use_wiki);
        self
    }

    pub fn use_file_sharing(mut self, use_file_sharing: bool) -> Self {
        self.use_file_sharing = Some(use_file_sharing);
        self
    }

    pub fn use_wiki_tree_view(mut self, use_tree_view: bool) -> Self {
        self.use_wiki_tree_view = Some(use_tree_view);
        self
    }

    pub fn use_subversion(mut self, use_svn: bool) -> Self {
        self.use_subversion = Some(use_svn);
        self
    }

    pub fn use_git(mut self, use_git: bool) -> Self {
        self.use_git = Some(use_git);
        self
    }

    pub fn use_original_image_size_at_wiki(mut self, use_original: bool) -> Self {
        self.use_original_image_size_at_wiki = Some(use_original);
        self
    }

    pub fn text_formatting_rule(mut self, rule: TextFormattingRule) -> Self {
        self.text_formatting_rule = Some(rule);
        self
    }

    pub fn archived(mut self, archived: bool) -> Self {
        self.archived = Some(archived);
        self
    }

    pub fn use_dev_attributes(mut self, use_dev: bool) -> Self {
        self.use_dev_attributes = Some(use_dev);
        self
    }

    fn form(&self) -> ProjectForm<'_> {
        ProjectForm {
            name: self.name.as_deref(),
            key: self.key.as_deref(),
            chart_enabled: self.chart_enabled,
            use_resolved_for_chart: self.use_resolved_for_chart,
            subtasking_enabled: self.subtasking_enabled,
            project_leader_can_edit_project_leader: self.project_leader_can_edit_project_leader,
            use_wiki: self.use_wiki,
            use_file_sharing: self.use_file_sharing,
            use_wiki_tree_view: self.use_wiki_tree_view,
            use_subversion: self.use_subversion,
            use_git: self.use_git,
            use_original_image_size_at_wiki: self.use_original_image_size_at_wiki,
            text_formatting_rule: self
                .text_formatting_rule
                .as_ref()
                .map(|rule| rule.to_string().into()),
            archived: self.archived,
            use_dev_attributes: self.use_dev_attributes,
        }
    }
}

impl From<&UpdateProjectParams> for Vec<(String, String)> {
    fn from(params: &UpdateProjectParams) -> Self {
        params.form().into_owned_pairs()
    }
}

impl IntoRequest for UpdateProjectParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Patch
    }

    fn path(&self) -> String {
        format!("/api/v2/projects/{}", self.project_id_or_key)
    }

    fn to_form(&self) -> impl Serialize {
        self.form().into_pairs()
    }
}
