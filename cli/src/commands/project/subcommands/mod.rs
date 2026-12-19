//! Project subcommand implementations
//!
//! Each module handles a specific category of project commands.

pub mod categories;
#[cfg(feature = "project_writable")]
pub mod crud;
pub mod custom_fields;
pub mod issue_types;
pub mod list;
pub mod misc;
pub mod statuses;
pub mod teams;
pub mod users;
pub mod versions;
