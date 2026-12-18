use backlog_api_core::{Error as ApiError, HttpMethod, IntoRequest};
use backlog_api_macros::ToFormParams;
use backlog_core::identifier::{SharedFileId, WikiId};
use backlog_file::models::SharedFile;
use derive_builder::Builder;
use serde::Serialize;

/// Response type for linking shared files to a wiki page
pub type LinkSharedFilesToWikiResponse = Vec<SharedFile>;

/// Parameters for linking shared files to a wiki page.
/// Corresponds to `POST /api/v2/wikis/:wikiId/sharedFiles`.
#[derive(Debug, Clone, Builder, ToFormParams)]
#[builder(build_fn(error = "ApiError"))]
pub struct LinkSharedFilesToWikiParams {
    #[builder(setter(into))]
    #[form(skip)]
    pub wiki_id: WikiId,
    #[builder(setter(into))]
    #[form(array, name = "fileId")]
    pub shared_file_ids: Vec<SharedFileId>,
}

impl LinkSharedFilesToWikiParams {
    /// Creates new parameters for linking shared files to a wiki page.
    pub fn new(wiki_id: impl Into<WikiId>, shared_file_ids: Vec<SharedFileId>) -> Self {
        Self {
            wiki_id: wiki_id.into(),
            shared_file_ids,
        }
    }
}

impl IntoRequest for LinkSharedFilesToWikiParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        super::path::shared_files(self.wiki_id, "")
    }

    fn to_form(&self) -> impl Serialize {
        Vec::<(String, String)>::from(self)
    }
}
