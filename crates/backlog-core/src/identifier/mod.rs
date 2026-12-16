//! Typed identifiers for Backlog resources, including 64-bit revision and pull request numbers.

use crate::Error;
use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

#[cfg(feature = "schemars")]
use schemars::JsonSchema;

/// Provides the underlying value when working with different kinds of IDs.
pub trait Identifier {
    /// The integer or owned string used to represent the ID.
    type Id;

    /// Returns an owned value, copying string data for [`DocumentId`].
    #[must_use]
    fn value(&self) -> Self::Id;
}

macro_rules! impl_identifier {
    ($(#[doc = $doc:literal] $vis:vis struct $type_name:ident($ty:ty);)*) => {
        $(
            #[doc = $doc]
            #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
            #[cfg_attr(feature = "schemars", derive(JsonSchema))]
            $vis struct $type_name($ty);

            impl $type_name {
                /// Wraps the numeric value without imposing a nonzero constraint.
                #[must_use]
                pub fn new(value: $ty) -> Self {
                    Self(value)
                }
            }

            impl Identifier for $type_name {
                type Id = $ty;

                fn value(&self) -> Self::Id {
                    self.0
                }
            }

            impl From<$ty> for $type_name {
                fn from(value: $ty) -> Self {
                    Self::new(value)
                }
            }

            impl FromStr for $type_name {
                type Err = Error;

                /// # Errors
                ///
                /// Returns [`Error::InvalidParameter`] for a malformed or out-of-range integer.
                fn from_str(s: &str) -> Result<Self, Self::Err> {
                    s.parse().map(Self::new).map_err(|_| {
                        Error::InvalidParameter(format!(
                            "Failed to parse {} from string '{s}': expected a {} integer.",
                            stringify!($type_name),
                            stringify!($ty)
                        ))
                    })
                }
            }

            impl fmt::Display for $type_name {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    write!(f, "{}", self.0)
                }
            }
        )*
    };
}

impl_identifier! {
    /// Numeric project ID, distinct from the project key.
    pub struct ProjectId(u32);
    /// Numeric user ID, distinct from the login name.
    pub struct UserId(u32);
    /// Space-wide issue ID, distinct from the issue number within a project.
    pub struct IssueId(u32);
    /// Numeric space ID, distinct from the space subdomain.
    pub struct SpaceId(u32);
    /// Identifies a project milestone or version.
    pub struct MilestoneId(u32);
    /// Identifies an issue category.
    pub struct CategoryId(u32);
    /// Identifies an issue type defined in a project.
    pub struct IssueTypeId(u32);
    /// Identifies an issue status.
    pub struct StatusId(u32);
    /// Identifies an issue priority.
    pub struct PriorityId(u32);
    /// Identifies an issue resolution.
    pub struct ResolutionId(u32);
    /// Identifies an issue comment.
    pub struct CommentId(u32);
    /// Identifies a file attached to an issue.
    pub struct AttachmentId(u32);
    /// Identifies a file attached to a wiki page.
    pub struct WikiAttachmentId(u32);
    /// Identifies a file attached to a pull request.
    pub struct PullRequestAttachmentId(u32);
    /// Identifies a file attached to a document.
    pub struct DocumentAttachmentId(u32);
    /// Identifies a link to an external file.
    pub struct ExternalFileLinkId(u32);
    /// Identifies a notification.
    pub struct NotificationId(u32);
    /// Identifies a star given to a Backlog resource.
    pub struct StarId(u32);
    /// Identifies a shared file or directory.
    pub struct SharedFileId(u32);
    /// Identifies a custom field definition.
    pub struct CustomFieldId(u32);
    /// Identifies an item in a custom field.
    pub struct CustomFieldItemId(u32);
    /// Numeric Git repository ID, distinct from its name.
    pub struct RepositoryId(u32);
    /// Internal pull request ID, distinct from its repository-local number.
    pub struct PullRequestId(u32);
    /// Identifies a pull request comment.
    pub struct PullRequestCommentId(u32);
    /// Identifies an option in a custom list.
    pub struct CustomListItemId(u32);
    /// Identifies a wiki page.
    pub struct WikiId(u32);
    /// Identifies a wiki tag.
    pub struct WikiTagId(u32);
    /// Identifies a kind of activity.
    pub struct ActivityTypeId(u32);
    /// Identifies an individual activity.
    pub struct ActivityId(u32);
    /// Identifies a team.
    pub struct TeamId(u32);
    /// Identifies a watch on an issue.
    pub struct WatchingId(u32);
    /// Identifies a webhook configuration.
    pub struct WebhookId(u32);
    /// Revision number in a Subversion repository.
    pub struct SvnRevision(u64);
    /// Pull request number within a Git repository.
    pub struct PullRequestNumber(u64);
}

mod document_id;
pub use document_id::DocumentId;

#[cfg(test)]
mod activity_id_test;

#[cfg(test)]
mod u64_identifier_test;
