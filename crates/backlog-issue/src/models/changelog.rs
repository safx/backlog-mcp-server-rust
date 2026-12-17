use super::CustomFieldTypeId;
use backlog_core::identifier::{AttachmentId, CustomFieldId};
use serde::{Deserialize, Serialize};

#[cfg(feature = "schemars")]
use schemars::JsonSchema;

/// Represents an entry in the change log associated with a comment.
///
/// This details a specific modification that occurred, such as a change to an issue's
/// status, assignee, or other attributes, recorded as part of a comment.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ChangeLogEntry {
    /// The field that was changed (e.g., "status", "assignee").
    pub field: String,
    /// The new value of the field after the change.
    pub new_value: Option<String>,
    /// The original value of the field before the change.
    pub original_value: Option<String>,
    /// Information about an attachment, if the change log entry relates to one.
    pub attachment_info: Option<AttachmentInfo>,
    /// Information about an attribute, if the change log entry relates to one.
    pub attribute_info: Option<CustomFieldInfo>,
    /// Information about a notification, if the change log entry relates to one.
    pub notification_info: Option<serde_json::Value>,
}

/// File identified by an attachment change.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AttachmentInfo {
    /// ID of the affected attachment.
    pub id: AttachmentId,
    /// File name at the time of the change.
    pub name: String,
}

/// Custom field identified by a change log entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct CustomFieldInfo {
    /// ID of the affected custom field.
    pub id: CustomFieldId,
    /// Type used to interpret the previous and new values.
    pub type_id: CustomFieldTypeId,
}
