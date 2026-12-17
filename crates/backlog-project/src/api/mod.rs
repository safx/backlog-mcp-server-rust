//! Request parameters, response types and the optional project client.

#[cfg(feature = "client")]
mod project_api;
#[cfg(feature = "client")]
pub use project_api::ProjectApi;

mod get_category_list;
mod get_custom_field_list;
mod get_issue_type_list;
mod get_milestone_list;
mod get_priority_list;
mod get_project_administrator_list;
mod get_project_detail;
mod get_project_disk_usage;
mod get_project_icon;
mod get_project_list;
mod get_project_recent_updates;
mod get_project_team_list;
mod get_project_user_list;
mod get_recently_viewed_projects;
mod get_resolution_list;
mod get_status_list;

pub use get_category_list::{GetCategoryListParams, GetCategoryListResponse};
pub use get_custom_field_list::{GetCustomFieldListParams, GetCustomFieldListResponse};
pub use get_issue_type_list::{GetIssueTypeListParams, GetIssueTypeListResponse};
pub use get_milestone_list::{GetMilestoneListParams, GetMilestoneListResponse};
pub use get_priority_list::{GetPriorityListParams, GetPriorityListResponse};
pub use get_project_administrator_list::{
    GetProjectAdministratorListParams, GetProjectAdministratorListResponse,
};
pub use get_project_detail::{GetProjectDetailParams, GetProjectDetailResponse};
pub use get_project_disk_usage::{GetProjectDiskUsageParams, GetProjectDiskUsageResponse};
pub use get_project_icon::GetProjectIconParams;
pub use get_project_list::{GetProjectListParams, GetProjectListResponse};
pub use get_project_recent_updates::{
    GetProjectRecentUpdatesParams, GetProjectRecentUpdatesResponse,
};
pub use get_project_team_list::{GetProjectTeamListParams, GetProjectTeamListResponse};
pub use get_project_user_list::{GetProjectUserListParams, GetProjectUserListResponse};
pub use get_recently_viewed_projects::{
    GetRecentlyViewedProjectsParams, GetRecentlyViewedProjectsParamsBuilder,
    GetRecentlyViewedProjectsResponse, RecentlyViewedProject,
};
pub use get_resolution_list::{GetResolutionListParams, GetResolutionListResponse};
pub use get_status_list::{GetStatusListParams, GetStatusListResponse};

#[cfg(feature = "writable")]
mod add_category;
#[cfg(feature = "writable")]
mod add_custom_field;
#[cfg(feature = "writable")]
mod add_issue_type;
#[cfg(feature = "writable")]
mod add_list_item_to_custom_field;
#[cfg(feature = "writable")]
mod add_milestone;
#[cfg(feature = "writable")]
mod add_project;
#[cfg(feature = "writable")]
mod add_project_administrator;
#[cfg(feature = "writable")]
mod add_project_team;
#[cfg(feature = "writable")]
mod add_project_user;
#[cfg(feature = "writable")]
mod add_status;
#[cfg(feature = "writable")]
mod delete_category;
#[cfg(feature = "writable")]
mod delete_custom_field;
#[cfg(feature = "writable")]
mod delete_issue_type;
#[cfg(feature = "writable")]
mod delete_list_item_from_custom_field;
#[cfg(feature = "writable")]
mod delete_project;
#[cfg(feature = "writable")]
mod delete_project_administrator;
#[cfg(feature = "writable")]
mod delete_project_team;
#[cfg(feature = "writable")]
mod delete_project_user;
#[cfg(feature = "writable")]
mod delete_status;
#[cfg(feature = "writable")]
mod delete_version;
#[cfg(feature = "writable")]
mod project_form;
#[cfg(feature = "writable")]
mod update_category;
#[cfg(feature = "writable")]
mod update_custom_field;
#[cfg(feature = "writable")]
mod update_issue_type;
#[cfg(feature = "writable")]
mod update_list_item_to_custom_field;
#[cfg(feature = "writable")]
mod update_project;
#[cfg(feature = "writable")]
mod update_status;
#[cfg(feature = "writable")]
mod update_status_order;
#[cfg(feature = "writable")]
mod update_version;

#[cfg(feature = "writable")]
pub use {
    add_category::{AddCategoryParams, AddCategoryResponse},
    add_custom_field::{AddCustomFieldParams, AddCustomFieldResponse},
    add_issue_type::{AddIssueTypeParams, AddIssueTypeResponse},
    add_list_item_to_custom_field::{
        AddListItemToCustomFieldParams, AddListItemToCustomFieldResponse,
    },
    add_milestone::{AddMilestoneParams, AddMilestoneResponse},
    add_project::{AddProjectParams, AddProjectResponse},
    add_project_administrator::{AddProjectAdministratorParams, AddProjectAdministratorResponse},
    add_project_team::{AddProjectTeamParams, AddProjectTeamResponse},
    add_project_user::{AddProjectUserParams, AddProjectUserResponse},
    add_status::{AddStatusParams, AddStatusResponse},
    delete_category::{DeleteCategoryParams, DeleteCategoryResponse},
    delete_custom_field::{DeleteCustomFieldParams, DeleteCustomFieldResponse},
    delete_issue_type::{DeleteIssueTypeParams, DeleteIssueTypeResponse},
    delete_list_item_from_custom_field::{
        DeleteListItemFromCustomFieldParams, DeleteListItemFromCustomFieldResponse,
    },
    delete_project::{DeleteProjectParams, DeleteProjectResponse},
    delete_project_administrator::{
        DeleteProjectAdministratorParams, DeleteProjectAdministratorResponse,
    },
    delete_project_team::{DeleteProjectTeamParams, DeleteProjectTeamResponse},
    delete_project_user::{DeleteProjectUserParams, DeleteProjectUserResponse},
    delete_status::{DeleteStatusParams, DeleteStatusResponse},
    delete_version::{DeleteVersionParams, DeleteVersionResponse},
    update_category::{UpdateCategoryParams, UpdateCategoryResponse},
    update_custom_field::{UpdateCustomFieldParams, UpdateCustomFieldResponse},
    update_issue_type::{UpdateIssueTypeParams, UpdateIssueTypeResponse},
    update_list_item_to_custom_field::{
        UpdateListItemToCustomFieldParams, UpdateListItemToCustomFieldResponse,
    },
    update_project::{UpdateProjectParams, UpdateProjectResponse},
    update_status::{UpdateStatusParams, UpdateStatusResponse},
    update_status_order::{UpdateStatusOrderParams, UpdateStatusOrderResponse},
    update_version::{UpdateVersionParams, UpdateVersionResponse},
};
