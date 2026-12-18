//! [`BacklogApiClient`](client::BacklogApiClient) and the types used by its enabled APIs.

pub mod client;

pub use backlog_api_core::{BacklogApiErrorEntry, Error as ApiError, bytes};
pub use backlog_client::DownloadedFile;
pub use backlog_core::{
    Error as CoreError, IssueIdOrKey, IssueKey, ProjectIdOrKey, RepositoryIdOrName,
    identifier::{
        AttachmentId, DocumentId, ProjectId, PullRequestAttachmentId, PullRequestCommentId,
        PullRequestNumber, StatusId, UserId, WatchingId, WikiId, WikiTagId,
    },
};

#[cfg(any(feature = "project", feature = "team", feature = "star"))]
pub use backlog_domain_models::Star as UserStar;

#[cfg(feature = "document")]
pub use backlog_document::{
    Document, DocumentApi, DocumentComment, DocumentCommentReply, DocumentCount, DocumentDetail,
    DocumentOrder, DocumentSortKey, DocumentTag, DocumentTreeRootNode, DownloadAttachmentParams,
    GetDocumentCommentsParams, GetDocumentCommentsResponse, GetDocumentCountParams,
    GetDocumentCountResponse, GetDocumentParams, GetDocumentTreeParams, GetDocumentTreeResponse,
    ListDocumentsParams, ListDocumentsParamsBuilder, ListDocumentsResponse,
};

#[cfg(all(feature = "document", feature = "document_writable"))]
pub use backlog_document::{
    AddDocumentAttachmentParams, AddDocumentAttachmentResponse, AddDocumentParams,
    AddDocumentResponse, AddDocumentTagParams, AddDocumentTagResponse, DeleteDocumentParams,
    DeleteDocumentResponse, RemoveDocumentTagParams, RemoveDocumentTagResponse,
    UpdateDocumentContentParams, UpdateDocumentContentResponse, UpdateDocumentParams,
    UpdateDocumentResponse,
};

#[cfg(feature = "file")]
pub use backlog_file::{
    FileApi, GetSharedFilesListParams, GetSharedFilesListParamsBuilder, GetSharedFilesListResponse,
    SharedFile, models::FileContent,
};

#[cfg(feature = "issue")]
pub use backlog_issue::{
    self, Attachment, ChangeLogEntry, Comment, CommentOrder, GetCommentListParams,
    GetCommentListParamsBuilder, GetCommentNotificationsParams, GetIssueListParams,
    GetIssueListParamsBuilder, Issue, IssueApi, RelatedIssue, SharedFile as IssueSharedFile,
};

#[cfg(all(feature = "issue", feature = "issue_writable"))]
pub use backlog_issue::{
    AddCommentParams, AddCommentParamsBuilder, LinkSharedFilesToIssueParams,
    LinkSharedFilesToIssueParamsBuilder, UpdateIssueParams, UpdateIssueParamsBuilder,
};

#[cfg(feature = "git")]
pub use backlog_git::{
    ChangeLog, DownloadPullRequestAttachmentParams, DownloadPullRequestAttachmentResponse,
    GetPullRequestAttachmentListParams, GetPullRequestAttachmentListResponse,
    GetPullRequestCommentCountParams, GetPullRequestCommentCountResponse,
    GetPullRequestCommentListParams, GetPullRequestCommentListResponse, GetPullRequestCountParams,
    GetPullRequestCountResponse, GetPullRequestListParams, GetPullRequestListResponse,
    GetPullRequestParams, GetPullRequestResponse, GetRepositoryListParams,
    GetRepositoryListResponse, GetRepositoryParams, GetRepositoryResponse, GitApi, Notification,
    PrCommentOrder, PullRequest, PullRequestAttachment, PullRequestComment,
    PullRequestCommentCount, PullRequestCount, Repository, Star,
};

#[cfg(all(feature = "git", feature = "git_writable"))]
pub use backlog_git::{
    AddPullRequestCommentParams, AddPullRequestCommentResponse, AddPullRequestParams,
    AddPullRequestResponse, DeletePullRequestAttachmentParams, DeletePullRequestAttachmentResponse,
    UpdatePullRequestCommentParams, UpdatePullRequestCommentResponse, UpdatePullRequestParams,
    UpdatePullRequestResponse,
};

#[cfg(feature = "project")]
pub use backlog_project::{self, IssueType, Milestone, Project, ProjectApi, Status};

#[cfg(feature = "space")]
pub use backlog_space::{
    GetSpaceNotificationParams, GetSpaceNotificationResponse, SpaceApi, SpaceNotification,
};

#[cfg(all(feature = "space", feature = "space_writable"))]
pub use backlog_space::{UpdateSpaceNotificationParams, UploadAttachmentParams};

#[cfg(feature = "user")]
pub use backlog_user::{
    GetUserStarCountParams, GetUserStarCountParamsBuilder, GetUserStarCountResponse,
    GetUserStarsParams, GetUserStarsResponse, GetWatchingCountParams, GetWatchingListParams,
    GetWatchingListParamsBuilder, Order as WatchingOrder, StarCount, StarOrder, UserApi,
    WatchingSort,
};

#[cfg(feature = "activity")]
pub use backlog_activity::ActivityApi;
#[cfg(feature = "activity")]
pub use backlog_core::activity::Activity;

#[cfg(feature = "wiki")]
pub use backlog_wiki::{
    DownloadWikiAttachmentParams, GetWikiAttachmentListParams, GetWikiAttachmentListResponse,
    GetWikiCountParams, GetWikiCountResponse, GetWikiDetailParams, GetWikiDetailResponse,
    GetWikiListParams, GetWikiListResponse, GetWikiStarsParams, GetWikiStarsResponse, Wiki,
    WikiApi, WikiAttachment, WikiCount, WikiDetail, WikiTag,
};

#[cfg(all(feature = "wiki", feature = "wiki_writable"))]
pub use backlog_wiki::{UpdateWikiParams, UpdateWikiResponse};

#[cfg(feature = "team")]
pub use backlog_team::{
    TeamApi,
    api::{GetTeamParams, GetTeamResponse, ListTeamsOrder, ListTeamsParams, ListTeamsResponse},
};

#[cfg(feature = "star")]
pub use backlog_star::StarApi;

#[cfg(all(feature = "star", feature = "star_writable"))]
pub use backlog_star::{AddStarParams, DeleteStarParams};

#[cfg(feature = "rate-limit")]
pub use backlog_rate_limit::{GetRateLimitResponse, RateLimitApi, RateLimitInfo};

#[cfg(feature = "watching")]
pub use backlog_watching::{
    GetWatchingCountResponse, GetWatchingListResponse, Watching, WatchingApi, WatchingCount,
    WatchingType,
};

#[cfg(all(feature = "watching", feature = "watching_writable"))]
pub use backlog_watching::{AddWatchingParams, UpdateWatchingParams};

#[cfg(feature = "webhook")]
pub use backlog_webhook::{GetWebhookListParams, GetWebhookListResponse, Webhook, WebhookApi};
