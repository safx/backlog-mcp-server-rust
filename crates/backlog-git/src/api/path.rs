use backlog_core::{
    ProjectIdOrKey, RepositoryIdOrName,
    identifier::{PullRequestAttachmentId, PullRequestNumber},
};
use std::fmt::Display;

// Compose suffixes with format_args! so only the final path needs a String.
pub(super) fn repositories(project: &ProjectIdOrKey, suffix: impl Display) -> String {
    format!("/api/v2/projects/{project}/git/repositories{suffix}")
}

pub(super) fn repository(
    project: &ProjectIdOrKey,
    repo: &RepositoryIdOrName,
    suffix: impl Display,
) -> String {
    repositories(project, format_args!("/{repo}{suffix}"))
}

pub(super) fn pull_requests(
    project: &ProjectIdOrKey,
    repo: &RepositoryIdOrName,
    suffix: impl Display,
) -> String {
    repository(project, repo, format_args!("/pullRequests{suffix}"))
}

pub(super) fn pull_request(
    project: &ProjectIdOrKey,
    repo: &RepositoryIdOrName,
    number: PullRequestNumber,
    suffix: impl Display,
) -> String {
    pull_requests(project, repo, format_args!("/{number}{suffix}"))
}

pub(super) fn attachment(
    project: &ProjectIdOrKey,
    repo: &RepositoryIdOrName,
    number: PullRequestNumber,
    attachment: PullRequestAttachmentId,
) -> String {
    pull_request(
        project,
        repo,
        number,
        format_args!("/attachments/{attachment}"),
    )
}
