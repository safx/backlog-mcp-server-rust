use crate::models::{Attachment, CustomField, ExternalFileLink, SharedFile};
use backlog_core::{
    IssueKey, Star, User,
    identifier::{IssueId, ProjectId},
};
use backlog_domain_models::{Category, IssueType, Milestone, Priority, Resolution, Status};
use serde::{Deserialize, Serialize};

/// An issue returned by Backlog, including its history metadata and linked resources.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    /// Numeric ID used across the space.
    pub id: IssueId,
    /// Project that owns this issue.
    pub project_id: ProjectId,
    /// Human-readable issue key, such as `BLG-42`.
    pub issue_key: IssueKey,
    /// Numeric portion of the issue key within its project.
    pub key_id: u32,
    /// Project-specific type assigned to the issue.
    pub issue_type: Box<IssueType>,
    /// Title shown in issue lists.
    pub summary: String,
    /// Issue body in the project’s text formatting syntax.
    pub description: String,
    /// Resolution selected when closing the issue, if any.
    pub resolution: Option<Box<Resolution>>,
    /// Assigned priority, if provided.
    pub priority: Option<Box<Priority>>,
    /// Current workflow status.
    pub status: Box<Status>,
    /// Member responsible for the issue, if assigned.
    pub assignee: Option<Box<User>>,
    /// Categories assigned to this issue.
    pub category: Vec<Category>,
    /// Versions affected by the issue.
    pub versions: Vec<Milestone>,
    /// Milestones targeted by the issue.
    pub milestone: Vec<Milestone>,
    /// Scheduled start date in the original API format.
    pub start_date: Option<String>,
    /// Due date in the original API format.
    pub due_date: Option<String>,
    /// Estimated effort in hours.
    pub estimated_hours: Option<f64>,
    /// Recorded effort in hours.
    pub actual_hours: Option<f64>,
    /// Numeric ID of the parent issue, if present.
    pub parent_issue_id: Option<i32>,
    /// Member who opened the issue.
    pub created_user: Box<User>,
    /// Creation timestamp in the original API format.
    pub created: String,
    /// Member responsible for the last update, if provided.
    pub updated_user: Option<Box<User>>,
    /// Last modification timestamp in the original API format.
    pub updated: String,
    /// Raw custom field values, including fields without a value.
    #[serde(default)]
    pub custom_fields: Vec<CustomField>,
    /// Files attached directly to the issue.
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    /// Project files linked to the issue.
    #[serde(default)]
    pub shared_files: Vec<SharedFile>,
    /// Links to files in external services.
    #[serde(default)]
    pub external_file_links: Vec<ExternalFileLink>,
    /// Stars awarded to the issue.
    #[serde(default)]
    pub stars: Vec<Star>,
}
