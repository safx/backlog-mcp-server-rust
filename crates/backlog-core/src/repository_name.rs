use crate::Error;
use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

/// Backlog limits Git repository names to 100 ASCII characters.
const MAX_REPOSITORY_NAME_LENGTH: usize = 100;

/// A Git repository name starting with an ASCII letter or digit.
///
/// Parsing allows up to 100 ASCII letters, digits, underscores, hyphens and dots.
/// Deserialization preserves the repository name supplied by the API.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RepositoryName(String);

impl FromStr for RepositoryName {
    type Err = Error;

    /// # Errors
    ///
    /// Returns [`Error::InvalidRepositoryName`] for an invalid length, prefix or character.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let mut bytes = name.bytes();
        if name.len() > MAX_REPOSITORY_NAME_LENGTH
            || !bytes.next().is_some_and(|b| b.is_ascii_alphanumeric())
            || !bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
        {
            return Err(Error::InvalidRepositoryName(name.to_owned()));
        }
        Ok(Self(name.to_owned()))
    }
}

impl From<RepositoryName> for String {
    fn from(name: RepositoryName) -> Self {
        name.0
    }
}

impl AsRef<str> for RepositoryName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RepositoryName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
