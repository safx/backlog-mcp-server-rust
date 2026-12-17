use super::issue_form::IssueForm;
use crate::models::{CustomFieldInput, Issue};
use backlog_api_core::{Error as ApiError, HttpMethod, IntoRequest};
use backlog_core::ApiDate;
use backlog_core::identifier::{
    AttachmentId, CategoryId, CustomFieldId, IssueId, IssueTypeId, MilestoneId, PriorityId,
    ProjectId, UserId,
};
use chrono::{DateTime, Utc};
use derive_builder::Builder;
use serde::Serialize;
use std::collections::HashMap;

/// Response type for adding a new issue
pub type AddIssueResponse = Issue;

/// Fields for creating an issue with optional custom field values.
#[derive(Debug, Clone, PartialEq, Builder)]
#[builder(derive(Debug), build_fn(error = "ApiError"))]
pub struct AddIssueParams {
    /// Project where the issue will be created.
    #[builder(setter(into))]
    pub project_id: ProjectId,
    /// Title displayed in issue lists.
    #[builder(setter(into))]
    pub summary: String,
    /// Parent issue to associate with this issue.
    #[builder(default, setter(into, strip_option))]
    pub parent_issue_id: Option<IssueId>,
    /// Body in the project’s text formatting syntax.
    #[builder(default, setter(into, strip_option))]
    pub description: Option<String>,
    /// Scheduled start, sent as a UTC calendar date.
    #[builder(default, setter(into, strip_option))]
    pub start_date: Option<DateTime<Utc>>,
    /// Deadline, sent as a UTC calendar date.
    #[builder(default, setter(into, strip_option))]
    pub due_date: Option<DateTime<Utc>>,
    /// Estimated effort in hours.
    #[builder(default, setter(into, strip_option))]
    pub estimated_hours: Option<f32>,
    /// Recorded effort in hours.
    #[builder(default, setter(into, strip_option))]
    pub actual_hours: Option<f32>,
    /// Issue type defined by the project.
    #[builder(setter(into))]
    pub issue_type_id: IssueTypeId,
    /// Categories to assign to the issue.
    #[builder(default, setter(into, strip_option))]
    pub category_id: Option<Vec<CategoryId>>,
    /// Versions affected by the issue.
    #[builder(default, setter(into, strip_option))]
    pub version_id: Option<Vec<MilestoneId>>,
    /// Milestones targeted by the issue.
    #[builder(default, setter(into, strip_option))]
    pub milestone_id: Option<Vec<MilestoneId>>,
    /// Priority to assign.
    #[builder(setter(into))]
    pub priority_id: PriorityId,
    /// Member to assign the issue to.
    #[builder(default, setter(into, strip_option))]
    pub assignee_id: Option<UserId>,
    /// Members to notify when this issue is created.
    #[builder(default, setter(into, strip_option))]
    pub notify_user_id: Option<Vec<UserId>>,
    /// Uploaded attachments to associate with the issue.
    #[builder(default, setter(into, strip_option))]
    pub attachment_id: Option<Vec<AttachmentId>>,
    /// Values keyed by the project’s custom field IDs.
    #[builder(default, setter(custom))]
    pub custom_fields: Option<HashMap<CustomFieldId, CustomFieldInput>>,
}

impl AddIssueParamsBuilder {
    /// Replaces all custom fields previously set on this builder.
    pub fn custom_fields(
        &mut self,
        custom_fields: HashMap<CustomFieldId, CustomFieldInput>,
    ) -> &mut Self {
        self.custom_fields = Some(Some(custom_fields));
        self
    }

    /// Sets one custom field, replacing any previous value for the same ID.
    pub fn custom_field(&mut self, field_id: CustomFieldId, value: CustomFieldInput) -> &mut Self {
        self.custom_fields
            .get_or_insert_default()
            .get_or_insert_default()
            .insert(field_id, value);
        self
    }
}

impl AddIssueParams {
    /// Starts building the request parameters.
    #[must_use]
    pub fn builder() -> AddIssueParamsBuilder {
        AddIssueParamsBuilder::default()
    }

    /// Returns the complete request body as ordered, unescaped form pairs.
    ///
    /// Custom fields follow standard fields in ascending field ID order.
    /// Multiple selections repeat the same key in selection order.
    #[must_use]
    pub fn to_form(&self) -> Vec<(String, String)> {
        let mut form = IssueForm::default();
        form.field("projectId", self.project_id);
        form.field("summary", &self.summary);
        form.optional("parentIssueId", self.parent_issue_id);
        form.optional("description", self.description.as_deref());
        form.optional("startDate", self.start_date.map(ApiDate::from));
        form.optional("dueDate", self.due_date.map(ApiDate::from));
        form.optional("estimatedHours", self.estimated_hours);
        form.optional("actualHours", self.actual_hours);
        form.field("issueTypeId", self.issue_type_id);
        form.array("categoryId[]", self.category_id.as_deref());
        form.array("versionId[]", self.version_id.as_deref());
        form.array("milestoneId[]", self.milestone_id.as_deref());
        form.field("priorityId", self.priority_id);
        form.optional("assigneeId", self.assignee_id);
        form.array("notifiedUserId[]", self.notify_user_id.as_deref());
        form.array("attachmentId[]", self.attachment_id.as_deref());
        form.finish(self.custom_fields.as_ref())
    }
}

impl From<&AddIssueParams> for Vec<(String, String)> {
    fn from(params: &AddIssueParams) -> Self {
        params.to_form()
    }
}

impl IntoRequest for AddIssueParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        "/api/v2/issues".to_string()
    }

    fn to_form(&self) -> impl Serialize {
        AddIssueParams::to_form(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use backlog_core::identifier::CustomFieldItemId;
    use chrono::{NaiveDate, TimeZone};

    #[test]
    fn test_notify_user_id_form_key() {
        let params = AddIssueParamsBuilder::default()
            .project_id(ProjectId::new(1))
            .summary("Test Issue".to_string())
            .issue_type_id(IssueTypeId::new(1))
            .priority_id(PriorityId::new(1))
            .notify_user_id(vec![backlog_core::identifier::UserId::new(456)])
            .build()
            .unwrap();

        let form_params: Vec<(String, String)> = (&params).into();

        assert!(
            form_params
                .iter()
                .any(|(key, value)| key == "notifiedUserId[]" && value == "456")
        );
        assert!(!form_params.iter().any(|(key, _)| key == "notifyUserId[]"));
    }

    #[test]
    fn test_datetime_formatting_with_macros() {
        let params = AddIssueParamsBuilder::default()
            .project_id(ProjectId::new(1))
            .summary("Test Issue".to_string())
            .issue_type_id(IssueTypeId::new(1))
            .priority_id(PriorityId::new(1))
            .start_date(
                chrono::Utc
                    .with_ymd_and_hms(2024, 6, 24, 12, 30, 45)
                    .unwrap(),
            )
            .due_date(
                chrono::Utc
                    .with_ymd_and_hms(2024, 12, 31, 23, 59, 59)
                    .unwrap(),
            )
            .build()
            .unwrap();

        let form_params: Vec<(String, String)> = (&params).into();

        // Check that dates are properly formatted
        let start_date_param = form_params.iter().find(|(key, _)| key == "startDate");
        assert_eq!(
            start_date_param.map(|(_, value)| value.as_str()),
            Some("2024-06-24")
        );

        let due_date_param = form_params.iter().find(|(key, _)| key == "dueDate");
        assert_eq!(
            due_date_param.map(|(_, value)| value.as_str()),
            Some("2024-12-31")
        );
    }

    #[test]
    fn test_custom_fields_text() {
        let mut builder = AddIssueParamsBuilder::default();
        builder
            .project_id(ProjectId::new(1))
            .summary("Test Issue".to_string())
            .issue_type_id(IssueTypeId::new(1))
            .priority_id(PriorityId::new(1))
            .custom_field(
                CustomFieldId::new(10),
                CustomFieldInput::Text("Sample text".to_string()),
            );

        let params = builder.build().unwrap();
        let form_params = params.to_form();

        let custom_field = form_params.iter().find(|(key, _)| key == "customField_10");
        assert_eq!(
            custom_field.map(|(_, value)| value.as_str()),
            Some("Sample text")
        );
    }

    #[test]
    fn test_custom_fields_date() {
        let mut builder = AddIssueParamsBuilder::default();
        builder
            .project_id(ProjectId::new(1))
            .summary("Test Issue".to_string())
            .issue_type_id(IssueTypeId::new(1))
            .priority_id(PriorityId::new(1))
            .custom_field(
                CustomFieldId::new(20),
                CustomFieldInput::Date(NaiveDate::from_ymd_opt(2024, 6, 24).unwrap()),
            );

        let params = builder.build().unwrap();
        let form_params = params.to_form();

        let custom_field = form_params.iter().find(|(key, _)| key == "customField_20");
        assert_eq!(
            custom_field.map(|(_, value)| value.as_str()),
            Some("2024-06-24")
        );
    }

    #[test]
    fn test_custom_fields_single_list_with_other() {
        let mut builder = AddIssueParamsBuilder::default();
        builder
            .project_id(ProjectId::new(1))
            .summary("Test Issue".to_string())
            .issue_type_id(IssueTypeId::new(1))
            .priority_id(PriorityId::new(1))
            .custom_field(
                CustomFieldId::new(30),
                CustomFieldInput::SingleList {
                    id: CustomFieldItemId::new(123),
                    other_value: Some("Other description".to_string()),
                },
            );

        let params = builder.build().unwrap();
        let form_params = params.to_form();

        let custom_field = form_params.iter().find(|(key, _)| key == "customField_30");
        assert_eq!(custom_field.map(|(_, value)| value.as_str()), Some("123"));

        let other_value = form_params
            .iter()
            .find(|(key, _)| key == "customField_30_otherValue");
        assert_eq!(
            other_value.map(|(_, value)| value.as_str()),
            Some("Other description")
        );
    }

    #[test]
    fn test_custom_fields_multiple_list() {
        let mut builder = AddIssueParamsBuilder::default();
        builder
            .project_id(ProjectId::new(1))
            .summary("Test Issue".to_string())
            .issue_type_id(IssueTypeId::new(1))
            .priority_id(PriorityId::new(1))
            .custom_field(
                CustomFieldId::new(40),
                CustomFieldInput::MultipleList {
                    ids: vec![
                        CustomFieldItemId::new(100),
                        CustomFieldItemId::new(200),
                        CustomFieldItemId::new(300),
                    ],
                    other_value: None,
                },
            );

        let params = builder.build().unwrap();
        let form_params = params.to_form();

        // Multiple list should create separate parameters for each ID
        let custom_fields: Vec<_> = form_params
            .iter()
            .filter(|(key, _)| key == "customField_40")
            .collect();
        assert_eq!(custom_fields.len(), 3);
        assert!(custom_fields.iter().any(|(_, v)| v == "100"));
        assert!(custom_fields.iter().any(|(_, v)| v == "200"));
        assert!(custom_fields.iter().any(|(_, v)| v == "300"));
    }
}
