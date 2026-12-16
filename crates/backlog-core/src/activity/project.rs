//! Project and issue summaries embedded in activity payloads.

use crate::identifier::{IssueId, ProjectId};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Project details available in an activity feed.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityProject {
    /// ID of the project in which the activity occurred.
    pub id: ProjectId,
    /// Project prefix used in issue keys.
    pub project_key: String,
    /// Project display name.
    pub name: String,
    /// Whether the project is archived, if supplied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
}

/// Issue details available in an activity feed.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityIssue {
    /// Space-wide issue ID.
    pub id: IssueId,
    /// Project-local number, supplied as `key_id` in activity content or `keyId` in summaries.
    #[serde(alias = "key_id")]
    pub key_id: i64,
    /// Issue title at the time of the activity.
    pub summary: String,
    /// Issue description, if supplied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

pub(super) fn resource_id(value: &Value) -> Option<u32> {
    u32::try_from(value.get("id")?.as_u64()?).ok()
}

impl ActivityProject {
    /// Reads a partial project, returning `None` if its ID is missing or outside the `u32` range.
    ///
    /// Missing or non-string keys and names become empty strings.
    #[must_use]
    pub fn from_json_value(value: &Value) -> Option<Self> {
        Some(Self {
            id: ProjectId::new(resource_id(value)?),
            project_key: value
                .get("projectKey")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            name: value
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            archived: value.get("archived").and_then(Value::as_bool),
        })
    }
}

impl ActivityIssue {
    /// Reads a partial issue, returning `None` if its ID is missing or outside the `u32` range.
    ///
    /// Missing or invalid issue numbers default to zero and missing summaries to an empty string.
    #[must_use]
    pub fn from_json_value(value: &Value) -> Option<Self> {
        Some(Self {
            id: IssueId::new(resource_id(value)?),
            key_id: value
                .get("keyId")
                .or_else(|| value.get("key_id"))
                .and_then(Value::as_i64)
                .unwrap_or_default(),
            summary: value
                .get("summary")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            description: value
                .get("description")
                .and_then(Value::as_str)
                .map(str::to_owned),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identifier::Identifier;

    #[test]
    fn test_activity_project_creation() {
        let project = ActivityProject {
            id: ProjectId::new(1),
            project_key: "TEST".to_string(),
            name: "Test Project".to_string(),
            archived: Some(false),
        };

        assert_eq!(project.id.value(), 1);
        assert_eq!(project.project_key, "TEST");
        assert_eq!(project.name, "Test Project");
        assert_eq!(project.archived, Some(false));
    }

    #[test]
    fn test_activity_issue_creation() {
        let issue = ActivityIssue {
            id: IssueId::new(100),
            key_id: 1,
            summary: "Test Issue".to_string(),
            description: Some("Test description".to_string()),
        };

        assert_eq!(issue.id.value(), 100);
        assert_eq!(issue.key_id, 1);
        assert_eq!(issue.summary, "Test Issue");
        assert_eq!(issue.description, Some("Test description".to_string()));
    }

    #[test]
    fn test_activity_project_serialization() {
        let project = ActivityProject {
            id: ProjectId::new(2),
            project_key: "PROJ".to_string(),
            name: "Project Name".to_string(),
            archived: None,
        };

        let json = serde_json::to_string(&project).unwrap();
        assert!(json.contains("\"id\":2"));
        assert!(json.contains("\"projectKey\":\"PROJ\""));
        assert!(json.contains("\"name\":\"Project Name\""));
        assert!(!json.contains("\"archived\"")); // Should be omitted when None
    }

    #[test]
    fn test_activity_project_from_json_value() {
        let json = serde_json::json!({
            "id": 3,
            "projectKey": "JSON",
            "name": "JSON Project",
            "archived": true
        });

        let project = ActivityProject::from_json_value(&json).unwrap();
        assert_eq!(project.id.value(), 3);
        assert_eq!(project.project_key, "JSON");
        assert_eq!(project.name, "JSON Project");
        assert_eq!(project.archived, Some(true));
    }

    #[test]
    fn test_activity_issue_from_json_value() {
        let json = serde_json::json!({
            "id": 200,
            "keyId": 5,
            "summary": "JSON Issue",
            "description": "Description from JSON"
        });

        let issue = ActivityIssue::from_json_value(&json).unwrap();
        assert_eq!(issue.id.value(), 200);
        assert_eq!(issue.key_id, 5);
        assert_eq!(issue.summary, "JSON Issue");
        assert_eq!(issue.description, Some("Description from JSON".to_string()));
    }
}
