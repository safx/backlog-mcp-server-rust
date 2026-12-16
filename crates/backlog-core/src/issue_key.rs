use crate::{Error, ProjectKey};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{fmt, num::NonZeroU32, str::FromStr};

/// A project key and a positive issue number, such as `BLG-123`.
///
/// The issue number must fit in a `u32` and have no sign or leading zeros.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IssueKey {
    project_key: ProjectKey,
    key_id: NonZeroU32,
}

impl IssueKey {
    /// Borrows the project portion, such as `BLG` in `BLG-123`.
    #[must_use]
    pub fn project_key(&self) -> &ProjectKey {
        &self.project_key
    }
}

impl From<IssueKey> for String {
    fn from(issue_key: IssueKey) -> Self {
        issue_key.to_string()
    }
}

impl fmt::Display for IssueKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.project_key, self.key_id)
    }
}

impl FromStr for IssueKey {
    type Err = Error;

    /// # Errors
    ///
    /// Returns [`Error::InvalidIssueKey`] with the full input for an invalid
    /// project key, missing separator or invalid issue number.
    fn from_str(key: &str) -> Result<Self, Self::Err> {
        let invalid_key = || Error::InvalidIssueKey(key.to_owned());
        let (project, number) = key.split_once('-').ok_or_else(invalid_key)?;
        // Integer parsing alone accepts a leading plus sign and leading zeros.
        if !matches!(number.as_bytes().first(), Some(b'1'..=b'9')) {
            return Err(invalid_key());
        }
        let key_id = number.parse().map_err(|_| invalid_key())?;
        let project_key = project.parse().map_err(|_| invalid_key())?;
        Ok(Self {
            project_key,
            key_id,
        })
    }
}

impl Serialize for IssueKey {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for IssueKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::deserialize::from_str(deserializer, "an issue key such as BLG-123")
    }
}
