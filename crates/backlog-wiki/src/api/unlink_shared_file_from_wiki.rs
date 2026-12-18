use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::identifier::{SharedFileId, WikiId};
use backlog_file::models::SharedFile;

/// Response type for unlinking shared file from wiki page operations.
pub type UnlinkSharedFileFromWikiResponse = SharedFile;

/// Parameters for unlinking a shared file from a wiki page.
/// Corresponds to `DELETE /api/v2/wikis/:wikiId/sharedFiles/:id`.
#[derive(Debug, Clone)]
pub struct UnlinkSharedFileFromWikiParams {
    pub wiki_id: WikiId,
    pub shared_file_id: SharedFileId,
}

impl UnlinkSharedFileFromWikiParams {
    /// Creates new parameters for unlinking a shared file from a wiki page.
    pub fn new(wiki_id: impl Into<WikiId>, shared_file_id: impl Into<SharedFileId>) -> Self {
        Self {
            wiki_id: wiki_id.into(),
            shared_file_id: shared_file_id.into(),
        }
    }
}

impl IntoRequest for UnlinkSharedFileFromWikiParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Delete
    }

    fn path(&self) -> String {
        super::path::shared_files(self.wiki_id, format_args!("/{}", self.shared_file_id))
    }
}
