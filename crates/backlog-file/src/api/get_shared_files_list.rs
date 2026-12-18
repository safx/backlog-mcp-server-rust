use crate::models::SharedFile;
use backlog_api_core::IntoRequest;
use backlog_core::ProjectIdOrKey;
use derive_builder::Builder;
use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use serde::Serialize;

// Leave '/' untouched so the entire path can be encoded at once, including empty segments.
// Escape '%' because the caller supplies directory names as plain text.
const DIRECTORY_PATH: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'`')
    .add(b'{')
    .add(b'}');

/// Files and subdirectories returned for a project directory.
pub type GetSharedFilesListResponse = Vec<SharedFile>;

/// Parameters for listing a project directory.
///
/// Corresponds to `GET /api/v2/projects/:projectIdOrKey/files/metadata/:path`.
#[derive(Debug, Clone, PartialEq, Builder, Serialize)]
#[serde(rename_all = "camelCase")]
#[builder(setter(strip_option))]
pub struct GetSharedFilesListParams {
    /// Project ID or key
    #[builder(setter(into))]
    #[serde(skip)]
    pub project_id_or_key: ProjectIdOrKey,

    /// Unencoded directory path, with `/` between names. Use an empty string for the root.
    #[builder(setter(into))]
    #[serde(skip)]
    pub path: String,

    /// Sort order for the files ("asc" or "desc")
    #[builder(default, setter(into))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,

    /// Offset for pagination
    #[builder(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,

    /// Number of files to retrieve (1-100, default: 20)
    #[builder(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
}

impl IntoRequest for GetSharedFilesListParams {
    fn path(&self) -> String {
        let path = utf8_percent_encode(&self.path, DIRECTORY_PATH);
        super::files_path(&self.project_id_or_key, format_args!("metadata/{path}"))
    }

    fn to_query(&self) -> impl Serialize {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use backlog_core::identifier::ProjectId;

    #[test]
    fn test_path_percent_encodes_special_characters() {
        let params = GetSharedFilesListParamsBuilder::default()
            .project_id_or_key(ProjectId::new(1))
            .path("docs/a?b#c 100%")
            .build()
            .unwrap();

        assert_eq!(
            params.path(),
            "/api/v2/projects/1/files/metadata/docs/a%3Fb%23c%20100%25"
        );
    }

    #[test]
    fn test_path_keeps_already_safe_path_unchanged() {
        let params = GetSharedFilesListParamsBuilder::default()
            .project_id_or_key(ProjectId::new(1))
            .path("docs/2024")
            .build()
            .unwrap();

        assert_eq!(params.path(), "/api/v2/projects/1/files/metadata/docs/2024");
    }
}
