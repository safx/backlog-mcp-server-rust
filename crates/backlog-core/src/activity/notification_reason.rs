//! Mapping between numeric notification codes and Backlog events.

use serde::{Deserialize, Deserializer};
use serde_repr::Serialize_repr;

#[cfg(feature = "schemars")]
use schemars::JsonSchema;

/// Reason codes from `GET /api/v2/notifications`.
///
/// Codes this crate does not know yet deserialize to [`NotificationReason::Unknown`]
/// so that a newly added reason does not break the whole notification list.
#[repr(i8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize_repr)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[non_exhaustive]
pub enum NotificationReason {
    /// No specific reason was supplied.
    NoReason = 0,
    /// An issue was assigned to the recipient.
    AssignedToIssue = 1,
    /// A comment was added to an issue.
    IssueCommented = 2,
    /// An issue was created.
    IssueCreated = 3,
    /// An issue was updated.
    IssueUpdated = 4,
    /// A file was added.
    FileAdded = 5,
    /// A user was added to the project.
    ProjectUserAdded = 6,
    // 7, 8 are reserved for future use
    /// The API explicitly classified the event as other.
    Other = 9,
    /// A pull request was assigned to the recipient.
    AssignedToPullRequest = 10,
    /// A comment was added to a pull request.
    CommentAddedOnPullRequest = 11,
    /// A pull request was opened.
    PullRequestAdded = 12,
    /// A pull request was updated.
    PullRequestUpdated = 13,
    /// A comment was added to a document.
    DocumentCommented = 14,
    /// A reply was added to a document comment.
    DocumentCommentReplied = 15,
    /// Bulk issue creation (notification to the assignee)
    IssueMultiCreated = 16,
    /// The recipient was mentioned in a document.
    DocumentMentioned = 17,
    /// Bulk issue creation (notification to other users)
    IssueMultiCreatedNotified = 18,
    /// An unrecognized code. Its original value is discarded and serialized as `-1`.
    Unknown = -1,
}

impl From<i64> for NotificationReason {
    fn from(code: i64) -> Self {
        match code {
            0 => Self::NoReason,
            1 => Self::AssignedToIssue,
            2 => Self::IssueCommented,
            3 => Self::IssueCreated,
            4 => Self::IssueUpdated,
            5 => Self::FileAdded,
            6 => Self::ProjectUserAdded,
            9 => Self::Other,
            10 => Self::AssignedToPullRequest,
            11 => Self::CommentAddedOnPullRequest,
            12 => Self::PullRequestAdded,
            13 => Self::PullRequestUpdated,
            14 => Self::DocumentCommented,
            15 => Self::DocumentCommentReplied,
            16 => Self::IssueMultiCreated,
            17 => Self::DocumentMentioned,
            18 => Self::IssueMultiCreatedNotified,
            _ => Self::Unknown,
        }
    }
}

impl<'de> Deserialize<'de> for NotificationReason {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        i64::deserialize(deserializer).map(Self::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_notification_reason_serialization() {
        let reason = NotificationReason::IssueCommented;
        let serialized = serde_json::to_string(&reason).unwrap();
        assert_eq!(serialized, "2");
    }

    #[test]
    fn test_notification_reason_deserialization() {
        let json = "3";
        let reason: NotificationReason = serde_json::from_str(json).unwrap();
        assert_eq!(reason, NotificationReason::IssueCreated);
    }

    #[test]
    fn test_all_notification_reasons() {
        let test_cases = [
            (NotificationReason::NoReason, 0),
            (NotificationReason::AssignedToIssue, 1),
            (NotificationReason::IssueCommented, 2),
            (NotificationReason::IssueCreated, 3),
            (NotificationReason::IssueUpdated, 4),
            (NotificationReason::FileAdded, 5),
            (NotificationReason::ProjectUserAdded, 6),
            (NotificationReason::Other, 9),
            (NotificationReason::AssignedToPullRequest, 10),
            (NotificationReason::CommentAddedOnPullRequest, 11),
            (NotificationReason::PullRequestAdded, 12),
            (NotificationReason::PullRequestUpdated, 13),
            (NotificationReason::DocumentCommented, 14),
            (NotificationReason::DocumentCommentReplied, 15),
            (NotificationReason::IssueMultiCreated, 16),
            (NotificationReason::DocumentMentioned, 17),
            (NotificationReason::IssueMultiCreatedNotified, 18),
        ];

        for (reason, expected_value) in test_cases {
            let serialized = serde_json::to_string(&reason).unwrap();
            assert_eq!(serialized, expected_value.to_string());

            let deserialized: NotificationReason = serde_json::from_str(&serialized).unwrap();
            assert_eq!(deserialized, reason);
        }
    }

    #[test]
    fn test_unknown_notification_reason() {
        for json in ["7", "19", "1000", "-5"] {
            let reason: NotificationReason = serde_json::from_str(json).unwrap();
            assert_eq!(reason, NotificationReason::Unknown, "code {json}");
            assert_eq!(
                serde_json::to_string(&reason).expect("numeric reason"),
                "-1",
                "code {json}"
            );
        }
    }
}
