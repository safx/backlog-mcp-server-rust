use serde_repr::{Deserialize_repr, Serialize_repr};

/// Activity codes recognized by Backlog activity filters.
#[repr(i64)]
#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize_repr, Deserialize_repr,
)]
pub enum ActiveTypeId {
    /// An issue was created.
    IssueCreated = 1,
    /// An issue was updated.
    IssueUpdated = 2,
    /// A comment was added to an issue.
    IssueCommented = 3,
    /// An issue was deleted.
    IssueDeleted = 4,
    /// A wiki page was created.
    WikiCreated = 5,
    /// A wiki page was updated.
    WikiUpdated = 6,
    /// A wiki page was deleted.
    WikiDeleted = 7,
    /// A shared file was added.
    FileAdded = 8,
    /// A shared file was updated.
    FileUpdated = 9,
    /// A shared file was deleted.
    FileDeleted = 10,
    /// A revision was committed to Subversion.
    SVNCommitted = 11,
    /// Commits were pushed to Git.
    GitPushed = 12,
    /// A Git repository was created.
    GitRepositoryCreated = 13,
    /// Several issues were updated together.
    IssueMultiUpdated = 14,
    /// A user joined the project.
    ProjectUserAdded = 15,
    /// A user was removed from the project.
    ProjectUserDeleted = 16,
    /// A notification was added to a comment.
    CommentNotificationAdded = 17,
    /// A pull request was opened.
    PullRequestAdded = 18,
    /// A pull request was updated.
    PullRequestUpdated = 19,
    /// A comment was added to a pull request.
    CommentAddedOnPullRequest = 20,
    /// A pull request was deleted.
    PullRequestDeleted = 21,
    /// A milestone was created.
    MilestoneCreated = 22,
    /// A milestone was updated.
    MilestoneUpdated = 23,
    /// A milestone was deleted.
    MilestoneDeleted = 24,
    /// A group joined the project.
    ProjectGroupAdded = 25,
    /// A group was removed from the project.
    ProjectGroupDeleted = 26,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_variants_serialize_deserialize() {
        let test_cases = [
            (ActiveTypeId::IssueCreated, 1),
            (ActiveTypeId::IssueUpdated, 2),
            (ActiveTypeId::IssueCommented, 3),
            (ActiveTypeId::IssueDeleted, 4),
            (ActiveTypeId::WikiCreated, 5),
            (ActiveTypeId::WikiUpdated, 6),
            (ActiveTypeId::WikiDeleted, 7),
            (ActiveTypeId::FileAdded, 8),
            (ActiveTypeId::FileUpdated, 9),
            (ActiveTypeId::FileDeleted, 10),
            (ActiveTypeId::SVNCommitted, 11),
            (ActiveTypeId::GitPushed, 12),
            (ActiveTypeId::GitRepositoryCreated, 13),
            (ActiveTypeId::IssueMultiUpdated, 14),
            (ActiveTypeId::ProjectUserAdded, 15),
            (ActiveTypeId::ProjectUserDeleted, 16),
            (ActiveTypeId::CommentNotificationAdded, 17),
            (ActiveTypeId::PullRequestAdded, 18),
            (ActiveTypeId::PullRequestUpdated, 19),
            (ActiveTypeId::CommentAddedOnPullRequest, 20),
            (ActiveTypeId::PullRequestDeleted, 21),
            (ActiveTypeId::MilestoneCreated, 22),
            (ActiveTypeId::MilestoneUpdated, 23),
            (ActiveTypeId::MilestoneDeleted, 24),
            (ActiveTypeId::ProjectGroupAdded, 25),
            (ActiveTypeId::ProjectGroupDeleted, 26),
        ];

        for (variant, expected_value) in test_cases {
            // Serialize
            let serialized = serde_json::to_string(&variant).unwrap();
            assert_eq!(serialized, expected_value.to_string());

            // Deserialize
            let deserialized: ActiveTypeId = serde_json::from_str(&serialized).unwrap();
            assert_eq!(deserialized, variant);
        }
    }

    #[test]
    fn test_ordering() {
        assert!(ActiveTypeId::IssueCreated < ActiveTypeId::IssueUpdated);
        assert!(ActiveTypeId::ProjectGroupDeleted > ActiveTypeId::ProjectGroupAdded);
    }
}
