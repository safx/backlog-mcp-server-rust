use super::Identifier;
use crate::Error;
use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

#[cfg(feature = "schemars")]
use schemars::JsonSchema;

/// Backlog document IDs are written as 32 lowercase hexadecimal digits.
const DOCUMENT_ID_HEX_LENGTH: usize = 32;

/// A document identifier, preserved verbatim when read from a Backlog response.
///
/// Use [`str::parse`] to validate user input and [`DocumentId::as_str`] to borrow the ID.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
pub struct DocumentId(String);

impl DocumentId {
    /// Wraps an existing ID without validating its length or characters.
    #[must_use]
    pub fn unsafe_new(value: String) -> Self {
        Self(value)
    }

    /// Borrows the document ID without copying the string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Identifier for DocumentId {
    type Id = String;

    /// Copies the ID. Use [`DocumentId::as_str`] to borrow it instead.
    fn value(&self) -> Self::Id {
        self.0.clone()
    }
}

impl FromStr for DocumentId {
    type Err = Error;

    /// # Errors
    ///
    /// Returns [`Error::InvalidDocumentId`] unless the input has 32 lowercase hexadecimal digits.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() != DOCUMENT_ID_HEX_LENGTH
            || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        {
            return Err(Error::InvalidDocumentId(s.to_owned()));
        }
        Ok(Self(s.to_owned()))
    }
}

impl From<DocumentId> for String {
    fn from(id: DocumentId) -> Self {
        id.0
    }
}

impl AsRef<str> for DocumentId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for DocumentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_str_valid() {
        let valid_id = "a1b2c3d4e5f6789012345678901234ab";
        let result = DocumentId::from_str(valid_id).unwrap();
        assert_eq!(result.as_ref(), valid_id);
    }

    #[test]
    fn test_from_str_invalid_length() {
        let short_id = "abc123";
        let result = DocumentId::from_str(short_id);
        assert!(result.is_err());
        assert_eq!(result, Err(Error::InvalidDocumentId(short_id.to_string())));
    }

    #[test]
    fn test_from_str_invalid_chars() {
        let invalid_id = "g1b2c3d4e5f6789012345678901234ab"; // 'g' is not hex
        let result = DocumentId::from_str(invalid_id);
        assert!(result.is_err());
        assert_eq!(
            result,
            Err(Error::InvalidDocumentId(invalid_id.to_string()))
        );
    }

    #[test]
    fn test_from_str_uppercase() {
        let uppercase_id = "A1B2C3D4E5F6789012345678901234AB";
        let result = DocumentId::from_str(uppercase_id);
        assert!(result.is_err()); // Only lowercase hex is valid
    }

    #[test]
    fn test_display() {
        let id = DocumentId::unsafe_new("abc123def456789012345678901234ab".to_string());
        assert_eq!(id.to_string(), "abc123def456789012345678901234ab");
    }

    #[test]
    fn test_identifier_value() {
        let id = DocumentId::unsafe_new("test1234567890abcdef1234567890ab".to_string());
        assert_eq!(id.value(), "test1234567890abcdef1234567890ab");
    }
}
