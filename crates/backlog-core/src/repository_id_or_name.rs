use crate::{Error, RepositoryName, identifier::RepositoryId};
use serde::{Deserialize, Serialize};
use std::{fmt, num::NonZeroU32, str::FromStr};

/// A Git repository specified by ID or name. Parsing gives positive IDs precedence.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RepositoryIdOrName {
    /// A numeric repository ID.
    Id(RepositoryId),
    /// The repository name as supplied by the caller.
    Name(RepositoryName),
}

impl FromStr for RepositoryIdOrName {
    type Err = Error;

    /// # Errors
    ///
    /// Returns [`Error::InvalidRepositoryIdOrName`] if the input is neither a positive ID
    /// nor a valid repository name.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Ok(id) = s.parse::<NonZeroU32>() {
            return Ok(Self::Id(RepositoryId::new(id.get())));
        }
        s.parse()
            .map(Self::Name)
            .map_err(|_| Error::InvalidRepositoryIdOrName(s.to_owned()))
    }
}

impl fmt::Display for RepositoryIdOrName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Id(id) => write!(f, "{id}"),
            Self::Name(name) => write!(f, "{name}"),
        }
    }
}

impl From<RepositoryId> for RepositoryIdOrName {
    fn from(id: RepositoryId) -> Self {
        RepositoryIdOrName::Id(id)
    }
}

impl From<RepositoryName> for RepositoryIdOrName {
    fn from(name: RepositoryName) -> Self {
        RepositoryIdOrName::Name(name)
    }
}

impl From<RepositoryIdOrName> for String {
    fn from(val: RepositoryIdOrName) -> Self {
        match val {
            RepositoryIdOrName::Id(id) => id.to_string(),
            RepositoryIdOrName::Name(name) => name.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_str_id() {
        let result = RepositoryIdOrName::from_str("123").unwrap();
        assert_eq!(result, RepositoryIdOrName::Id(RepositoryId::new(123)));
    }

    #[test]
    fn test_from_str_name() {
        let result = RepositoryIdOrName::from_str("my-repo").unwrap();
        assert!(matches!(result, RepositoryIdOrName::Name(_)));
        assert_eq!(result.to_string(), "my-repo");
    }

    #[test]
    fn test_from_str_zero_as_name() {
        // "0" is valid as a repository name (single alphanumeric char)
        let result = RepositoryIdOrName::from_str("0").unwrap();
        assert!(matches!(result, RepositoryIdOrName::Name(_)));
        assert_eq!(result.to_string(), "0");
    }

    #[test]
    fn test_from_str_invalid() {
        let result = RepositoryIdOrName::from_str("invalid repo");
        assert!(result.is_err());
        assert_eq!(
            result,
            Err(Error::InvalidRepositoryIdOrName("invalid repo".to_string()))
        );
    }

    #[test]
    fn test_display_id() {
        let id_or_name = RepositoryIdOrName::Id(RepositoryId::new(456));
        assert_eq!(id_or_name.to_string(), "456");
    }

    #[test]
    fn test_display_name() {
        let name = RepositoryName::from_str("test-repo").unwrap();
        let id_or_name = RepositoryIdOrName::Name(name);
        assert_eq!(id_or_name.to_string(), "test-repo");
    }

    #[test]
    fn test_from_repository_id() {
        let id = RepositoryId::new(789);
        let id_or_name: RepositoryIdOrName = id.into();
        assert!(matches!(id_or_name, RepositoryIdOrName::Id(_)));
    }

    #[test]
    fn test_from_repository_name() {
        let name = RepositoryName::from_str("my-project").unwrap();
        let id_or_name: RepositoryIdOrName = name.into();
        assert!(matches!(id_or_name, RepositoryIdOrName::Name(_)));
    }

    #[test]
    fn test_into_string() {
        let id_or_name = RepositoryIdOrName::Id(RepositoryId::new(123));
        let s: String = id_or_name.into();
        assert_eq!(s, "123");

        let name = RepositoryName::from_str("repo-name").unwrap();
        let id_or_name = RepositoryIdOrName::Name(name);
        let s: String = id_or_name.into();
        assert_eq!(s, "repo-name");
    }
}
