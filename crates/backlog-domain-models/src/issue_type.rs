use backlog_core::identifier::{IssueTypeId, ProjectId};
use serde::{Deserialize, Serialize};

#[cfg(feature = "schemars")]
use schemars::JsonSchema;

/// Represents an issue type in Backlog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct IssueType {
    pub id: IssueTypeId,
    pub project_id: ProjectId,
    pub name: String,
    pub color: String,
    pub display_order: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_summary: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_description: Option<String>,
}

crate::color::define_color! {
    /// Represents valid colors for issue types in Backlog.
    /// These are the only colors supported by the Backlog API.
    pub enum IssueTypeColor ("issue type") {
        Red => ("red", "#e30000"),
        DarkRed => ("dark-red", "#990000"),
        Purple => ("purple", "#934981"),
        Violet => ("violet", "#814fbc"),
        Blue => ("blue", "#2779ca"),
        Teal => ("teal", "#007e9a"),
        Green => ("green", "#7ea800"),
        Orange => ("orange", "#ff9200"),
        Pink => ("pink", "#ff3265"),
        Gray => ("gray", "#666665"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_issue_type_deserialize() {
        let json = r##"{"id":1,"projectId":100,"name":"Bug","color":"#e30000","displayOrder":0}"##;
        let issue_type: IssueType =
            serde_json::from_str(json).expect("should deserialize IssueType from JSON");
        assert_eq!(issue_type.name, "Bug");
        assert_eq!(issue_type.color, "#e30000");
    }

    #[test]
    fn test_issue_type_deserialize_with_templates() {
        let json = r##"{"id":2,"projectId":100,"name":"Task","color":"#2779ca","displayOrder":1,"templateSummary":"Summary","templateDescription":"Description"}"##;
        let issue_type: IssueType =
            serde_json::from_str(json).expect("should deserialize IssueType with templates");
        assert_eq!(issue_type.template_summary, Some("Summary".to_string()));
    }
}
