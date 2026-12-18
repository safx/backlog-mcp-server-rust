use backlog_core::ProjectIdOrKey;
use std::fmt::Display;

#[cfg(feature = "client")]
mod file_api;
#[cfg(feature = "client")]
pub use file_api::FileApi;

mod get_file;
mod get_shared_files_list;

pub use get_file::{GetFileParams, GetFileParamsBuilder};
pub use get_shared_files_list::{
    GetSharedFilesListParams, GetSharedFilesListParamsBuilder, GetSharedFilesListResponse,
};

fn files_path(project: &ProjectIdOrKey, resource: impl Display) -> String {
    format!("/api/v2/projects/{project}/files/{resource}")
}
