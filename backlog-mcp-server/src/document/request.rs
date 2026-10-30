use backlog_api_client::{DocumentOrder, DocumentSortKey};
use rmcp::schemars;

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct ListDocumentsRequest {
    /// Numeric project IDs. Omit to search participating projects within BACKLOG_PROJECTS.
    #[schemars(length(min = 1))]
    pub project_ids: Option<Vec<u32>>,
    pub keyword: Option<String>,
    pub sort: Option<DocumentSortKey>,
    pub order: Option<DocumentOrder>,
    /// Start position; defaults to 0.
    pub offset: Option<u32>,
    /// Page size; defaults to 20. This is not the total matching count.
    #[schemars(range(min = 1, max = 100))]
    pub count: Option<u32>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct GetDocumentCountRequest {
    /// Project ID or key. Counts one project without keyword filtering.
    pub project_id_or_key: String,
}

#[cfg(feature = "document_writable")]
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct DocumentTagsRequest {
    /// Document ID (32 lowercase hexadecimal characters).
    pub document_id: String,
    /// Names to add or remove. At least one nonblank name is required; names are not normalized.
    #[schemars(length(min = 1))]
    pub tag_names: Vec<String>,
}

#[cfg(feature = "document_writable")]
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct AddDocumentAttachmentRequest {
    /// Document ID (32 lowercase hexadecimal characters). The document must already exist.
    pub document_id: String,
    /// Absolute path of a regular file on the machine running this MCP server.
    /// The file is uploaded under its own file name.
    pub file_path: String,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct GetDocumentDetailsRequest {
    #[schemars(description = "The document id to retrieve details for. 
    This should be in the format 32 digit hex string. Ensure there are no leading or trailing spaces.
    When you access https://example.backlog.com/document/PROJECT/0195faa11fcb7aaab4c4005a7ada4b6f,
    the document id is '0195faa11fcb7aaab4c4005a7ada4b6f'.")]
    pub document_id: String,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct GetDocumentContentRequest {
    /// Document ID (32 lowercase hexadecimal characters).
    pub document_id: String,
    /// 1-based line number to start from. Defaults to 1.
    #[schemars(range(min = 1))]
    pub start_line: Option<u32>,
    /// Maximum number of lines to return. Defaults to 200, maximum 2000.
    #[schemars(range(min = 1, max = 2000))]
    pub limit: Option<u32>,
    /// Regular expression (Rust regex syntax). When set, only matching lines are returned,
    /// each with its line number. Use "(?i)" for case-insensitive matching and "^#{1,6} "
    /// to list Markdown headings.
    pub search: Option<String>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct GetDocumentCommentsRequest {
    #[schemars(description = "The document ID (a 32-digit hexadecimal string).")]
    pub document_id: String,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct DownloadDocumentAttachmentRequest {
    #[schemars(description = "The document ID (a 32-digit hexadecimal string).")]
    pub document_id: String,
    #[schemars(description = "The numeric ID of the attachment to download.")]
    pub attachment_id: u32,
    #[schemars(
        description = "Optional format specification: 'image', 'text', or 'raw'. If not specified, format will be auto-detected."
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct GetDocumentTreeRequest {
    #[schemars(
        description = "The project ID or project key for which to retrieve the document tree. Examples: \"MYPROJECTKEY\", \"123\"."
    )]
    pub project_id_or_key: String,
}

#[cfg(feature = "document_writable")]
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct AddDocumentRequest {
    #[schemars(
        description = "The numeric project ID where the document will be created. Use project_issue_type_list_get to find your project's ID."
    )]
    pub project_id: u32,
    #[schemars(description = "Optional document title.")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[schemars(description = "Optional document content (supports Markdown).")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[schemars(description = "Optional emoji icon displayed beside the title.")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<String>,
    #[schemars(
        description = "Optional parent document ID (32-digit hex string) for hierarchical placement."
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    #[schemars(
        description = "Optional placement order: true = add at end of siblings, false = add at beginning."
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub add_last: Option<bool>,
}

#[cfg(feature = "document_writable")]
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct DeleteDocumentRequest {
    #[schemars(
        description = "The document ID to delete (32-digit hexadecimal string). Example: '0195faa11fcb7aaab4c4005a7ada4b6f'."
    )]
    pub document_id: String,
}

#[cfg(feature = "document_writable")]
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct UpdateDocumentRequest {
    #[schemars(description = "The document ID to update (32-digit hexadecimal string).")]
    pub document_id: String,
    #[schemars(
        description = "New title. Omit to keep the current title; pass an empty string to clear it."
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[schemars(
        description = "New emoji icon. Omit to keep the current emoji; pass an empty string to remove it."
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<String>,
}

#[cfg(feature = "document_writable")]
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct UpdateDocumentContentRequest {
    #[schemars(description = "The document ID to update (32-digit hexadecimal string).")]
    pub document_id: String,
    #[schemars(
        description = "Full replacement body in Markdown. For partial changes to a long document use document_content_edit instead."
    )]
    pub content: String,
}

#[cfg(feature = "document_writable")]
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct EditDocumentContentRequest {
    /// Document ID (32 lowercase hexadecimal characters).
    pub document_id: String,
    /// Exact text to replace, copied verbatim (including indentation and line breaks) from
    /// document_content_get output without the line-number prefix. Must occur exactly once
    /// unless replace_all is true.
    pub old_string: String,
    /// Replacement text.
    pub new_string: String,
    /// Replace every occurrence instead of requiring a unique match. Defaults to false.
    pub replace_all: Option<bool>,
}
