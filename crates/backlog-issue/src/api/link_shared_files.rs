use crate::models::SharedFile;
use backlog_api_core::{Error as ApiError, HttpMethod, IntoRequest};
use backlog_api_macros::ToFormParams;
use backlog_core::{IssueIdOrKey, identifier::SharedFileId};
use derive_builder::Builder;
use serde::Serialize;

/// Response type for linking shared files to an issue
pub type LinkSharedFilesToIssueResponse = Vec<SharedFile>;

/// Shared files to associate with an issue.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Builder, ToFormParams)]
#[builder(derive(Debug), build_fn(error = "ApiError"))]
pub struct LinkSharedFilesToIssueParams {
    /// Issue ID or key used in the request path.
    #[builder(setter(into))]
    #[form(skip)]
    pub issue_id_or_key: IssueIdOrKey,
    /// Shared files to link, in request order.
    #[builder(setter(into))]
    #[form(array, name = "fileId")]
    pub shared_file_ids: Vec<SharedFileId>,
}

impl LinkSharedFilesToIssueParams {
    /// Starts building the request parameters.
    #[must_use]
    pub fn builder() -> LinkSharedFilesToIssueParamsBuilder {
        LinkSharedFilesToIssueParamsBuilder::default()
    }
}

impl IntoRequest for LinkSharedFilesToIssueParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        format!("/api/v2/issues/{}/sharedFiles", self.issue_id_or_key)
    }

    fn to_form(&self) -> impl Serialize {
        let params: Vec<(String, String)> = self.into();
        params
    }
}
