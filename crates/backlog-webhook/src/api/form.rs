use backlog_core::id::ActivityTypeId;
use std::borrow::Cow;

/// POST and PATCH order their text fields differently but share the event fields.
pub(super) struct WebhookForm<'a> {
    pub(super) text: [(&'static str, Option<&'a str>); 3],
    pub(super) all_event: Option<bool>,
    pub(super) activity_type_ids: Option<&'a [ActivityTypeId]>,
}

impl<'a> WebhookForm<'a> {
    fn pairs(self) -> impl Iterator<Item = (&'static str, Cow<'a, str>)> {
        let text = self
            .text
            .into_iter()
            .filter_map(|(key, value)| value.map(|value| (key, Cow::Borrowed(value))));
        let all_event = self.all_event.map(|all| {
            (
                "allEvent",
                Cow::Borrowed(if all { "true" } else { "false" }),
            )
        });
        let ids = self
            .activity_type_ids
            .unwrap_or_default()
            .iter()
            .map(|id| ("activityTypeId[]", Cow::Owned(id.to_string())));
        text.chain(all_event).chain(ids)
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
