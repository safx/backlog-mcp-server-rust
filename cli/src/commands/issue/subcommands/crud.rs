//! Create, Update, Delete operations for issues
//!
//! This module provides handlers for issue modification operations.
//! All functions require the `issue_writable` feature flag.

use super::parse_csv_ids;
use crate::commands::common::{CliResult, date_to_start_of_day};
use backlog_api_client::ProjectIdOrKey;
use backlog_api_client::client::BacklogApiClient;
use backlog_core::IssueKey;
use backlog_core::identifier::{
    CategoryId, CustomFieldId, IssueTypeId, MilestoneId, PriorityId, ResolutionId, UserId,
};
use backlog_issue::models::CustomFieldInput;
use backlog_issue::{AddIssueParamsBuilder, DeleteIssueParams, UpdateIssueParamsBuilder};
use blg::custom_fields;
use std::collections::HashMap;
use std::path::Path;

fn parse_custom_fields(
    args: &[String],
    path: Option<&Path>,
) -> CliResult<Option<HashMap<CustomFieldId, CustomFieldInput>>> {
    let fields = if let Some(path) = path {
        let path = path
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("Invalid UTF-8 in file path: {path:?}"))?;
        custom_fields::parse_custom_fields_json(path)
            .map_err(|e| anyhow::anyhow!("Error parsing custom fields JSON: {e}"))?
    } else if !args.is_empty() {
        custom_fields::parse_custom_field_args(args)
            .map_err(|e| anyhow::anyhow!("Error parsing custom fields: {e}"))?
    } else {
        return Ok(None);
    };
    Ok(Some(fields))
}

/// Create a new issue
///
/// Corresponds to `POST /api/v2/issues`
pub async fn create(
    client: &BacklogApiClient,
    args: crate::commands::issue::args::CreateIssueArgs,
) -> CliResult<()> {
    println!("Creating new issue...");

    let project_id_or_key = args.project_id.parse::<ProjectIdOrKey>()?;
    let project_id = match project_id_or_key {
        ProjectIdOrKey::Id(id) | ProjectIdOrKey::EitherIdOrKey(id, _) => id,
        ProjectIdOrKey::Key(_) => {
            anyhow::bail!("Project key not supported for issue creation. Please use project ID.");
        }
    };

    let mut builder = AddIssueParamsBuilder::default();
    builder
        .project_id(project_id)
        .summary(args.summary)
        .issue_type_id(IssueTypeId::new(args.issue_type_id))
        .priority_id(PriorityId::new(args.priority_id));

    if let Some(description) = args.description {
        builder.description(description);
    }

    if let Some(assignee_id) = args.assignee_id {
        builder.assignee_id(UserId::new(assignee_id));
    }

    if let Some(due_date) = args.due_date {
        builder.due_date(date_to_start_of_day(due_date));
    }
    if let Some(categories) = args.category_ids {
        builder.category_id(parse_csv_ids::<CategoryId>(&categories, |id| {
            format!("Invalid category ID in --category-ids: '{id}'")
        })?);
    }
    if let Some(milestones) = args.milestone_ids {
        builder.milestone_id(parse_csv_ids::<MilestoneId>(&milestones, |id| {
            format!("Invalid milestone ID in --milestone-ids: '{id}'")
        })?);
    }

    if let Some(fields) =
        parse_custom_fields(&args.custom_fields, args.custom_fields_json.as_deref())?
    {
        builder.custom_fields(fields);
    }

    let params = builder.build()?;

    let issue = client.issue().add_issue(params).await?;
    println!("Issue created successfully!");
    println!("Issue Key: {}", issue.issue_key);
    println!("Issue ID: {}", issue.id);
    println!("Summary: {}", issue.summary);
    println!("Status: {}", issue.status.name);
    Ok(())
}

/// Update an existing issue
///
/// Corresponds to `PATCH /api/v2/issues/:issueIdOrKey`
pub async fn update(
    client: &BacklogApiClient,
    args: crate::commands::issue::args::UpdateIssueArgs,
) -> CliResult<()> {
    println!("Updating issue: {}", args.issue_id_or_key);

    let issue_id_or_key = args
        .issue_id_or_key
        .parse::<backlog_api_client::IssueIdOrKey>()?;

    let mut builder = UpdateIssueParamsBuilder::default();
    builder.issue_id_or_key(issue_id_or_key);

    if let Some(summary) = args.summary {
        builder.summary(summary);
    }

    if let Some(description) = args.description {
        builder.description(description);
    }

    if let Some(issue_type_id) = args.issue_type_id {
        builder.issue_type_id(IssueTypeId::new(issue_type_id));
    }

    if let Some(priority_id) = args.priority_id {
        builder.priority_id(PriorityId::new(priority_id));
    }

    if let Some(status_id) = args.status_id {
        builder.status_id(status_id);
    }

    if let Some(assignee_id) = args.assignee_id {
        builder.assignee_id(UserId::new(assignee_id));
    }

    if let Some(resolution_id) = args.resolution_id {
        builder.resolution_id(ResolutionId::new(resolution_id));
    }

    if let Some(due_date) = args.due_date {
        builder.due_date(date_to_start_of_day(due_date));
    }

    if let Some(comment) = args.comment {
        builder.comment(comment);
    }

    if let Some(fields) =
        parse_custom_fields(&args.custom_fields, args.custom_fields_json.as_deref())?
    {
        builder.custom_fields(fields);
    }

    let params = builder.build()?;

    let issue = client.issue().update_issue(params).await?;
    println!("Issue updated successfully!");
    println!("Issue Key: {}", issue.issue_key);
    println!("Summary: {}", issue.summary);
    println!("Status: {}", issue.status.name);
    Ok(())
}

/// Delete an issue
///
/// Corresponds to `DELETE /api/v2/issues/:issueKey`
pub async fn delete(client: &BacklogApiClient, issue_key: String) -> CliResult<()> {
    println!("Deleting issue: {issue_key}");

    let issue_key = issue_key.parse::<IssueKey>()?;

    let issue = client
        .issue()
        .delete_issue(DeleteIssueParams::new(issue_key))
        .await?;
    println!("Issue deleted successfully!");
    println!("Deleted Issue Key: {}", issue.issue_key);
    println!("Summary: {}", issue.summary);
    Ok(())
}
