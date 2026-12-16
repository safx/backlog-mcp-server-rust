use crate::{Error, IssueKey, identifier::IssueId};
use serde::{Deserialize, Serialize};
use std::{fmt, num::NonZeroU32, str::FromStr};

/// An issue specified by numeric ID or a key such as `BLG-42`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum IssueIdOrKey {
    /// A numeric issue ID.
    Id(IssueId),
    /// The issue key as supplied by the caller.
    Key(IssueKey),
}

impl FromStr for IssueIdOrKey {
    type Err = Error;

    /// # Errors
    ///
    /// Returns [`Error::InvalidIssueIdOrKey`] if the input is neither a positive ID
    /// nor a valid issue key.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Ok(id) = s.parse::<NonZeroU32>() {
            return Ok(Self::Id(IssueId::new(id.get())));
        }
        s.parse()
            .map(Self::Key)
            .map_err(|_| Error::InvalidIssueIdOrKey(s.to_owned()))
    }
}

impl fmt::Display for IssueIdOrKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Id(id) => write!(f, "{id}"),
            Self::Key(key) => write!(f, "{key}"),
        }
    }
}

impl From<IssueId> for IssueIdOrKey {
    fn from(id: IssueId) -> Self {
        IssueIdOrKey::Id(id)
    }
}

impl From<IssueKey> for IssueIdOrKey {
    fn from(key: IssueKey) -> Self {
        IssueIdOrKey::Key(key)
    }
}

impl From<IssueIdOrKey> for String {
    fn from(val: IssueIdOrKey) -> Self {
        val.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_issue_id_or_key_from_str_id() {
        assert_eq!(
            IssueIdOrKey::from_str("123"),
            Ok(IssueIdOrKey::Id(IssueId::new(123)))
        );
    }

    #[test]
    fn test_issue_id_or_key_from_str_key() {
        assert_eq!(
            IssueIdOrKey::from_str("BLG-123"),
            Ok(IssueIdOrKey::Key(IssueKey::from_str("BLG-123").unwrap()))
        );
    }

    #[test]
    fn test_issue_id_or_key_from_str_invalid() {
        assert_eq!(
            IssueIdOrKey::from_str("INVALID-KEY-FORMAT"),
            Err(Error::InvalidIssueIdOrKey("INVALID-KEY-FORMAT".to_string()))
        );
        assert_eq!(
            IssueIdOrKey::from_str("0"),
            Err(Error::InvalidIssueIdOrKey("0".to_string()))
        );
        assert_eq!(
            IssueIdOrKey::from_str("-123"),
            Err(Error::InvalidIssueIdOrKey("-123".to_string()))
        );
    }

    #[test]
    fn test_issue_id_or_key_display_id() {
        let id_or_key = IssueIdOrKey::Id(IssueId::new(456));
        assert_eq!(id_or_key.to_string(), "456");
    }

    #[test]
    fn test_issue_id_or_key_display_key() {
        let id_or_key = IssueIdOrKey::Key(IssueKey::from_str("TEST-789").unwrap());
        assert_eq!(id_or_key.to_string(), "TEST-789");
    }

    #[test]
    fn test_issue_id_or_key_from_types() {
        let issue_id = IssueId::new(1);
        let id_or_key_from_id: IssueIdOrKey = issue_id.into();
        assert_eq!(id_or_key_from_id, IssueIdOrKey::Id(IssueId::new(1)));

        let issue_key = IssueKey::from_str("PROJ-2").unwrap();
        let id_or_key_from_key: IssueIdOrKey = issue_key.into();
        assert!(
            matches!(id_or_key_from_key, IssueIdOrKey::Key(key) if key.to_string() == "PROJ-2")
        );
    }

    #[test]
    fn test_issue_id_or_key_into_string() {
        let id_val: String = IssueIdOrKey::Id(IssueId::new(123)).into();
        assert_eq!(id_val, "123");

        let key_val: String = IssueIdOrKey::Key(IssueKey::from_str("KEY-456").unwrap()).into();
        assert_eq!(key_val, "KEY-456");
    }

    #[test]
    fn test_serde_id() {
        let id_or_key = IssueIdOrKey::Id(IssueId::new(123));
        let serialized = serde_json::to_string(&id_or_key).unwrap();
        assert_eq!(serialized, "123");
        let deserialized: IssueIdOrKey = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized, id_or_key);
    }

    #[test]
    fn test_serde_key() {
        let issue_key = IssueKey::from_str("BLG-123").unwrap();
        let id_or_key = IssueIdOrKey::Key(issue_key);
        let serialized = serde_json::to_string(&id_or_key).unwrap();
        assert_eq!(serialized, "\"BLG-123\"");
        let deserialized: IssueIdOrKey = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized, id_or_key);
    }
}
