use crate::Error;
use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

/// Backlog space subdomains contain 3 to 10 ASCII characters.
const SPACE_KEY_LENGTH: std::ops::RangeInclusive<usize> = 3..=10;

/// The subdomain identifying a Backlog space, such as `myspace` in <https://myspace.backlog.com>.
///
/// Parsing accepts 3 to 10 lowercase ASCII letters, digits or hyphens.
/// Deserialization preserves the original spelling returned by Backlog.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SpaceKey(String);

impl FromStr for SpaceKey {
    type Err = Error;

    /// # Errors
    ///
    /// Returns [`Error::InvalidSpaceKey`] for an invalid length or character.
    fn from_str(key: &str) -> Result<Self, Self::Err> {
        if !SPACE_KEY_LENGTH.contains(&key.len())
            || !key
                .bytes()
                .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'))
        {
            return Err(Error::InvalidSpaceKey(key.to_owned()));
        }
        Ok(Self(key.to_owned()))
    }
}

impl From<SpaceKey> for String {
    fn from(key: SpaceKey) -> Self {
        key.0
    }
}

impl AsRef<str> for SpaceKey {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SpaceKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
