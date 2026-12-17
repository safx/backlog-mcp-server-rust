use super::project_form::ProjectForm;
use backlog_api_core::{HttpMethod, IntoRequest};
use serde::Serialize;

pub type AddProjectResponse = backlog_domain_models::Project;

#[derive(Debug, Clone)]
pub struct AddProjectParams {
    pub name: String,
    pub key: String,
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
    pub text_formatting_rule: Option<String>,
    pub use_dev_attributes: Option<bool>,
}

impl AddProjectParams {
    pub fn new(name: impl Into<String>, key: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            key: key.into(),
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
            use_dev_attributes: None,
        }
    }

    pub fn chart_enabled(mut self, enabled: bool) -> Self {
        self.chart_enabled = Some(enabled);
        self
    }

    pub fn use_resolved_for_chart(mut self, enabled: bool) -> Self {
        self.use_resolved_for_chart = Some(enabled);
        self
    }

    pub fn subtasking_enabled(mut self, enabled: bool) -> Self {
        self.subtasking_enabled = Some(enabled);
        self
    }

    pub fn project_leader_can_edit_project_leader(mut self, enabled: bool) -> Self {
        self.project_leader_can_edit_project_leader = Some(enabled);
        self
    }

    pub fn use_wiki(mut self, enabled: bool) -> Self {
        self.use_wiki = Some(enabled);
        self
    }

    pub fn use_file_sharing(mut self, enabled: bool) -> Self {
        self.use_file_sharing = Some(enabled);
        self
    }

    pub fn use_wiki_tree_view(mut self, enabled: bool) -> Self {
        self.use_wiki_tree_view = Some(enabled);
        self
    }

    pub fn use_subversion(mut self, enabled: bool) -> Self {
        self.use_subversion = Some(enabled);
        self
    }

    pub fn use_git(mut self, enabled: bool) -> Self {
        self.use_git = Some(enabled);
        self
    }

    pub fn use_original_image_size_at_wiki(mut self, enabled: bool) -> Self {
        self.use_original_image_size_at_wiki = Some(enabled);
        self
    }

    pub fn text_formatting_rule(mut self, rule: impl Into<String>) -> Self {
        self.text_formatting_rule = Some(rule.into());
        self
    }

    pub fn use_dev_attributes(mut self, enabled: bool) -> Self {
        self.use_dev_attributes = Some(enabled);
        self
    }

    fn form(&self) -> ProjectForm<'_> {
        ProjectForm {
            name: Some(&self.name),
            key: Some(&self.key),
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
            text_formatting_rule: self.text_formatting_rule.as_deref().map(Into::into),
            archived: None,
            use_dev_attributes: self.use_dev_attributes,
        }
    }
}

impl From<&AddProjectParams> for Vec<(String, String)> {
    fn from(params: &AddProjectParams) -> Self {
        params.form().into_owned_pairs()
    }
}

impl IntoRequest for AddProjectParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        "/api/v2/projects".to_string()
    }

    fn to_form(&self) -> impl Serialize {
        self.form().into_pairs()
    }
}
