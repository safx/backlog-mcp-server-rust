use backlog_core::identifier::{DocumentId, ProjectId};
use std::borrow::Cow;

/// Ordered fields shared by document creation, metadata updates, and content updates.
#[derive(Default)]
pub(super) struct DocumentForm<'a> {
    pub(super) title: Option<&'a str>,
    pub(super) content: Option<&'a str>,
    pub(super) emoji: Option<&'a str>,
    pub(super) parent_id: Option<&'a DocumentId>,
    pub(super) add_last: Option<bool>,
    pub(super) project_id: Option<ProjectId>,
}

impl<'a> DocumentForm<'a> {
    fn pairs(self) -> impl Iterator<Item = (&'static str, Cow<'a, str>)> {
        let add_last = self
            .add_last
            .map(|last| if last { "true" } else { "false" });
        [
            ("title", self.title.map(Cow::Borrowed)),
            ("content", self.content.map(Cow::Borrowed)),
            ("emoji", self.emoji.map(Cow::Borrowed)),
            (
                "parentId",
                self.parent_id.map(|id| Cow::Borrowed(id.as_str())),
            ),
            ("addLast", add_last.map(Cow::Borrowed)),
            (
                "projectId",
                self.project_id.map(|id| Cow::Owned(id.to_string())),
            ),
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
