use std::collections::HashSet;
use std::str::FromStr;
use std::sync::Arc;

use tokio::sync::Mutex;

use backlog_api_client::client::BacklogApiClient;
use backlog_api_client::{
    Document, DocumentComment, DocumentCommentReply, DocumentDetail, DocumentTag,
    DownloadAttachmentParams, DownloadedFile, GetDocumentCommentsParams, GetDocumentCountParams,
    GetDocumentCountResponse, GetDocumentParams, GetDocumentTreeParams, GetDocumentTreeResponse,
    ListDocumentsParamsBuilder,
};
use backlog_core::{
    ProjectIdOrKey, User,
    identifier::{DocumentAttachmentId, DocumentId, ProjectId, UserId},
};
use backlog_document::DocumentAttachment;

#[cfg(feature = "document_writable")]
use super::request::{
    AddDocumentAttachmentRequest, AddDocumentRequest, DeleteDocumentRequest, DocumentTagsRequest,
    EditDocumentContentRequest, UpdateDocumentContentRequest, UpdateDocumentRequest,
};
use super::request::{
    DownloadDocumentAttachmentRequest, GetDocumentCommentsRequest, GetDocumentContentRequest,
    GetDocumentCountRequest, GetDocumentDetailsRequest, GetDocumentTreeRequest,
    ListDocumentsRequest,
};

use super::content;
use crate::access_control::AccessControl;
use crate::error::{Error, Result};
use regex::Regex;
use serde::Serialize;

#[cfg(feature = "document_writable")]
use backlog_api_client::{
    AddDocumentAttachmentParams, AddDocumentParams, AddDocumentTagParams, AddDocumentTagResponse,
    DeleteDocumentParams, DeleteDocumentResponse, RemoveDocumentTagParams,
    UpdateDocumentContentParams, UpdateDocumentContentResponse, UpdateDocumentParams,
};
#[cfg(feature = "document_writable")]
use backlog_document::DocumentResponse;

fn parameter_error(error: impl std::fmt::Display) -> Error {
    Error::Parameter(error.to_string())
}

/// Metadata for one page of a document body; `text` is returned as a separate text block.
#[derive(Debug, Serialize)]
pub(crate) struct DocumentContentPage {
    pub document_id: String,
    pub title: String,
    pub updated: String,
    pub total_lines: u32,
    pub returned_lines: u32,
    pub next_line: Option<u32>,
    pub truncated_line: Option<u32>,
    #[serde(skip)]
    pub text: String,
}

/// One `document_list_get` row. The body is omitted because the list API returns it in full
/// for every row; with a keyword, `matches` keeps the body lines that explain the hit.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentSummary {
    pub id: DocumentId,
    pub project_id: ProjectId,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<String>,
    pub status_id: i32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<DocumentTag>,
    pub created_user: User,
    pub created: String,
    pub updated_user: User,
    pub updated: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matches: Option<String>,
}

const MAX_MATCH_LINES: u32 = 5;

impl DocumentSummary {
    fn new(document: Document, keyword: Option<&Regex>) -> Self {
        let matches = keyword.map(|re| {
            let plain = content::normalize_newlines(&document.plain);
            content::page(&plain, 1, MAX_MATCH_LINES, Some(re)).text
        });
        Self {
            id: document.id,
            project_id: document.project_id,
            title: document.title,
            emoji: document.emoji,
            status_id: document.status_id,
            tags: document.tags,
            created_user: document.created_user,
            created: document.created.to_rfc3339(),
            updated_user: document.updated_user,
            updated: document.updated.to_rfc3339(),
            matches,
        }
    }
}

/// `document_details_get` result: `DocumentDetail` without the ProseMirror `json`, which was
/// 61% of a measured 90,167-character response and is never what the LLM reads.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentDetailResponse {
    pub id: DocumentId,
    pub project_id: ProjectId,
    pub title: String,
    pub plain: String,
    pub status_id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<DocumentAttachment>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<DocumentTag>,
    pub created_user: User,
    pub created: String,
    pub updated_user: User,
    pub updated: String,
}

impl From<DocumentDetail> for DocumentDetailResponse {
    fn from(document: DocumentDetail) -> Self {
        Self {
            id: document.id,
            project_id: document.project_id,
            title: document.title,
            plain: document.plain,
            status_id: document.status_id,
            emoji: document.emoji,
            attachments: document.attachments,
            tags: document.tags,
            created_user: document.created_user,
            created: document.created.to_rfc3339(),
            updated_user: document.updated_user,
            updated: document.updated.to_rfc3339(),
        }
    }
}

/// `document_comment_list_get` row: `DocumentComment` without `content`, the ProseMirror form
/// of `plain`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentCommentResponse {
    pub id: String,
    pub document_id: DocumentId,
    pub status_id: i32,
    pub plain: String,
    pub comment_type: String,
    pub created_user_id: UserId,
    pub created: String,
    pub updated_user_id: UserId,
    pub updated: String,
    pub created_user: User,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub replies: Vec<DocumentCommentReplyResponse>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentCommentReplyResponse {
    pub id: String,
    pub document_id: DocumentId,
    pub comment_id: String,
    pub plain: String,
    pub created_user_id: UserId,
    pub created: String,
    pub updated_user_id: UserId,
    pub updated: String,
    pub created_user: User,
}

impl From<DocumentComment> for DocumentCommentResponse {
    fn from(comment: DocumentComment) -> Self {
        Self {
            id: comment.id,
            document_id: comment.document_id,
            status_id: comment.status_id,
            plain: comment.plain,
            comment_type: comment.comment_type,
            created_user_id: comment.created_user_id,
            created: comment.created.to_rfc3339(),
            updated_user_id: comment.updated_user_id,
            updated: comment.updated.to_rfc3339(),
            created_user: comment.created_user,
            replies: comment.replies.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<DocumentCommentReply> for DocumentCommentReplyResponse {
    fn from(reply: DocumentCommentReply) -> Self {
        Self {
            id: reply.id,
            document_id: reply.document_id,
            comment_id: reply.comment_id,
            plain: reply.plain,
            created_user_id: reply.created_user_id,
            created: reply.created.to_rfc3339(),
            updated_user_id: reply.updated_user_id,
            updated: reply.updated.to_rfc3339(),
            created_user: reply.created_user,
        }
    }
}

fn keyword_regex(keyword: &str) -> Option<Regex> {
    let words: Vec<_> = keyword.split_whitespace().map(regex::escape).collect();
    if words.is_empty() {
        return None;
    }
    Some(Regex::new(&format!("(?i){}", words.join("|"))).expect("escaped words form a valid regex"))
}

/// Slim result of a document write; the caller already has the content it sent.
#[cfg(feature = "document_writable")]
#[derive(Debug, Serialize)]
pub(crate) struct ContentWriteResult {
    pub document_id: String,
    pub title: String,
    pub updated: String,
    /// `"NO_CHANGE"` when the server found the result identical to the current content.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

#[cfg(feature = "document_writable")]
impl From<DocumentResponse> for ContentWriteResult {
    fn from(document: DocumentResponse) -> Self {
        Self {
            document_id: document.id.to_string(),
            title: document.title,
            updated: document.updated.to_rfc3339(),
            code: None,
        }
    }
}

#[cfg(feature = "document_writable")]
impl From<UpdateDocumentContentResponse> for ContentWriteResult {
    fn from(response: UpdateDocumentContentResponse) -> Self {
        Self {
            code: response.code,
            ..response.document.into()
        }
    }
}

#[cfg(feature = "document_writable")]
#[derive(Debug, Serialize)]
pub(crate) struct ContentEditResult {
    #[serde(flatten)]
    pub result: ContentWriteResult,
    /// Occurrences replaced in the submitted body (not proof of what was stored).
    pub replacements: usize,
}

/// Fetches the document and checks project access on it (one GET).
async fn fetch_document(
    client: &BacklogApiClient,
    document_id: &DocumentId,
    access_control: &AccessControl,
) -> Result<DocumentDetail> {
    let document = client
        .document()
        .get_document(GetDocumentParams::new(document_id.clone()))
        .await?;
    access_control
        .check_project_access_by_id_async(&document.project_id, client)
        .await?;
    Ok(document)
}

pub(crate) async fn get_document_content_bridge(
    client: Arc<Mutex<BacklogApiClient>>,
    req: GetDocumentContentRequest,
    access_control: &AccessControl,
) -> Result<DocumentContentPage> {
    let document_id = DocumentId::from_str(req.document_id.trim()).map_err(parameter_error)?;
    let search = req
        .search
        .as_deref()
        .map(Regex::new)
        .transpose()
        .map_err(parameter_error)?;
    let client_guard = client.lock().await;
    let document = fetch_document(&client_guard, &document_id, access_control).await?;
    let plain = content::normalize_newlines(&document.plain);
    let page = content::page(
        &plain,
        req.start_line.unwrap_or(1),
        req.limit.unwrap_or(content::DEFAULT_LIMIT),
        search.as_ref(),
    );
    Ok(DocumentContentPage {
        document_id: document.id.to_string(),
        title: document.title,
        updated: document.updated.to_rfc3339(),
        total_lines: plain.lines().count() as u32,
        returned_lines: page.returned_lines,
        next_line: page.next_line,
        truncated_line: page.truncated_line,
        text: page.text,
    })
}

/// Read-modify-write under the client lock. The API has no version parameter, so an edit
/// made elsewhere between the GET and the PATCH can still be overwritten.
#[cfg(feature = "document_writable")]
pub(crate) async fn edit_document_content_bridge(
    client: Arc<Mutex<BacklogApiClient>>,
    req: EditDocumentContentRequest,
    access_control: &AccessControl,
) -> Result<ContentEditResult> {
    let document_id = DocumentId::from_str(req.document_id.trim()).map_err(parameter_error)?;
    let client_guard = client.lock().await;
    let document = fetch_document(&client_guard, &document_id, access_control).await?;
    let plain = content::normalize_newlines(&document.plain);
    let (body, replacements) = content::apply_edit(
        &plain,
        &req.old_string,
        &req.new_string,
        req.replace_all.unwrap_or(false),
    )
    .map_err(Error::Parameter)?;
    let response = client_guard
        .document()
        .update_document_content(UpdateDocumentContentParams::new(document_id, body))
        .await?;
    Ok(ContentEditResult {
        result: response.into(),
        replacements,
    })
}

pub(crate) async fn list_documents_bridge(
    client: Arc<Mutex<BacklogApiClient>>,
    req: ListDocumentsRequest,
    access_control: &AccessControl,
) -> Result<Vec<DocumentSummary>> {
    let keyword = req.keyword.as_deref().and_then(keyword_regex);
    let mut builder = ListDocumentsParamsBuilder::default();
    if let Some(ids) = req.project_ids {
        builder.project_ids(ids.into_iter().map(ProjectId::new).collect::<Vec<_>>());
    }
    if let Some(keyword) = req.keyword {
        builder.keyword(keyword);
    }
    if let Some(sort) = req.sort {
        builder.sort(sort);
    }
    if let Some(order) = req.order {
        builder.order(order);
    }
    if let Some(offset) = req.offset {
        builder.offset(offset);
    }
    if let Some(count) = req.count {
        builder.count(count);
    }
    let mut params = builder.build().map_err(parameter_error)?;
    params.validate().map_err(parameter_error)?;
    let client = client.lock().await;
    params.project_ids = access_control
        .scope_document_projects(params.project_ids, &client)
        .await?;
    let documents = client.document().list_documents(params).await?;
    if access_control.is_enabled() {
        let mut checked_projects = HashSet::new();
        for document in &documents {
            if checked_projects.insert(document.project_id) {
                access_control
                    .check_project_access_by_id_async(&document.project_id, &client)
                    .await?;
            }
        }
    }
    Ok(documents
        .into_iter()
        .map(|document| DocumentSummary::new(document, keyword.as_ref()))
        .collect())
}

pub(crate) async fn get_document_count_bridge(
    client: Arc<Mutex<BacklogApiClient>>,
    req: GetDocumentCountRequest,
    access_control: &AccessControl,
) -> Result<GetDocumentCountResponse> {
    let project =
        ProjectIdOrKey::from_str(req.project_id_or_key.trim()).map_err(parameter_error)?;
    let client = client.lock().await;
    access_control
        .check_project_access_id_or_key_async(&project, &client)
        .await?;
    Ok(client
        .document()
        .get_document_count(GetDocumentCountParams::new(project))
        .await?)
}

#[cfg(feature = "document_writable")]
async fn check_document_access(
    client: &BacklogApiClient,
    document_id: &DocumentId,
    access_control: &AccessControl,
) -> Result<()> {
    if !access_control.is_enabled() {
        return Ok(());
    }
    let document = client
        .document()
        .get_document(GetDocumentParams::new(document_id.clone()))
        .await?;
    access_control
        .check_project_access_by_id_async(&document.project_id, client)
        .await
}

#[cfg(feature = "document_writable")]
pub(crate) async fn add_document_tag_bridge(
    client: Arc<Mutex<BacklogApiClient>>,
    req: DocumentTagsRequest,
    access_control: &AccessControl,
) -> Result<AddDocumentTagResponse> {
    let document_id = DocumentId::from_str(req.document_id.trim()).map_err(parameter_error)?;
    let params = AddDocumentTagParams::new(document_id, req.tag_names);
    params.validate().map_err(parameter_error)?;
    let client = client.lock().await;
    check_document_access(&client, &params.document_id, access_control).await?;
    Ok(client.document().add_document_tag(params).await?)
}

#[cfg(feature = "document_writable")]
pub(crate) async fn remove_document_tag_bridge(
    client: Arc<Mutex<BacklogApiClient>>,
    req: DocumentTagsRequest,
    access_control: &AccessControl,
) -> Result<()> {
    let document_id = DocumentId::from_str(req.document_id.trim()).map_err(parameter_error)?;
    let params = RemoveDocumentTagParams::new(document_id, req.tag_names);
    params.validate().map_err(parameter_error)?;
    let client = client.lock().await;
    check_document_access(&client, &params.document_id, access_control).await?;
    Ok(client.document().remove_document_tag(params).await?)
}

/// Uploaded attachment plus the Markdown that embeds it as an image via `document_content_*`.
#[cfg(feature = "document_writable")]
#[derive(Debug, Serialize)]
pub(crate) struct AddedDocumentAttachment {
    pub attachment_id: u32,
    pub name: String,
    pub size: u64,
    pub url: String,
    pub markdown: String,
}

/// Escapes alt text the way the collaboration service's image tokenizer unescapes it.
#[cfg(feature = "document_writable")]
fn markdown_image_alt(name: &str) -> String {
    name.replace('\\', "\\\\")
        .replace("\r\n", " ")
        .replace(['\r', '\n'], " ")
        .replace(']', "\\]")
}

/// Upper bound for one upload; the whole file is buffered in memory before sending.
#[cfg(feature = "document_writable")]
const MAX_UPLOAD_BYTES: u64 = 50 * 1024 * 1024;

#[cfg(feature = "document_writable")]
fn uploadable_file(
    file_path: &str,
    upload_dirs: &[std::path::PathBuf],
) -> Result<std::path::PathBuf> {
    if upload_dirs.is_empty() {
        return Err(parameter_error(
            "uploads are disabled: set BACKLOG_UPLOAD_DIRS to the directories files may be read from",
        ));
    }
    let path = std::path::Path::new(file_path);
    if !path.is_absolute() {
        return Err(parameter_error(format!(
            "file_path must be absolute: {file_path}"
        )));
    }
    // The resolved path is uploaded, not the given one, so re-pointing the given symlink after
    // the check has no effect. Replacing the resolved file, or a directory on its path, before
    // the read is not prevented: that needs a no-follow open of every path component, and
    // whoever can do it can already write inside BACKLOG_UPLOAD_DIRS.
    let resolved = path
        .canonicalize()
        .map_err(|e| parameter_error(format!("cannot read file_path {file_path}: {e}")))?;
    if !upload_dirs.iter().any(|dir| resolved.starts_with(dir)) {
        return Err(parameter_error(format!(
            "file_path is outside BACKLOG_UPLOAD_DIRS: {file_path}"
        )));
    }
    let metadata = std::fs::metadata(&resolved)
        .map_err(|e| parameter_error(format!("cannot read file_path {file_path}: {e}")))?;
    if !metadata.is_file() {
        return Err(parameter_error(format!(
            "file_path is not a regular file: {file_path}"
        )));
    }
    if metadata.len() > MAX_UPLOAD_BYTES {
        return Err(parameter_error(format!(
            "file_path is {} bytes; the limit is {MAX_UPLOAD_BYTES}",
            metadata.len()
        )));
    }
    Ok(resolved)
}

#[cfg(feature = "document_writable")]
pub(crate) async fn add_document_attachment_bridge(
    client: Arc<Mutex<BacklogApiClient>>,
    req: AddDocumentAttachmentRequest,
    access_control: &AccessControl,
    upload_dirs: &[std::path::PathBuf],
) -> Result<AddedDocumentAttachment> {
    use backlog_core::identifier::Identifier;

    let document_id = DocumentId::from_str(req.document_id.trim()).map_err(parameter_error)?;
    let file_path = uploadable_file(&req.file_path, upload_dirs)?;
    let client = client.lock().await;
    // Unlike tag mutations, the document is always fetched: its project key is part of the URL.
    let document = client
        .document()
        .get_document(GetDocumentParams::new(document_id.clone()))
        .await?;
    access_control
        .check_project_access_by_id_async(&document.project_id, &client)
        .await?;
    let project = access_control
        .project_cache()
        .get_by_id(&document.project_id, &client)
        .await?;
    let attachment = client
        .document()
        .add_document_attachment(AddDocumentAttachmentParams::new(
            document_id.clone(),
            file_path,
        ))
        .await?;
    let url = format!(
        "/document/backend/{}/{}/file/{}",
        project.project_key, document_id, attachment.id
    );
    Ok(AddedDocumentAttachment {
        markdown: format!("![{}]({url})", markdown_image_alt(&attachment.name)),
        attachment_id: attachment.id.value(),
        name: attachment.name,
        size: attachment.size,
        url,
    })
}

pub(crate) async fn get_document_details(
    client: Arc<Mutex<BacklogApiClient>>,
    req: GetDocumentDetailsRequest,
    access_control: &AccessControl,
) -> Result<DocumentDetailResponse> {
    let client_guard = client.lock().await;
    let document_id = DocumentId::from_str(req.document_id.trim())?;
    let params = GetDocumentParams::new(document_id.clone());
    let document = client_guard.document().get_document(params).await?;

    // Check project access
    access_control
        .check_project_access_by_id_async(&document.project_id, &client_guard)
        .await?;

    Ok(document.into())
}

pub(crate) async fn get_document_comments_bridge(
    client: Arc<Mutex<BacklogApiClient>>,
    req: GetDocumentCommentsRequest,
    access_control: &AccessControl,
) -> Result<Vec<DocumentCommentResponse>> {
    let client_guard = client.lock().await;
    let document_id = DocumentId::from_str(req.document_id.trim())?;

    // Comments carry no project id, so resolve it via the document first
    let document = client_guard
        .document()
        .get_document(GetDocumentParams::new(document_id.clone()))
        .await?;

    access_control
        .check_project_access_by_id_async(&document.project_id, &client_guard)
        .await?;

    let comments = client_guard
        .document()
        .get_document_comments(GetDocumentCommentsParams::new(document_id))
        .await?;
    Ok(comments.into_iter().map(Into::into).collect())
}

pub(crate) async fn download_document_attachment_bridge(
    client: Arc<Mutex<BacklogApiClient>>,
    req: DownloadDocumentAttachmentRequest,
    access_control: &AccessControl,
) -> Result<DownloadedFile> {
    let client_guard = client.lock().await;
    let document_id = DocumentId::from_str(req.document_id.trim())?;

    // First get document details to check project access
    let document = client_guard
        .document()
        .get_document(GetDocumentParams::new(document_id.clone()))
        .await?;

    // Check project access
    access_control
        .check_project_access_by_id_async(&document.project_id, &client_guard)
        .await?;

    let attachment_id = DocumentAttachmentId::new(req.attachment_id);
    let params = DownloadAttachmentParams::new(document_id, attachment_id);
    client_guard
        .document()
        .download_attachment(params)
        .await
        .map_err(crate::error::Error::from)
}

pub(crate) async fn get_document_tree_tool(
    client: Arc<Mutex<BacklogApiClient>>,
    req: GetDocumentTreeRequest,
    access_control: &AccessControl,
) -> Result<GetDocumentTreeResponse> {
    let client_guard = client.lock().await;
    let project_id_or_key_val = ProjectIdOrKey::from_str(req.project_id_or_key.trim())?;

    // Check project access with parsed type
    access_control
        .check_project_access_id_or_key_async(&project_id_or_key_val, &client_guard)
        .await?;
    // Construct directly instead of using the builder, to sidestep the E0599 error for now.
    let params = GetDocumentTreeParams {
        project_id_or_key: project_id_or_key_val,
    };

    client_guard
        .document()
        .get_document_tree(params)
        .await
        .map_err(crate::error::Error::from)
}

#[cfg(feature = "document_writable")]
pub(crate) async fn add_document_bridge(
    client: Arc<Mutex<BacklogApiClient>>,
    req: AddDocumentRequest,
    access_control: &AccessControl,
) -> Result<ContentWriteResult> {
    let client_guard = client.lock().await;
    let project_id = ProjectId::new(req.project_id);

    // Check project access first
    access_control
        .check_project_access_by_id_async(&project_id, &client_guard)
        .await?;

    // Build AddDocumentParams
    let mut params = AddDocumentParams::new(project_id);

    if let Some(title) = req.title {
        params = params.title(title);
    }
    if let Some(content) = req.content {
        params = params.content(content);
    }
    if let Some(emoji) = req.emoji {
        params = params.emoji(emoji);
    }
    if let Some(parent_id_str) = req.parent_id {
        let parent_id = DocumentId::from_str(parent_id_str.trim())?;
        params = params.parent_id(parent_id);
    }
    if let Some(add_last) = req.add_last {
        params = params.add_last(add_last);
    }

    Ok(client_guard.document().add_document(params).await?.into())
}

#[cfg(feature = "document_writable")]
pub(crate) async fn delete_document_bridge(
    client: Arc<Mutex<BacklogApiClient>>,
    req: DeleteDocumentRequest,
    access_control: &AccessControl,
) -> Result<DeleteDocumentResponse> {
    let client_guard = client.lock().await;
    let document_id = DocumentId::from_str(req.document_id.trim())?;

    // First get document details to verify project access
    let document = client_guard
        .document()
        .get_document(GetDocumentParams::new(document_id.clone()))
        .await?;

    // Check project access
    access_control
        .check_project_access_by_id_async(&document.project_id, &client_guard)
        .await?;

    // Delete the document
    let params = DeleteDocumentParams::new(document_id);
    client_guard
        .document()
        .delete_document(params)
        .await
        .map_err(crate::error::Error::from)
}

#[cfg(feature = "document_writable")]
pub(crate) async fn update_document_bridge(
    client: Arc<Mutex<BacklogApiClient>>,
    req: UpdateDocumentRequest,
    access_control: &AccessControl,
) -> Result<ContentWriteResult> {
    if req.title.is_none() && req.emoji.is_none() {
        return Err(crate::error::Error::Parameter(
            "Nothing to update. Provide title and/or emoji.".to_string(),
        ));
    }
    let client_guard = client.lock().await;
    let document_id = DocumentId::from_str(req.document_id.trim())?;
    check_document_access(&client_guard, &document_id, access_control).await?;

    let mut params = UpdateDocumentParams::new(document_id);
    if let Some(title) = req.title {
        params = params.title(title);
    }
    if let Some(emoji) = req.emoji {
        params = params.emoji(emoji);
    }
    Ok(client_guard
        .document()
        .update_document(params)
        .await?
        .into())
}

#[cfg(feature = "document_writable")]
pub(crate) async fn update_document_content_bridge(
    client: Arc<Mutex<BacklogApiClient>>,
    req: UpdateDocumentContentRequest,
    access_control: &AccessControl,
) -> Result<ContentWriteResult> {
    let client_guard = client.lock().await;
    let document_id = DocumentId::from_str(req.document_id.trim())?;
    check_document_access(&client_guard, &document_id, access_control).await?;

    let params = UpdateDocumentContentParams::new(document_id, req.content);
    let response = client_guard
        .document()
        .update_document_content(params)
        .await?;
    Ok(response.into())
}
