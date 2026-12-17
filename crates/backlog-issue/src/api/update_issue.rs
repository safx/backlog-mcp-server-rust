use super::issue_form::IssueForm;
use crate::models::{CustomFieldInput, Issue};
use backlog_api_core::{Error as ApiError, HttpMethod, IntoRequest};
use backlog_core::{
    ApiDate, IssueIdOrKey,
    identifier::{
        AttachmentId, CategoryId, CustomFieldId, IssueId, IssueTypeId, MilestoneId, PriorityId,
        ResolutionId, UserId,
    },
};
use derive_builder::Builder;
use serde::Serialize;
use std::collections::HashMap;

/// Response type for updating an issue
pub type UpdateIssueResponse = Issue;

/// Changes to an issue. Omitted fields are left unchanged.
#[derive(Debug, Clone, PartialEq, Builder)]
#[builder(derive(Debug), build_fn(error = "ApiError"))]
pub struct UpdateIssueParams {
    /// Issue ID or key used in the request path.
    #[builder(setter(into))]
    pub issue_id_or_key: IssueIdOrKey,
    /// Title displayed in issue lists.
    #[builder(default, setter(into, strip_option))]
    pub summary: Option<String>,
    /// Parent issue to associate with this issue.
    #[builder(default, setter(into, strip_option))]
    pub parent_issue_id: Option<IssueId>,
    /// Body in the project’s text formatting syntax.
    #[builder(default, setter(into, strip_option))]
    pub description: Option<String>,
    /// Scheduled start, sent as a UTC calendar date.
    #[builder(default, setter(into, strip_option))]
    pub start_date: Option<ApiDate>,
    /// Deadline, sent as a UTC calendar date.
    #[builder(default, setter(into, strip_option))]
    pub due_date: Option<ApiDate>,
    /// Estimated effort in hours.
    #[builder(default, setter(into, strip_option))]
    pub estimated_hours: Option<f32>,
    /// Recorded effort in hours.
    #[builder(default, setter(into, strip_option))]
    pub actual_hours: Option<f32>,
    /// Issue type defined by the project.
    #[builder(default, setter(into, strip_option))]
    pub issue_type_id: Option<IssueTypeId>,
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
    #[builder(default, setter(into, strip_option))]
    pub priority_id: Option<PriorityId>,
    /// Member to assign the issue to.
    #[builder(default, setter(into, strip_option))]
    pub assignee_id: Option<UserId>,
    /// Members to notify about the change.
    #[builder(default, setter(into, strip_option))]
    pub notified_user_id: Option<Vec<UserId>>,
    /// Uploaded attachments to associate with the issue.
    #[builder(default, setter(into, strip_option))]
    pub attachment_id: Option<Vec<AttachmentId>>,
    /// New workflow status ID.
    #[builder(default, setter(into, strip_option))]
    pub status_id: Option<String>,
    /// Resolution to apply.
    #[builder(default, setter(into, strip_option))]
    pub resolution_id: Option<ResolutionId>,
    /// Comment to include with the update.
    #[builder(default, setter(into, strip_option))]
    pub comment: Option<String>,
    /// Values keyed by the project’s custom field IDs.
    #[builder(default, setter(custom))]
    pub custom_fields: Option<HashMap<CustomFieldId, CustomFieldInput>>,
}

impl UpdateIssueParamsBuilder {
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

impl UpdateIssueParams {
    /// Starts building the request parameters.
    #[must_use]
    pub fn builder() -> UpdateIssueParamsBuilder {
        UpdateIssueParamsBuilder::default()
    }

    /// Returns the complete request body as ordered, unescaped form pairs.
    ///
    /// Custom fields follow standard fields in ascending field ID order.
    /// Multiple selections repeat the same key in selection order.
    #[must_use]
    pub fn to_form(&self) -> Vec<(String, String)> {
        let mut form = IssueForm::default();
        form.optional("summary", self.summary.as_deref());
        form.optional("parentIssueId", self.parent_issue_id);
        form.optional("description", self.description.as_deref());
        form.optional("startDate", self.start_date);
        form.optional("dueDate", self.due_date);
        form.optional("estimatedHours", self.estimated_hours);
        form.optional("actualHours", self.actual_hours);
        form.optional("issueTypeId", self.issue_type_id);
        form.array("categoryId[]", self.category_id.as_deref());
        form.array("versionId[]", self.version_id.as_deref());
        form.array("milestoneId[]", self.milestone_id.as_deref());
        form.optional("priorityId", self.priority_id);
        form.optional("assigneeId", self.assignee_id);
        form.array("notifiedUserId[]", self.notified_user_id.as_deref());
        form.array("attachmentId[]", self.attachment_id.as_deref());
        form.optional("statusId", self.status_id.as_deref());
        form.optional("resolutionId", self.resolution_id);
        form.optional("comment", self.comment.as_deref());
        form.finish(self.custom_fields.as_ref())
    }
}

impl From<&UpdateIssueParams> for Vec<(String, String)> {
    fn from(params: &UpdateIssueParams) -> Self {
        params.to_form()
    }
}

impl IntoRequest for UpdateIssueParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Patch
    }

    fn path(&self) -> String {
        format!("/api/v2/issues/{}", self.issue_id_or_key)
    }

    fn to_form(&self) -> impl Serialize {
        UpdateIssueParams::to_form(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn test_update_custom_fields_text() {
        let mut builder = UpdateIssueParamsBuilder::default();
        builder.issue_id_or_key(IssueId::new(123)).custom_field(
            CustomFieldId::new(10),
            CustomFieldInput::Text("Updated text".to_string()),
        );

        let params = builder.build().unwrap();
        let form_params = params.to_form();

        let custom_field = form_params.iter().find(|(key, _)| key == "customField_10");
        assert_eq!(
            custom_field.map(|(_, value)| value.as_str()),
            Some("Updated text")
        );
    }

    #[test]
    fn test_update_custom_fields_date() {
        let mut builder = UpdateIssueParamsBuilder::default();
        builder.issue_id_or_key(IssueId::new(123)).custom_field(
            CustomFieldId::new(30),
            CustomFieldInput::Date(NaiveDate::from_ymd_opt(2024, 12, 31).unwrap()),
        );

        let params = builder.build().unwrap();
        let form_params = params.to_form();

        let custom_field = form_params.iter().find(|(key, _)| key == "customField_30");
        assert_eq!(
            custom_field.map(|(_, value)| value.as_str()),
            Some("2024-12-31")
        );
    }
}
