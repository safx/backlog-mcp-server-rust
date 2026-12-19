use backlog_core::IssueIdOrKey;
use serde::{Serialize, Serializer};
use std::borrow::Cow;

/// Adding a watching sends the issue first. Updating sends only the optional note.
pub(super) struct WatchingForm<'a> {
    pub(super) issue_id_or_key: Option<&'a IssueIdOrKey>,
    pub(super) note: Option<&'a str>,
}

impl WatchingForm<'_> {
    fn pairs(&self) -> impl Iterator<Item = (&'static str, Cow<'_, str>)> {
        let issue = self
            .issue_id_or_key
            .map(|issue| ("issueIdOrKey", Cow::Owned(issue.to_string())));
        let note = self.note.map(|note| ("note", Cow::Borrowed(note)));
        issue.into_iter().chain(note)
    }

    pub(super) fn to_owned_pairs(&self) -> Vec<(String, String)> {
        self.pairs()
            .map(|(key, value)| (key.to_owned(), value.into_owned()))
            .collect()
    }
}

impl Serialize for WatchingForm<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.pairs())
    }
}
