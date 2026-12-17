use crate::models::Issue;
use backlog_api_core::{Error as ApiError, HttpMethod, IntoRequest};
use backlog_api_macros::ToFormParams;
use backlog_core::ApiDate;
use backlog_core::identifier::{
    AttachmentId, CategoryId, IssueId, IssueTypeId, MilestoneId, PriorityId, ProjectId, UserId,
};
use derive_builder::Builder;
use serde::Serialize;

/// Issue created from calendar date parameters.
pub type AddIssueWithApiDateResponse = Issue;

/// Creates an issue using [`ApiDate`] for start and due dates.
#[derive(Debug, Clone, PartialEq, Builder, ToFormParams)]
#[builder(derive(Debug), build_fn(error = "ApiError"))]
pub struct AddIssueWithApiDateParams {
    /// Project where the issue will be created.
    #[builder(setter(into))]
    #[form(name = "projectId")]
    pub project_id: ProjectId,
    /// Title displayed in issue lists.
    #[builder(setter(into))]
    pub summary: String,
    /// Parent issue to associate with this issue.
    #[builder(default, setter(into, strip_option))]
    #[form(name = "parentIssueId")]
    pub parent_issue_id: Option<IssueId>,
    /// Body in the project’s text formatting syntax.
    #[builder(default, setter(into, strip_option))]
    pub description: Option<String>,

    /// Scheduled start, sent as a UTC calendar date.
    #[builder(default, setter(into, strip_option))]
    #[form(name = "startDate")]
    pub start_date: Option<ApiDate>,
    /// Deadline, sent as a UTC calendar date.
    #[builder(default, setter(into, strip_option))]
    #[form(name = "dueDate")]
    pub due_date: Option<ApiDate>,

    /// Estimated effort in hours.
    #[builder(default, setter(into, strip_option))]
    #[form(name = "estimatedHours")]
    pub estimated_hours: Option<f32>,
    /// Recorded effort in hours.
    #[builder(default, setter(into, strip_option))]
    #[form(name = "actualHours")]
    pub actual_hours: Option<f32>,
    /// Issue type defined by the project.
    #[builder(setter(into))]
    #[form(name = "issueTypeId")]
    pub issue_type_id: IssueTypeId,
    /// Categories to assign to the issue.
    #[builder(default, setter(into, strip_option))]
    #[form(array, name = "categoryId")]
    pub category_id: Option<Vec<CategoryId>>,
    /// Versions affected by the issue.
    #[builder(default, setter(into, strip_option))]
    #[form(array, name = "versionId")]
    pub version_id: Option<Vec<MilestoneId>>,
    /// Milestones targeted by the issue.
    #[builder(default, setter(into, strip_option))]
    #[form(array, name = "milestoneId")]
    pub milestone_id: Option<Vec<MilestoneId>>,
    /// Priority to assign.
    #[builder(setter(into))]
    #[form(name = "priorityId")]
    pub priority_id: PriorityId,
    /// Member to assign the issue to.
    #[builder(default, setter(into, strip_option))]
    #[form(name = "assigneeId")]
    pub assignee_id: Option<UserId>,
    /// Members to notify about the change.
    #[builder(default, setter(into, strip_option))]
    #[form(array, name = "notifiedUserId")]
    pub notified_user_ids: Option<Vec<UserId>>,
    /// Uploaded attachments to associate with the issue.
    #[builder(default, setter(into, strip_option))]
    #[form(array, name = "attachmentId")]
    pub attachment_ids: Option<Vec<AttachmentId>>,
}

impl AddIssueWithApiDateParams {
    /// Starts building the request parameters.
    #[must_use]
    pub fn builder() -> AddIssueWithApiDateParamsBuilder {
        AddIssueWithApiDateParamsBuilder::default()
    }
}

impl IntoRequest for AddIssueWithApiDateParams {
    fn method(&self) -> HttpMethod {
        HttpMethod::Post
    }

    fn path(&self) -> String {
        "/api/v2/issues".to_string()
    }

    fn to_form(&self) -> impl Serialize {
        let params: Vec<(String, String)> = self.into();
        params
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};

    #[test]
    fn test_api_date_integration() {
        let start_datetime = Utc.with_ymd_and_hms(2024, 6, 24, 12, 30, 45).unwrap();
        let due_datetime = Utc.with_ymd_and_hms(2024, 12, 31, 23, 59, 59).unwrap();

        let params = AddIssueWithApiDateParamsBuilder::default()
            .project_id(ProjectId::new(1))
            .summary("Test Issue with ApiDate".to_string())
            .issue_type_id(IssueTypeId::new(1))
            .priority_id(PriorityId::new(1))
            .start_date(ApiDate::new(start_datetime))
            .due_date(ApiDate::new(due_datetime))
            .build()
            .unwrap();

        let form_params: Vec<(String, String)> = (&params).into();

        // Check that ApiDate fields are properly formatted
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
    fn test_api_date_from_datetime_conversion() {
        let datetime = Utc.with_ymd_and_hms(2024, 1, 15, 9, 0, 0).unwrap();

        // Test automatic conversion from DateTime<Utc>
        let params = AddIssueWithApiDateParamsBuilder::default()
            .project_id(ProjectId::new(1))
            .summary("Test".to_string())
            .issue_type_id(IssueTypeId::new(1))
            .priority_id(PriorityId::new(1))
            .start_date(ApiDate::from(datetime))
            .build()
            .unwrap();

        let form_params: Vec<(String, String)> = (&params).into();
        let start_date_param = form_params.iter().find(|(key, _)| key == "startDate");

        assert_eq!(
            start_date_param.map(|(_, value)| value.as_str()),
            Some("2024-01-15")
        );
    }
}
