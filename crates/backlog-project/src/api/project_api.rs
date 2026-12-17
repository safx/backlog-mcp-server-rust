use backlog_api_core::Result;
use backlog_client::Client;
#[cfg(feature = "writable")]
use backlog_domain_models::Milestone;

#[cfg(feature = "writable")]
use super::{
    AddCategoryParams, AddCategoryResponse, AddCustomFieldParams, AddCustomFieldResponse,
    AddIssueTypeParams, AddIssueTypeResponse, AddListItemToCustomFieldParams,
    AddListItemToCustomFieldResponse, AddMilestoneParams, AddProjectAdministratorParams,
    AddProjectAdministratorResponse, AddProjectParams, AddProjectResponse, AddProjectTeamParams,
    AddProjectTeamResponse, AddProjectUserParams, AddProjectUserResponse, AddStatusParams,
    AddStatusResponse, DeleteCategoryParams, DeleteCategoryResponse, DeleteCustomFieldParams,
    DeleteCustomFieldResponse, DeleteIssueTypeParams, DeleteIssueTypeResponse,
    DeleteListItemFromCustomFieldParams, DeleteListItemFromCustomFieldResponse,
    DeleteProjectAdministratorParams, DeleteProjectAdministratorResponse, DeleteProjectParams,
    DeleteProjectResponse, DeleteProjectTeamParams, DeleteProjectTeamResponse,
    DeleteProjectUserParams, DeleteProjectUserResponse, DeleteStatusParams, DeleteStatusResponse,
    DeleteVersionParams, DeleteVersionResponse, UpdateCategoryParams, UpdateCategoryResponse,
    UpdateCustomFieldParams, UpdateCustomFieldResponse, UpdateIssueTypeParams,
    UpdateIssueTypeResponse, UpdateListItemToCustomFieldParams,
    UpdateListItemToCustomFieldResponse, UpdateProjectParams, UpdateProjectResponse,
    UpdateStatusOrderParams, UpdateStatusOrderResponse, UpdateStatusParams, UpdateStatusResponse,
    UpdateVersionParams, UpdateVersionResponse,
};
use super::{
    GetCategoryListParams, GetCategoryListResponse, GetCustomFieldListParams,
    GetCustomFieldListResponse, GetIssueTypeListParams, GetIssueTypeListResponse,
    GetMilestoneListParams, GetMilestoneListResponse, GetPriorityListParams,
    GetPriorityListResponse, GetProjectAdministratorListParams,
    GetProjectAdministratorListResponse, GetProjectDetailParams, GetProjectDetailResponse,
    GetProjectDiskUsageParams, GetProjectDiskUsageResponse, GetProjectIconParams,
    GetProjectListParams, GetProjectListResponse, GetProjectRecentUpdatesParams,
    GetProjectRecentUpdatesResponse, GetProjectTeamListParams, GetProjectTeamListResponse,
    GetProjectUserListParams, GetProjectUserListResponse, GetRecentlyViewedProjectsParams,
    GetRecentlyViewedProjectsResponse, GetResolutionListParams, GetResolutionListResponse,
    GetStatusListParams, GetStatusListResponse,
};

/// Sends project requests using the configured Backlog client.
pub struct ProjectApi(Client);

impl ProjectApi {
    pub fn new(client: Client) -> Self {
        Self(client)
    }

    /// Gets the list of projects.
    /// Corresponds to `GET /api/v2/projects`.
    pub async fn get_project_list(
        &self,
        params: GetProjectListParams,
    ) -> Result<GetProjectListResponse> {
        self.0.execute(params).await
    }

    /// Gets a project by its ID or key.
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey`.
    pub async fn get_project(
        &self,
        params: GetProjectDetailParams,
    ) -> Result<GetProjectDetailResponse> {
        self.0.execute(params).await
    }

    /// Gets the list of statuses for a project.
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/statuses`.
    pub async fn get_status_list(
        &self,
        params: GetStatusListParams,
    ) -> Result<GetStatusListResponse> {
        self.0.execute(params).await
    }

    /// Gets the list of issue types for a project.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/issueTypes`.
    pub async fn get_issue_type_list(
        &self,
        params: GetIssueTypeListParams,
    ) -> Result<GetIssueTypeListResponse> {
        self.0.execute(params).await
    }

    /// Gets the list of version milestones for a project.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/versions`.
    pub async fn get_version_milestone_list(
        &self,
        params: GetMilestoneListParams,
    ) -> Result<GetMilestoneListResponse> {
        self.0.execute(params).await
    }

    /// Gets the list of categories for a project.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/categories`.
    pub async fn get_category_list(
        &self,
        params: GetCategoryListParams,
    ) -> Result<GetCategoryListResponse> {
        self.0.execute(params).await
    }

    /// Gets the list of priorities.
    ///
    /// Corresponds to `GET /api/v2/priorities`.
    pub async fn get_priority_list(&self) -> Result<GetPriorityListResponse> {
        self.0.execute(GetPriorityListParams).await
    }

    /// Gets the list of resolutions.
    ///
    /// Corresponds to `GET /api/v2/resolutions`.
    pub async fn get_resolution_list(&self) -> Result<GetResolutionListResponse> {
        self.0.execute(GetResolutionListParams).await
    }

    /// Gets the project icon image data.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/image`.
    pub async fn get_project_icon(&self, params: GetProjectIconParams) -> Result<Vec<u8>> {
        let downloaded_file = self.0.download_file(params).await?;
        Ok(downloaded_file.bytes.to_vec())
    }

    /// Gets the disk usage for a project.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/diskUsage`.
    pub async fn get_disk_usage(
        &self,
        params: GetProjectDiskUsageParams,
    ) -> Result<GetProjectDiskUsageResponse> {
        self.0.execute(params).await
    }

    /// Gets the list of project members.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/users`.
    pub async fn get_project_user_list(
        &self,
        params: GetProjectUserListParams,
    ) -> Result<GetProjectUserListResponse> {
        self.0.execute(params).await
    }

    /// Gets the list of project administrators.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/administrators`.
    pub async fn get_project_administrator_list(
        &self,
        params: GetProjectAdministratorListParams,
    ) -> Result<GetProjectAdministratorListResponse> {
        self.0.execute(params).await
    }

    /// Gets the list of custom fields for a project.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/customFields`.
    pub async fn get_custom_field_list(
        &self,
        params: GetCustomFieldListParams,
    ) -> Result<GetCustomFieldListResponse> {
        self.0.execute(params).await
    }

    /// Gets recent updates in the project.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/activities`.
    pub async fn get_project_recent_updates(
        &self,
        params: GetProjectRecentUpdatesParams,
    ) -> Result<GetProjectRecentUpdatesResponse> {
        self.0.execute(params).await
    }

    /// Gets the list of recently viewed projects.
    ///
    /// Corresponds to `GET /api/v2/users/myself/recentlyViewedProjects`.
    pub async fn get_recently_viewed_projects(
        &self,
        params: GetRecentlyViewedProjectsParams,
    ) -> Result<GetRecentlyViewedProjectsResponse> {
        self.0.execute(params).await
    }

    /// Gets the list of teams in a project.
    ///
    /// Corresponds to `GET /api/v2/projects/:projectIdOrKey/teams`.
    pub async fn get_project_team_list(
        &self,
        params: GetProjectTeamListParams,
    ) -> Result<GetProjectTeamListResponse> {
        self.0.execute(params).await
    }
}

#[cfg(feature = "writable")]
impl ProjectApi {
    /// Adds a category to a project.
    ///
    /// Corresponds to `POST /api/v2/projects/:projectIdOrKey/categories`.
    pub async fn add_category(&self, params: AddCategoryParams) -> Result<AddCategoryResponse> {
        self.0.execute(params).await
    }

    /// Updates a category in a project.
    ///
    /// Corresponds to `PATCH /api/v2/projects/:projectIdOrKey/categories/:id`.
    pub async fn update_category(
        &self,
        params: UpdateCategoryParams,
    ) -> Result<UpdateCategoryResponse> {
        self.0.execute(params).await
    }

    /// Deletes a category from a project.
    ///
    /// Corresponds to `DELETE /api/v2/projects/:projectIdOrKey/categories/:id`.
    pub async fn delete_category(
        &self,
        params: DeleteCategoryParams,
    ) -> Result<DeleteCategoryResponse> {
        self.0.execute(params).await
    }

    /// Adds an issue type to a project.
    ///
    /// Corresponds to `POST /api/v2/projects/:projectIdOrKey/issueTypes`.
    pub async fn add_issue_type(&self, params: AddIssueTypeParams) -> Result<AddIssueTypeResponse> {
        self.0.execute(params).await
    }

    /// Deletes an issue type from a project.
    ///
    /// Corresponds to `DELETE /api/v2/projects/:projectIdOrKey/issueTypes/:id`.
    pub async fn delete_issue_type(
        &self,
        params: DeleteIssueTypeParams,
    ) -> Result<DeleteIssueTypeResponse> {
        self.0.execute(params).await
    }

    /// Updates an issue type in a project.
    /// Corresponds to `PATCH /api/v2/projects/:projectIdOrKey/issueTypes/:id`.
    pub async fn update_issue_type(
        &self,
        params: UpdateIssueTypeParams,
    ) -> Result<UpdateIssueTypeResponse> {
        self.0.execute(params).await
    }

    /// Adds a version/milestone to a project.
    ///
    /// Corresponds to `POST /api/v2/projects/:projectIdOrKey/versions`.
    pub async fn add_version(&self, params: AddMilestoneParams) -> Result<Milestone> {
        self.0.execute(params).await
    }

    /// Updates a version/milestone in a project.
    ///
    /// Corresponds to `PATCH /api/v2/projects/:projectIdOrKey/versions/:id`.
    pub async fn update_version(
        &self,
        params: UpdateVersionParams,
    ) -> Result<UpdateVersionResponse> {
        self.0.execute(params).await
    }

    /// Deletes a version/milestone from a project.
    ///
    /// Corresponds to `DELETE /api/v2/projects/:projectIdOrKey/versions/:id`.
    pub async fn delete_version(
        &self,
        params: DeleteVersionParams,
    ) -> Result<DeleteVersionResponse> {
        self.0.execute(params).await
    }

    /// Adds a status to a project.
    ///
    /// Corresponds to `POST /api/v2/projects/:projectIdOrKey/statuses`.
    pub async fn add_status(&self, params: AddStatusParams) -> Result<AddStatusResponse> {
        self.0.execute(params).await
    }

    /// Updates a status in a project.
    ///
    /// Corresponds to `PATCH /api/v2/projects/:projectIdOrKey/statuses/:id`.
    pub async fn update_status(&self, params: UpdateStatusParams) -> Result<UpdateStatusResponse> {
        self.0.execute(params).await
    }

    /// Deletes a status from a project.
    ///
    /// Corresponds to `DELETE /api/v2/projects/:projectIdOrKey/statuses/:id`.
    pub async fn delete_status(&self, params: DeleteStatusParams) -> Result<DeleteStatusResponse> {
        self.0.execute(params).await
    }

    /// Updates the display order of statuses in a project.
    ///
    /// Corresponds to `PATCH /api/v2/projects/:projectIdOrKey/statuses/updateDisplayOrder`.
    pub async fn update_status_order(
        &self,
        params: UpdateStatusOrderParams,
    ) -> Result<UpdateStatusOrderResponse> {
        self.0.execute(params).await
    }

    /// Updates a custom field in a project.
    ///
    /// Corresponds to `PATCH /api/v2/projects/:projectIdOrKey/customFields/:id`.
    pub async fn update_custom_field(
        &self,
        params: UpdateCustomFieldParams,
    ) -> Result<UpdateCustomFieldResponse> {
        self.0.execute(params).await
    }

    /// Adds a custom field to a project.
    ///
    /// Corresponds to `POST /api/v2/projects/:projectIdOrKey/customFields`.
    pub async fn add_custom_field(
        &self,
        params: AddCustomFieldParams,
    ) -> Result<AddCustomFieldResponse> {
        self.0.execute(params).await
    }

    /// Deletes a custom field from a project.
    ///
    /// Corresponds to `DELETE /api/v2/projects/:projectIdOrKey/customFields/:id`.
    pub async fn delete_custom_field(
        &self,
        params: DeleteCustomFieldParams,
    ) -> Result<DeleteCustomFieldResponse> {
        self.0.execute(params).await
    }

    /// Adds a new item to a list type custom field.
    ///
    /// Only administrators can call this API if the option "Add items in adding or editing issues"
    /// is disabled in settings. Calling API fails if specified custom field's type is not a list.
    ///
    /// Corresponds to `POST /api/v2/projects/:projectIdOrKey/customFields/:id/items`.
    pub async fn add_list_item_to_custom_field(
        &self,
        params: AddListItemToCustomFieldParams,
    ) -> Result<AddListItemToCustomFieldResponse> {
        self.0.execute(params).await
    }

    /// Updates an existing item in a list type custom field.
    ///
    /// Only administrators and project administrators can call this API.
    /// Calling API fails if specified custom field's type is not a list.
    ///
    /// Corresponds to `PATCH /api/v2/projects/:projectIdOrKey/customFields/:id/items/:itemId`.
    pub async fn update_list_item_to_custom_field(
        &self,
        params: UpdateListItemToCustomFieldParams,
    ) -> Result<UpdateListItemToCustomFieldResponse> {
        self.0.execute(params).await
    }

    /// Deletes an item from a list type custom field.
    ///
    /// Only administrators and project administrators can call this API.
    /// Calling API fails if specified custom field's type is not a list.
    ///
    /// Corresponds to `DELETE /api/v2/projects/:projectIdOrKey/customFields/:id/items/:itemId`.
    pub async fn delete_list_item_from_custom_field(
        &self,
        params: DeleteListItemFromCustomFieldParams,
    ) -> Result<DeleteListItemFromCustomFieldResponse> {
        self.0.execute(params).await
    }

    /// Adds a user to a project.
    ///
    /// Corresponds to `POST /api/v2/projects/:projectIdOrKey/users`.
    pub async fn add_project_user(
        &self,
        params: AddProjectUserParams,
    ) -> Result<AddProjectUserResponse> {
        self.0.execute(params).await
    }

    /// Adds a user as a project administrator.
    ///
    /// Corresponds to `POST /api/v2/projects/:projectIdOrKey/administrators`.
    pub async fn add_project_administrator(
        &self,
        params: AddProjectAdministratorParams,
    ) -> Result<AddProjectAdministratorResponse> {
        self.0.execute(params).await
    }

    /// Removes a user from a project.
    ///
    /// Corresponds to `DELETE /api/v2/projects/:projectIdOrKey/users`.
    pub async fn delete_project_user(
        &self,
        params: DeleteProjectUserParams,
    ) -> Result<DeleteProjectUserResponse> {
        self.0.execute(params).await
    }

    /// Removes an administrator from a project.
    ///
    /// Corresponds to `DELETE /api/v2/projects/:projectIdOrKey/administrators`.
    pub async fn delete_project_administrator(
        &self,
        params: DeleteProjectAdministratorParams,
    ) -> Result<DeleteProjectAdministratorResponse> {
        self.0.execute(params).await
    }

    /// Adds a team to a project.
    ///
    /// Corresponds to `POST /api/v2/projects/:projectIdOrKey/teams`.
    pub async fn add_project_team(
        &self,
        params: AddProjectTeamParams,
    ) -> Result<AddProjectTeamResponse> {
        self.0.execute(params).await
    }

    /// Removes a team from a project.
    ///
    /// Corresponds to `DELETE /api/v2/projects/:projectIdOrKey/teams`.
    pub async fn delete_project_team(
        &self,
        params: DeleteProjectTeamParams,
    ) -> Result<DeleteProjectTeamResponse> {
        self.0.execute(params).await
    }

    /// Updates a project.
    ///
    /// Corresponds to `PATCH /api/v2/projects/:projectIdOrKey`.
    pub async fn update_project(
        &self,
        params: UpdateProjectParams,
    ) -> Result<UpdateProjectResponse> {
        self.0.execute(params).await
    }

    /// Adds a new project.
    ///
    /// Corresponds to `POST /api/v2/projects`.
    pub async fn add_project(&self, params: AddProjectParams) -> Result<AddProjectResponse> {
        self.0.execute(params).await
    }

    /// Deletes a project.
    ///
    /// Corresponds to `DELETE /api/v2/projects/:projectIdOrKey`.
    pub async fn delete_project(
        &self,
        params: DeleteProjectParams,
    ) -> Result<DeleteProjectResponse> {
        self.0.execute(params).await
    }
}
