use crate::{Error, ProjectKey, identifier::ProjectId};
use serde::{Deserialize, Serialize};
use std::{fmt, num::NonZeroU32, str::FromStr};

/// A project specified by numeric ID, project key or an ambiguous numeric string.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ProjectIdOrKey {
    /// A numeric project ID.
    Id(ProjectId),
    /// The project key as supplied by the caller.
    Key(ProjectKey),
    /// Both interpretations are valid. Display uses the ID without leading zeros.
    EitherIdOrKey(ProjectId, ProjectKey),
}

impl FromStr for ProjectIdOrKey {
    type Err = Error;

    /// # Errors
    ///
    /// Returns [`Error::InvalidProjectIdOrKey`] if the input is neither a positive ID
    /// nor a valid project key.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match (s.parse::<NonZeroU32>(), s.parse::<ProjectKey>()) {
            (Ok(id), Ok(key)) => Ok(Self::EitherIdOrKey(ProjectId::new(id.get()), key)),
            (Ok(id), Err(_)) => Ok(Self::Id(ProjectId::new(id.get()))),
            (Err(_), Ok(key)) => Ok(Self::Key(key)),
            (Err(_), Err(_)) => Err(Error::InvalidProjectIdOrKey(s.to_owned())),
        }
    }
}

impl fmt::Display for ProjectIdOrKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Id(id) | Self::EitherIdOrKey(id, _) => write!(f, "{id}"),
            Self::Key(key) => write!(f, "{key}"),
        }
    }
}

impl From<ProjectId> for ProjectIdOrKey {
    fn from(id: ProjectId) -> Self {
        ProjectIdOrKey::Id(id)
    }
}

impl From<ProjectKey> for ProjectIdOrKey {
    fn from(key: ProjectKey) -> Self {
        ProjectIdOrKey::Key(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_project_id_or_key_from_str_either() {
        // Numeric strings are valid both as ID and ProjectKey → EitherIdOrKey
        let id_or_key = ProjectIdOrKey::from_str("123").unwrap();
        assert!(matches!(id_or_key, ProjectIdOrKey::EitherIdOrKey(_, _)));
    }

    #[test]
    fn test_project_id_or_key_from_str_key() {
        // Strings with alphabetic characters → Key variant
        let id_or_key = ProjectIdOrKey::from_str("MYPROJECT").unwrap();
        assert!(matches!(id_or_key, ProjectIdOrKey::Key(_)));
    }

    #[test]
    fn test_project_id_or_key_from_str_key_zero() {
        // Zero is not a valid ProjectId, so it should parse as Key
        let id_or_key = ProjectIdOrKey::from_str("0").unwrap();
        assert!(matches!(id_or_key, ProjectIdOrKey::Key(_)));
    }

    #[test]
    fn test_project_id_or_key_from_str_invalid() {
        // Invalid formats
        assert!(ProjectIdOrKey::from_str("").is_err());
        assert!(ProjectIdOrKey::from_str("invalid-key").is_err()); // Hyphen not allowed
        assert!(ProjectIdOrKey::from_str("lowercase").is_err()); // Lowercase not allowed
    }

    #[test]
    fn test_project_id_or_key_display_id() {
        let id_or_key = ProjectIdOrKey::Id(ProjectId::new(456));
        assert_eq!(id_or_key.to_string(), "456");
    }

    #[test]
    fn test_project_id_or_key_display_key() {
        let project_key = ProjectKey::from_str("PROJ").unwrap();
        let id_or_key = ProjectIdOrKey::Key(project_key);
        assert_eq!(id_or_key.to_string(), "PROJ");
    }

    #[test]
    fn test_project_id_or_key_display_either() {
        // EitherIdOrKey prefers to display as ID
        let id_or_key = ProjectIdOrKey::from_str("999").unwrap();
        assert_eq!(id_or_key.to_string(), "999");
    }

    #[test]
    fn test_project_id_or_key_from_types() {
        // From<ProjectId>
        let id_or_key: ProjectIdOrKey = ProjectId::new(789).into();
        assert!(matches!(id_or_key, ProjectIdOrKey::Id(_)));

        // From<ProjectKey>
        let project_key = ProjectKey::from_str("TEST").unwrap();
        let id_or_key: ProjectIdOrKey = project_key.into();
        assert!(matches!(id_or_key, ProjectIdOrKey::Key(_)));
    }

    #[test]
    fn test_project_id_or_key_serde_id() {
        let id_or_key = ProjectIdOrKey::Id(ProjectId::new(123));
        let json = serde_json::to_string(&id_or_key).unwrap();
        assert_eq!(json, "123");

        let deserialized: ProjectIdOrKey = serde_json::from_str(&json).unwrap();
        assert_eq!(id_or_key, deserialized);
    }

    #[test]
    fn test_project_id_or_key_serde_key() {
        let project_key = ProjectKey::from_str("PROJ").unwrap();
        let id_or_key = ProjectIdOrKey::Key(project_key);
        let json = serde_json::to_string(&id_or_key).unwrap();
        assert_eq!(json, "\"PROJ\"");

        let deserialized: ProjectIdOrKey = serde_json::from_str(&json).unwrap();
        assert_eq!(id_or_key, deserialized);
    }
}
