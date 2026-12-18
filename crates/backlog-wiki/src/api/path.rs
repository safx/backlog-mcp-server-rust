use backlog_core::identifier::{WikiAttachmentId, WikiId};
use std::fmt::Display;

pub(super) const WIKIS: &str = "/api/v2/wikis";
pub(super) const RECENTLY_VIEWED: &str = "/api/v2/users/myself/recentlyViewedWikis";

// Compose nested paths with format_args! to allocate only the final String.
pub(super) fn page(id: WikiId, suffix: impl Display) -> String {
    format!("{WIKIS}/{id}{suffix}")
}

pub(super) fn attachments(id: WikiId, suffix: impl Display) -> String {
    page(id, format_args!("/attachments{suffix}"))
}

pub(super) fn attachment(id: WikiId, attachment_id: WikiAttachmentId) -> String {
    attachments(id, format_args!("/{attachment_id}"))
}

pub(super) fn shared_files(id: WikiId, suffix: impl Display) -> String {
    page(id, format_args!("/sharedFiles{suffix}"))
}
