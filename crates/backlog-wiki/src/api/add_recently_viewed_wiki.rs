use crate::models::Wiki;
use backlog_api_core::{HttpMethod, IntoRequest};
use backlog_core::identifier::WikiId;
use serde::Serialize;

pub type AddRecentlyViewedWikiResponse = Wiki;

/// Parameters for adding a recently viewed wiki
///
/// Corresponds to `POST /api/v2/users/myself/recentlyViewedWikis`.
#[derive(Debug, Clone)]
pub struct AddRecentlyViewedWikiParams {
    /// Wiki ID
    pub wiki_id: WikiId,
}

impl AddRecentlyViewedWikiParams {
    fn form_pair(&self) -> (&'static str, String) {
        ("wikiId", self.wiki_id.to_string())
    }
}

impl From<&AddRecentlyViewedWikiParams> for Vec<(String, String)> {
    fn from(params: &AddRecentlyViewedWikiParams) -> Self {
        let (key, value) = params.form_pair();
        vec![(key.to_owned(), value)]
    }
}

impl IntoRequest for AddRecentlyViewedWikiParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        super::path::RECENTLY_VIEWED.to_owned()
    }

    fn to_form(&self) -> impl Serialize {
        vec![self.form_pair()]
    }
}
