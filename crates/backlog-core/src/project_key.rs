use crate::Error;
use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

/// Backlog limits the project portion of a key to 25 ASCII characters.
const MAX_PROJECT_KEY_LENGTH: usize = 25;

/// A project key unique within a Backlog space.
///
/// Parsing accepts 1 to 25 uppercase ASCII letters, digits or underscores.
/// Deserialization preserves the key supplied by the API.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ProjectKey(String);

impl FromStr for ProjectKey {
    type Err = Error;

    /// # Errors
    ///
    /// Returns [`Error::InvalidProjectKey`] for an invalid length or character.
    fn from_str(key: &str) -> Result<Self, Self::Err> {
        if !(1..=MAX_PROJECT_KEY_LENGTH).contains(&key.len())
            || !key
                .bytes()
                .all(|b| matches!(b, b'A'..=b'Z' | b'0'..=b'9' | b'_'))
        {
            return Err(Error::InvalidProjectKey(key.to_owned()));
        }
        Ok(Self(key.to_owned()))
    }
}

impl AsRef<str> for ProjectKey {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl From<ProjectKey> for String {
    fn from(key: ProjectKey) -> Self {
        key.0
    }
}

impl fmt::Display for ProjectKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
