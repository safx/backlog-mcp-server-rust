#![allow(unused_imports, dead_code)]

use crate::file_utils::{FileFormat, SerializableFile};
#[cfg(feature = "issue_writable")]
use crate::issue::request::{
    AddIssueRequest, AddRelatedIssueRequest, RemoveRelatedIssueRequest, UpdateCommentRequest,
};
use crate::issue::request::{
    GetIssueCommentsRequest, GetIssueSharedFilesRequest, GetRelatedIssuesRequest,
    UpdateIssueRequest,
};
use crate::issue::response_transformer::{IssueResponse, RelatedIssueResponse};
use crate::{
    document::{
        self,
        request::{
            DownloadDocumentAttachmentRequest, GetDocumentCommentsRequest,
            GetDocumentContentRequest, GetDocumentCountRequest, GetDocumentDetailsRequest,
            GetDocumentTreeRequest, ListDocumentsRequest,
        },
    },
    file::{
        self,
        request::{DownloadSharedFileRequest, GetSharedFilesListRequest},
    },
    git::{
        self,
        request::{
            DownloadPullRequestAttachmentRequest, GetPullRequestAttachmentListRequest,
            GetPullRequestCommentListRequest, GetPullRequestDetailsRequest,
            GetRepositoryDetailsRequest, GetRepositoryListRequest, ListPullRequestsRequest,
        },
    },
    issue::{
        self,
        request::{
            AddCommentRequest, DownloadAttachmentRequest, GetAttachmentListRequest,
            GetIssueDetailsRequest, GetIssuesByMilestoneNameRequest,
            GetVersionMilestoneListRequest,
        },
    },
    project::{
        self,
        request::{
            GetCustomFieldListRequest, GetPrioritiesRequest, GetProjectIssueTypesRequest,
            GetProjectStatusListRequest,
        },
    },
    user::{self, request::GetUserListRequest},
    wiki::{
        self,
        request::{
            DownloadWikiAttachmentRequest, GetWikiAttachmentListRequest, GetWikiDetailRequest,
            GetWikiListRequest,
        },
    },
};

#[cfg(feature = "wiki_writable")]
use crate::wiki::request::UpdateWikiRequest;

#[cfg(feature = "document_writable")]
use crate::document::request::{
    AddDocumentRequest, DeleteDocumentRequest, DocumentTagsRequest, EditDocumentContentRequest,
    UpdateDocumentContentRequest, UpdateDocumentRequest,
};

use crate::access_control::AccessControl;
#[cfg(feature = "git_writable")]
use crate::git::request::AddPullRequestCommentRequest;
use backlog_api_client::client::BacklogApiClient;
use rmcp::handler::server::router::tool;
use rmcp::{
    ErrorData as McpError,
    handler::server::{tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ContentBlock, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};
use std::env;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct Server {
    client: Arc<Mutex<BacklogApiClient>>,
    access_control: AccessControl,
    pub tool_router: ToolRouter<Self>,
}

type McpResult = Result<CallToolResult, McpError>;

#[tool_router]
impl Server {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let base_url = env::var("BACKLOG_BASE_URL")
            .map_err(|_| "BACKLOG_BASE_URL environment variable not set")?;
        let api_key = env::var("BACKLOG_API_KEY")
            .map_err(|_| "BACKLOG_API_KEY environment variable not set")?;
        let prefix = env::var("BACKLOG_PREFIX").unwrap_or("backlog_".to_string());

        eprintln!("Initializing with base_url: {base_url}");

        let client = BacklogApiClient::new(&base_url)?.with_api_key(api_key);
        let access_control = AccessControl::new()?;

        Ok(Self {
            client: Arc::new(Mutex::new(client)),
            access_control,
            tool_router: Self::create_tool_router(&prefix),
        })
    }

    fn create_tool_router(prefix: &str) -> ToolRouter<Self> {
        let mut tool_router = Self::tool_router();
        #[cfg(feature = "document_writable")]
        {
            tool_router += Self::document_writable_tool_router();
        }

        if prefix.is_empty() {
            return tool_router;
        }

        let original_keys: Vec<_> = tool_router.map.keys().cloned().collect();
        for key in original_keys {
            let new_key = format!("{}{}", prefix, key);
            if let Some(mut route) = tool_router.map.remove(&key) {
                // Update the tool name in the attribute
                route.attr.name = new_key.clone().into();
                tool_router.map.insert(new_key.into(), route);
            }
        }
        tool_router
    }

    #[tool(
        description = "Get a list of Git repositories for a specified project. Requires project_id_or_key parameter."
    )]
    async fn git_repository_list_get(
        &self,
        request: Parameters<GetRepositoryListRequest>,
    ) -> McpResult {
        let repositories =
            git::bridge::get_repository_list(self.client.clone(), request.0, &self.access_control)
                .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            repositories,
        )?]))
    }

    #[tool(
        description = "Get details for a specific Git repository. Requires project_id_or_key and repository_id_or_name parameters."
    )]
    async fn git_repository_details_get(
        &self,
        request: Parameters<GetRepositoryDetailsRequest>,
    ) -> McpResult {
        let repository =
            git::bridge::get_repository(self.client.clone(), request.0, &self.access_control)
                .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            repository,
        )?]))
    }

    #[tool(
        description = "Get a list of pull requests for a specified repository. Requires project_id_or_key and repository_id_or_name. Optional: status, assignee_id, issue_id, created_by_id, offset, count."
    )]
    async fn git_pr_list_get(&self, request: Parameters<ListPullRequestsRequest>) -> McpResult {
        let pull_requests = git::bridge::get_pull_request_list(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            pull_requests,
        )?]))
    }

    #[tool(
        description = "Get details for a specific pull request. Requires project_id_or_key, repository_id_or_name, and number (PR number) parameters."
    )]
    async fn git_pr_details_get(
        &self,
        request: Parameters<GetPullRequestDetailsRequest>,
    ) -> McpResult {
        let pull_request =
            git::bridge::get_pull_request(self.client.clone(), request.0, &self.access_control)
                .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            pull_request,
        )?]))
    }

    #[tool(
        description = "Get details for a specific Backlog issue including custom fields. Requires issue_id_or_key parameter (e.g., 'PROJ-123' or issue ID)."
    )]
    async fn issue_details_get(&self, request: Parameters<GetIssueDetailsRequest>) -> McpResult {
        let issue =
            issue::bridge::get_issue_details(self.client.clone(), request.0, &self.access_control)
                .await?;
        let issue_response = IssueResponse::from(issue);
        Ok(CallToolResult::success(vec![ContentBlock::json(
            issue_response,
        )?]))
    }

    #[tool(
        description = "List Backlog documents with optional numeric project_ids, keyword, sort (created/updated), order (asc/desc), offset (default 0), and count (1-100, default 20). Omitted projects search participating projects allowed by BACKLOG_PROJECTS. Returns one page of metadata, not a total count. The body is not included; use document_content_get to read it. With keyword, each document also has 'matches': up to 5 body lines containing the keyword, each prefixed with its line number."
    )]
    async fn document_list_get(&self, request: Parameters<ListDocumentsRequest>) -> McpResult {
        let documents = document::bridge::list_documents_bridge(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            documents,
        )?]))
    }

    #[tool(
        description = "Count documents in one project. Requires project_id_or_key. Returns {count: N}. This endpoint does not support keyword or tag filters and is not a keyword search total."
    )]
    async fn document_count_get(&self, request: Parameters<GetDocumentCountRequest>) -> McpResult {
        let count = document::bridge::get_document_count_bridge(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(count)?]))
    }

    #[tool(
        description = "Get details for a specific Backlog document: title, body as both Markdown ('plain') and ProseMirror JSON ('json'), attachments, tags and metadata. Requires document_id. For long documents, or to read only part of the body, use document_content_get instead."
    )]
    async fn document_details_get(
        &self,
        request: Parameters<GetDocumentDetailsRequest>,
    ) -> McpResult {
        let document = document::bridge::get_document_details(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;

        Ok(CallToolResult::success(vec![ContentBlock::json(document)?]))
    }

    #[tool(
        description = "Read part of a document's Markdown body (no ProseMirror JSON). Returns a JSON block {document_id, title, updated, total_lines, returned_lines, next_line, truncated_line} and a text block of lines formatted as 'LINE_NUMBER<TAB>text'. Pages from start_line (1-based, default 1) for up to limit lines (default 200, max 2000); next_line is set only when more of the document remains, so call again with start_line = next_line. With search (a regex), only matching lines are returned, e.g. search '^#{1,6} ' lists Markdown headings with their line numbers. The text block never exceeds 50,000 bytes: a single longer line is cut at that size and reported in truncated_line. Use this instead of document_details_get for long documents, and to find unique anchors for document_content_edit."
    )]
    async fn document_content_get(
        &self,
        request: Parameters<GetDocumentContentRequest>,
    ) -> McpResult {
        let mut page = document::bridge::get_document_content_bridge(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        let text = std::mem::take(&mut page.text);
        Ok(CallToolResult::success(vec![
            ContentBlock::json(page)?,
            ContentBlock::text(text),
        ]))
    }

    #[tool(
        description = "Get the comments on a Backlog document, including replies. Requires document_id (32-digit hex string). Each comment has its text in 'plain' and ProseMirror JSON (as a string) in 'content'."
    )]
    async fn document_comment_list_get(
        &self,
        request: Parameters<GetDocumentCommentsRequest>,
    ) -> McpResult {
        let comments = document::bridge::get_document_comments_bridge(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;

        Ok(CallToolResult::success(vec![ContentBlock::json(comments)?]))
    }

    #[tool(
        description = "Download a document attachment. Requires project_id_or_key and attachment_id. Optional format parameter: 'image', 'text', or 'raw' (auto-detected if not specified). Returns file content in the appropriate format."
    )]
    async fn document_attachment_download(
        &self,
        request: Parameters<DownloadDocumentAttachmentRequest>,
    ) -> McpResult {
        let explicit_format = request
            .0
            .format
            .as_deref()
            .map(str::parse::<FileFormat>)
            .transpose()?;

        let file = document::bridge::download_document_attachment_bridge(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;

        let response_data = SerializableFile::new(file, explicit_format)?;
        Ok(CallToolResult::success(vec![response_data.try_into()?]))
    }

    #[tool(
        description = "Get the document tree structure for a specified project. Requires project_id_or_key parameter. Returns hierarchical document organization."
    )]
    async fn document_tree_get(&self, request: Parameters<GetDocumentTreeRequest>) -> McpResult {
        let document_tree = document::bridge::get_document_tree_tool(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            document_tree.active_tree,
        )?]))
    }

    #[tool(
        description = "Get a list of versions (milestones) for a specified project. Requires project_id_or_key parameter. Returns milestone names, dates, and descriptions."
    )]
    async fn issue_milestone_list_get(
        &self,
        request: Parameters<GetVersionMilestoneListRequest>,
    ) -> McpResult {
        let milestones = issue::bridge::get_version_milestone_list(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            milestones,
        )?]))
    }

    #[tool(
        description = "Get a list of issues for a specified milestone name within a project. Requires project_id_or_key and milestone_name parameters."
    )]
    async fn issue_list_by_milestone_get(
        &self,
        request: Parameters<GetIssuesByMilestoneNameRequest>,
    ) -> McpResult {
        let issues = issue::bridge::get_issues_by_milestone_name(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        let issue_responses: Vec<IssueResponse> =
            issues.into_iter().map(IssueResponse::from).collect();
        Ok(CallToolResult::success(vec![ContentBlock::json(
            issue_responses,
        )?]))
    }

    #[cfg(feature = "issue_writable")]
    #[tool(
        description = "Update a Backlog issue. Requires issue_id_or_key. Optional: summary, description, status_id, assignee_id, priority_id, due_date, custom fields, etc."
    )]
    async fn issue_update(&self, request: Parameters<UpdateIssueRequest>) -> McpResult {
        let updated_issue =
            issue::bridge::update_issue_impl(self.client.clone(), request.0, &self.access_control)
                .await?;
        let issue_response = IssueResponse::from(updated_issue);
        Ok(CallToolResult::success(vec![ContentBlock::json(
            issue_response,
        )?]))
    }

    #[cfg(feature = "issue_writable")]
    #[tool(
        description = "Add a comment to a Backlog issue. Requires issue_id_or_key and content. Optional: notified_user_ids array for mentioning users."
    )]
    async fn issue_comment_add(&self, request: Parameters<AddCommentRequest>) -> McpResult {
        let comment =
            issue::bridge::add_comment_impl(self.client.clone(), request.0, &self.access_control)
                .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(comment)?]))
    }

    #[cfg(feature = "issue_writable")]
    #[tool(
        description = "Update an existing comment on a Backlog issue. Requires issue_id_or_key, comment_id, and content parameters."
    )]
    async fn issue_comment_update(&self, request: Parameters<UpdateCommentRequest>) -> McpResult {
        let comment = issue::bridge::update_comment_impl(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(comment)?]))
    }

    #[cfg(feature = "issue_writable")]
    #[tool(
        description = "Create a new issue in a Backlog project. Requires project_id, issue_type_id, and summary. Optional: description, assignee_id, priority_id, due_date, custom fields, etc."
    )]
    async fn issue_add(&self, request: Parameters<AddIssueRequest>) -> McpResult {
        let issue =
            issue::bridge::add_issue_impl(self.client.clone(), request.0, &self.access_control)
                .await?;
        let issue_response = IssueResponse::from(issue);
        Ok(CallToolResult::success(vec![ContentBlock::json(
            issue_response,
        )?]))
    }

    #[tool(
        name = "issue_comment_list_get",
        description = "Get comments for a specific issue. Requires issue_id_or_key. Optional: min_id, max_id, count (1-100, default 20), order ('asc' or 'desc', default 'desc')."
    )]
    async fn issue_comment_list_get(
        &self,
        request: Parameters<GetIssueCommentsRequest>,
    ) -> McpResult {
        let comments = issue::bridge::get_issue_comments_impl(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(comments)?]))
    }

    #[tool(
        name = "issue_attachment_list_get",
        description = "Get a list of attachments for a specified issue. Requires issue_id_or_key parameter. Returns attachment metadata including file names, sizes, and IDs."
    )]
    async fn issue_attachment_list_get(
        &self,
        request: Parameters<GetAttachmentListRequest>,
    ) -> McpResult {
        let attachments = issue::bridge::get_attachment_list_impl(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            attachments,
        )?]))
    }

    #[tool(
        name = "issue_shared_file_list_get",
        description = "Get a list of shared files linked to a specified issue. Requires issue_id_or_key parameter. Returns linked shared file information."
    )]
    async fn issue_shared_file_list_get(
        &self,
        request: Parameters<GetIssueSharedFilesRequest>,
    ) -> McpResult {
        let shared_files = issue::bridge::get_issue_shared_files_impl(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            shared_files,
        )?]))
    }

    #[tool(
        name = "issue_related_issue_list_get",
        description = "Get related issues of a specified issue. Requires issue_id_or_key parameter. Returns visible related issues and omittedCount, the number of related issues hidden by project access control."
    )]
    async fn issue_related_issue_list_get(
        &self,
        request: Parameters<GetRelatedIssuesRequest>,
    ) -> McpResult {
        let response = issue::bridge::get_related_issues_impl(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(response)?]))
    }

    #[cfg(feature = "issue_writable")]
    #[tool(
        name = "issue_related_issue_add",
        description = "Add a related issue to a Backlog issue. Requires issue_id_or_key and target_issue_id_or_key. Up to 50 related issues per issue; adding an existing relation returns the current issue without error."
    )]
    async fn issue_related_issue_add(
        &self,
        request: Parameters<AddRelatedIssueRequest>,
    ) -> McpResult {
        let related = issue::bridge::add_related_issue_impl(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            RelatedIssueResponse::from(related),
        )?]))
    }

    #[cfg(feature = "issue_writable")]
    #[tool(
        name = "issue_related_issue_remove",
        description = "Remove a related issue from a Backlog issue. Requires issue_id_or_key and related_issue_id_or_key. Fails if the relation does not exist."
    )]
    async fn issue_related_issue_remove(
        &self,
        request: Parameters<RemoveRelatedIssueRequest>,
    ) -> McpResult {
        let related = issue::bridge::remove_related_issue_impl(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            RelatedIssueResponse::from(related),
        )?]))
    }

    #[tool(
        description = "Get a list of users in the space. No required parameters. Returns user information including ID, name, email, and role."
    )]
    async fn user_list_get(&self, request: Parameters<GetUserListRequest>) -> McpResult {
        let users = user::bridge::get_user_list_bridge(self.client.clone(), request.0).await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(users)?]))
    }

    #[tool(
        description = "Download an issue attachment. Requires issue_id_or_key and attachment_id. Optional format: 'image', 'text', or 'raw' (auto-detected if not specified)."
    )]
    async fn issue_attachment_download(
        &self,
        request: Parameters<DownloadAttachmentRequest>,
    ) -> McpResult {
        let explicit_format = request
            .0
            .format
            .as_deref()
            .map(str::parse::<FileFormat>)
            .transpose()?;

        let file = issue::bridge::download_issue_attachment_file(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;

        let response_data = SerializableFile::new(file, explicit_format)?;
        Ok(CallToolResult::success(vec![response_data.try_into()?]))
    }

    #[tool(
        description = "Get a list of statuses for a specified project. Requires project_id_or_key. Returns available issue statuses with IDs and names."
    )]
    async fn project_status_list_get(
        &self,
        request: Parameters<GetProjectStatusListRequest>,
    ) -> McpResult {
        let statuses = project::bridge::get_project_status_list_tool(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(statuses)?]))
    }

    #[tool(
        description = "Get a list of issue types for a specified project. Requires project_id_or_key. Returns issue types (e.g., Task, Bug, Feature) with IDs."
    )]
    async fn project_issue_type_list_get(
        &self,
        request: Parameters<GetProjectIssueTypesRequest>,
    ) -> McpResult {
        let issue_types = project::bridge::get_project_issue_types_tool(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            issue_types,
        )?]))
    }

    #[tool(
        description = "Get a list of priorities available in Backlog. No required parameters. Returns priority levels (High, Normal, Low) with IDs."
    )]
    async fn issue_priority_list_get(
        &self,
        request: Parameters<GetPrioritiesRequest>,
    ) -> McpResult {
        let priorities =
            project::bridge::get_priorities_tool(self.client.clone(), request.0).await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            priorities,
        )?]))
    }

    #[tool(
        description = "Get a list of custom fields for a specified project. Requires project_id_or_key. Returns field definitions with types, IDs, and example values for AI usage."
    )]
    async fn project_custom_field_list_get(
        &self,
        request: Parameters<GetCustomFieldListRequest>,
    ) -> McpResult {
        let custom_fields = project::bridge::get_custom_field_list_tool(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            custom_fields,
        )?]))
    }

    #[tool(
        description = "Get a list of shared files in a project directory. Requires project_id_or_key and path. Optional: order, offset, count. Returns file/folder information."
    )]
    async fn file_shared_list_get(
        &self,
        request: Parameters<GetSharedFilesListRequest>,
    ) -> McpResult {
        let files = file::bridge::get_shared_files_list_tool(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(files)?]))
    }

    #[tool(
        description = "Download a shared file from a project. Requires project_id_or_key and shared_file_id. Optional format: 'image', 'text', or 'raw' (auto-detected if not specified)."
    )]
    async fn file_shared_download(
        &self,
        request: Parameters<DownloadSharedFileRequest>,
    ) -> McpResult {
        let explicit_format = request
            .0
            .format
            .as_deref()
            .map(str::parse::<FileFormat>)
            .transpose()?;

        let file = file::bridge::download_shared_file_bridge(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;

        let response_data = SerializableFile::new(file, explicit_format)?;
        Ok(CallToolResult::success(vec![response_data.try_into()?]))
    }

    #[tool(
        description = "Get a list of attachments for a specific pull request. Requires project_id_or_key, repository_id_or_name, and number (PR number)."
    )]
    async fn git_pr_attachment_list_get(
        &self,
        request: Parameters<GetPullRequestAttachmentListRequest>,
    ) -> McpResult {
        let attachments = git::bridge::get_pull_request_attachment_list_tool(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            attachments,
        )?]))
    }

    #[tool(
        description = "Download a pull request attachment. Requires project_id_or_key, repository_id_or_name, number (PR number), and attachment_id. Optional format: 'image', 'text', or 'raw'."
    )]
    async fn git_pr_attachment_download(
        &self,
        request: Parameters<DownloadPullRequestAttachmentRequest>,
    ) -> McpResult {
        let explicit_format = request
            .0
            .format
            .as_deref()
            .map(str::parse::<FileFormat>)
            .transpose()?;

        let file = git::bridge::download_pr_attachment_bridge(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;

        let response_data = SerializableFile::new(file, explicit_format)?;
        Ok(CallToolResult::success(vec![response_data.try_into()?]))
    }

    #[tool(
        description = "Get a list of comments for a specific pull request. Requires project_id_or_key, repository_id_or_name, and number (PR number). Optional: min_id, max_id, count, order."
    )]
    async fn git_pr_comment_list_get(
        &self,
        request: Parameters<GetPullRequestCommentListRequest>,
    ) -> McpResult {
        let comments = git::bridge::get_pull_request_comment_list_tool(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(comments)?]))
    }

    #[tool(
        description = "Get detailed information about a specific wiki page. Requires wiki_id parameter. Returns page content, attachments, and metadata."
    )]
    async fn wiki_details_get(&self, request: Parameters<GetWikiDetailRequest>) -> McpResult {
        let client = self.client.lock().await;
        let detail =
            wiki::bridge::get_wiki_detail(&client, request.0, &self.access_control).await?;

        Ok(CallToolResult::success(vec![ContentBlock::json(detail)?]))
    }

    #[tool(
        description = "Get a list of wiki pages. Optional: project_id_or_key (filter by project), keyword (search term). Returns wiki page summaries."
    )]
    async fn wiki_list_get(&self, request: Parameters<GetWikiListRequest>) -> McpResult {
        let client = self.client.lock().await;
        let wikis = wiki::bridge::get_wiki_list(&client, request.0, &self.access_control).await?;

        Ok(CallToolResult::success(vec![ContentBlock::json(wikis)?]))
    }

    #[tool(
        description = "Get a list of attachments for a specified wiki page. Requires wiki_id parameter. Returns attachment metadata."
    )]
    async fn wiki_attachment_list_get(
        &self,
        request: Parameters<GetWikiAttachmentListRequest>,
    ) -> McpResult {
        let client = self.client.lock().await;
        let attachments =
            wiki::bridge::get_wiki_attachment_list(&client, request.0, &self.access_control)
                .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            attachments,
        )?]))
    }

    #[tool(
        description = "Download an attachment from a wiki page. Requires wiki_id and attachment_id. Optional format: 'image', 'text', or 'raw' (auto-detected if not specified)."
    )]
    async fn wiki_attachment_download(
        &self,
        request: Parameters<DownloadWikiAttachmentRequest>,
    ) -> McpResult {
        let client = self.client.lock().await;
        let explicit_format = request
            .0
            .format
            .as_deref()
            .map(str::parse::<FileFormat>)
            .transpose()?;

        let file = wiki::bridge::download_wiki_attachment(&client, request.0, &self.access_control)
            .await?;

        let response_data = SerializableFile::new(file, explicit_format)?;
        Ok(CallToolResult::success(vec![response_data.try_into()?]))
    }

    #[cfg(feature = "wiki_writable")]
    #[tool(
        description = "Update a wiki page. Requires wiki_id. Optional: name (page title), content (markdown), mail_notify (boolean for notifications)."
    )]
    async fn wiki_update(&self, request: Parameters<UpdateWikiRequest>) -> McpResult {
        let client = self.client.lock().await;
        let wiki_detail =
            wiki::bridge::update_wiki(&client, request.0, &self.access_control).await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            wiki_detail,
        )?]))
    }

    #[cfg(feature = "git_writable")]
    #[tool(
        description = "Add a comment to a pull request. Requires project_id_or_key, repository_id_or_name, number (PR number), and content. Optional: notified_user_ids array."
    )]
    async fn git_pr_comment_add(
        &self,
        request: Parameters<AddPullRequestCommentRequest>,
    ) -> McpResult {
        let comment = git::bridge::add_pull_request_comment_bridge(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(comment)?]))
    }
}

// Gate the entire router: rmcp's tool_router macro collects methods before their cfg attributes.
#[cfg(feature = "document_writable")]
#[tool_router(router = document_writable_tool_router)]
impl Server {
    #[tool(
        description = "Add tags to a document. Requires document_id and a nonempty tag_names array of nonblank names. Returns the API's tag array. Project access is checked before modifying the document."
    )]
    async fn document_tag_add(&self, request: Parameters<DocumentTagsRequest>) -> McpResult {
        let tags = document::bridge::add_document_tag_bridge(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(tags)?]))
    }

    #[tool(
        description = "Remove named tags from a document. Requires document_id and a nonempty tag_names array of nonblank names. Returns {success: true} after the API's 204 response. Project access is checked before modifying the document."
    )]
    async fn document_tag_remove(&self, request: Parameters<DocumentTagsRequest>) -> McpResult {
        document::bridge::remove_document_tag_bridge(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            serde_json::json!({"success": true}),
        )?]))
    }

    #[tool(
        description = "Add a new document to a Backlog project. Requires project_id (numeric). Optional: title, content (markdown), emoji, parent_id (for hierarchy), add_last (placement order)."
    )]
    async fn document_add(&self, request: Parameters<AddDocumentRequest>) -> McpResult {
        let document = document::bridge::add_document_bridge(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(document)?]))
    }

    #[tool(
        description = "Delete a document from Backlog. Requires document_id (32-digit hex string). Returns the deleted document information."
    )]
    async fn document_delete(&self, request: Parameters<DeleteDocumentRequest>) -> McpResult {
        let deleted_document = document::bridge::delete_document_bridge(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(
            deleted_document,
        )?]))
    }

    #[cfg(feature = "document_writable")]
    #[tool(
        description = "Update a document's title and/or emoji. Requires document_id (32-digit hex string) and at least one of title or emoji. Omit a field to keep it; pass an empty string (not null) to clear it. The body is not changed; use document_content_update for that."
    )]
    async fn document_update(&self, request: Parameters<UpdateDocumentRequest>) -> McpResult {
        let document = document::bridge::update_document_bridge(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(document)?]))
    }

    #[tool(
        description = "Replace a document's whole body with Markdown. Requires document_id (32-digit hex string) and content (the full new body). For partial changes to a long document use document_content_edit instead. Response: {document_id, updated, code}; code \"NO_CHANGE\" means the body was identical and nothing was written. HTTP 409 (DOCUMENT_CHANGED) means the document changed concurrently: re-read and retry. Needs the space feature use-document-content-update-api; otherwise HTTP 404."
    )]
    async fn document_content_update(
        &self,
        request: Parameters<UpdateDocumentContentRequest>,
    ) -> McpResult {
        let updated = document::bridge::update_document_content_bridge(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(updated)?]))
    }

    #[tool(
        description = "Edit a document's Markdown body by exact string replacement without sending the whole document. The server reads the current body, replaces old_string with new_string, and writes the full body back. old_string must occur exactly once (set replace_all to replace every occurrence); on 0 or several matches nothing is written and the error says how many matched. Copy old_string verbatim from document_content_get output, without the line-number prefix. Response: {document_id, updated, code, replacements}; replacements counts occurrences replaced locally. Backlog re-serializes Markdown into a canonical form, so the stored text can differ slightly from new_string, and code \"NO_CHANGE\" means the result was identical to the current content and nothing was written. There is no version check: a change made elsewhere between the read and the write can be overwritten, and HTTP 409 (DOCUMENT_CHANGED) is a server-side conflict check after which you can simply call again. For an empty body or a full rewrite use document_content_update. Needs the space feature use-document-content-update-api; otherwise HTTP 404."
    )]
    async fn document_content_edit(
        &self,
        request: Parameters<EditDocumentContentRequest>,
    ) -> McpResult {
        let edited = document::bridge::edit_document_content_bridge(
            self.client.clone(),
            request.0,
            &self.access_control,
        )
        .await?;
        Ok(CallToolResult::success(vec![ContentBlock::json(edited)?]))
    }
}

#[tool_handler(router = self.tool_router)]
impl rmcp::ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        let instructions = "Backlog MCP Server\n\n\
This server provides tools to interact with Backlog, a project management service.
"
        .to_string();
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions(instructions)
    }
}
