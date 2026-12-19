//! Subcommand modules for issue operations
//!
//! This module organizes issue command handlers into logical groups:
//! - `list`: Basic listing and viewing operations
//! - `crud`: Create, update, and delete operations (require issue_writable)
//! - `comments`: Comment management operations
//! - `attachments`: Attachment management operations
//! - `shared_files`: Shared file linking operations
//! - `participants`: Participant listing operations
//! - `related_issues`: Related issue operations

use crate::commands::common::CliResult;
use anyhow::Context;
use backlog_api_client::IssueIdOrKey;

pub mod attachments;
pub mod comments;
#[cfg(feature = "issue_writable")]
pub mod crud;
pub mod list;
pub mod participants;
pub mod related_issues;
pub mod shared_files;

fn parse_issue(issue_id_or_key: &str) -> CliResult<IssueIdOrKey> {
    issue_id_or_key
        .parse()
        .with_context(|| format!("Failed to parse issue_id_or_key '{issue_id_or_key}'"))
}

#[cfg(feature = "issue_writable")]
fn parse_csv_ids<T: From<u32>>(input: &str, message: impl Fn(&str) -> String) -> CliResult<Vec<T>> {
    input
        .split(',')
        .map(str::trim)
        .map(|id| id.parse::<u32>().map(T::from).with_context(|| message(id)))
        .collect()
}
