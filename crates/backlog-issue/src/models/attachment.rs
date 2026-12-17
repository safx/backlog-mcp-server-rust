use backlog_core::{User, identifier::AttachmentId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[cfg(feature = "schemars")]
use schemars::JsonSchema;

/// A file uploaded to an issue.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    /// ID used to download or delete this attachment.
    pub id: AttachmentId,
    /// Original file name.
    pub name: String,
    /// File size in bytes.
    pub size: u64,
    /// Member who uploaded the file.
    pub created_user: User,
    /// Time the upload was recorded.
    pub created: DateTime<Utc>,
}
