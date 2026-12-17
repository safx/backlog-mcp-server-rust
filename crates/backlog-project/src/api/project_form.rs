use std::borrow::Cow;

/// The ordered form fields shared by project creation and updates.
/// Only the typed formatting rule on updates needs conversion to an owned string.
pub(super) struct ProjectForm<'a> {
    pub(super) name: Option<&'a str>,
    pub(super) key: Option<&'a str>,
    pub(super) chart_enabled: Option<bool>,
    pub(super) use_resolved_for_chart: Option<bool>,
    pub(super) subtasking_enabled: Option<bool>,
    pub(super) project_leader_can_edit_project_leader: Option<bool>,
    pub(super) use_wiki: Option<bool>,
    pub(super) use_file_sharing: Option<bool>,
    pub(super) use_wiki_tree_view: Option<bool>,
    pub(super) use_subversion: Option<bool>,
    pub(super) use_git: Option<bool>,
    pub(super) use_original_image_size_at_wiki: Option<bool>,
    pub(super) text_formatting_rule: Option<Cow<'a, str>>,
    pub(super) archived: Option<bool>,
    pub(super) use_dev_attributes: Option<bool>,
}

impl<'a> ProjectForm<'a> {
    fn pairs(self) -> impl Iterator<Item = (&'static str, Cow<'a, str>)> {
        fn flag(value: Option<bool>) -> Option<Cow<'static, str>> {
            value.map(|enabled| Cow::Borrowed(if enabled { "true" } else { "false" }))
        }

        [
            ("name", self.name.map(Cow::Borrowed)),
            ("key", self.key.map(Cow::Borrowed)),
            ("chartEnabled", flag(self.chart_enabled)),
            ("useResolvedForChart", flag(self.use_resolved_for_chart)),
            ("subtaskingEnabled", flag(self.subtasking_enabled)),
            (
                "projectLeaderCanEditProjectLeader",
                flag(self.project_leader_can_edit_project_leader),
            ),
            ("useWiki", flag(self.use_wiki)),
            ("useFileSharing", flag(self.use_file_sharing)),
            ("useWikiTreeView", flag(self.use_wiki_tree_view)),
            ("useSubversion", flag(self.use_subversion)),
            ("useGit", flag(self.use_git)),
            (
                "useOriginalImageSizeAtWiki",
                flag(self.use_original_image_size_at_wiki),
            ),
            ("textFormattingRule", self.text_formatting_rule),
            ("archived", flag(self.archived)),
            ("useDevAttributes", flag(self.use_dev_attributes)),
        ]
        .into_iter()
        .filter_map(|(key, value)| value.map(|value| (key, value)))
    }

    pub(super) fn into_pairs(self) -> Vec<(&'static str, Cow<'a, str>)> {
        self.pairs().collect()
    }

    pub(super) fn into_owned_pairs(self) -> Vec<(String, String)> {
        self.pairs()
            .map(|(key, value)| (key.to_owned(), value.into_owned()))
            .collect()
    }
}
