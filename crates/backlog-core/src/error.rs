/// Errors reported when parsing or validating Backlog identifiers and parameters.
#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Error {
    /// The subdomain has an invalid length or character.
    #[error("Invalid space key: {0}")]
    InvalidSpaceKey(String),

    /// The project key has an invalid length or character.
    #[error("Invalid project key: {0}")]
    InvalidProjectKey(String),

    /// The input matches neither a project ID nor a project key.
    #[error("Invalid project id or key: {0}")]
    InvalidProjectIdOrKey(String),

    /// The input matches neither an issue ID nor an issue key.
    #[error("Invalid issue id or key: {0}")]
    InvalidIssueIdOrKey(String),

    /// The project prefix or the numeric part of the issue key is invalid.
    #[error("Invalid issue key: {0}")]
    InvalidIssueKey(String),

    /// The issue number within a project must be positive.
    #[error("Invalid issue key id: {0} (must be non-zero)")]
    InvalidIssueKeyId(u32),

    /// The role name is unknown or has incorrect capitalization.
    #[error("Invalid role type: {0}")]
    InvalidRole(String),

    /// The numeric code does not identify a known role.
    #[error("Invalid role id: {0}")]
    InvalidRoleId(i32),

    /// The document ID is not a 32-digit lowercase hexadecimal string.
    #[error("Invalid document id: {0}")]
    InvalidDocumentId(String),

    /// The repository name has an invalid length, prefix or character.
    #[error("Invalid repository name: {0}")]
    InvalidRepositoryName(String),

    /// The input matches neither a repository ID nor a repository name.
    #[error("Invalid repository id or name: {0}")]
    InvalidRepositoryIdOrName(String),

    /// An API parameter failed validation, with details in the message.
    #[error("Invalid parameter: {0}")]
    InvalidParameter(String),
}

/// A result that reports a Backlog validation [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display_invalid_space_key() {
        let err = Error::InvalidSpaceKey("abc".to_string());
        assert_eq!(err.to_string(), "Invalid space key: abc");
    }

    #[test]
    fn test_error_display_invalid_project_key() {
        let err = Error::InvalidProjectKey("test-project".to_string());
        assert_eq!(err.to_string(), "Invalid project key: test-project");
    }

    #[test]
    fn test_error_display_invalid_project_id_or_key() {
        let err = Error::InvalidProjectIdOrKey("invalid".to_string());
        assert_eq!(err.to_string(), "Invalid project id or key: invalid");
    }

    #[test]
    fn test_error_display_invalid_issue_id_or_key() {
        let err = Error::InvalidIssueIdOrKey("bad-issue".to_string());
        assert_eq!(err.to_string(), "Invalid issue id or key: bad-issue");
    }

    #[test]
    fn test_error_display_invalid_issue_key() {
        let err = Error::InvalidIssueKey("PROJ-abc".to_string());
        assert_eq!(err.to_string(), "Invalid issue key: PROJ-abc");
    }

    #[test]
    fn test_error_display_invalid_issue_key_id() {
        let err = Error::InvalidIssueKeyId(0);
        assert_eq!(
            err.to_string(),
            "Invalid issue key id: 0 (must be non-zero)"
        );
    }

    #[test]
    fn test_error_display_invalid_role() {
        let err = Error::InvalidRole("superadmin".to_string());
        assert_eq!(err.to_string(), "Invalid role type: superadmin");
    }

    #[test]
    fn test_error_display_invalid_parameter() {
        let err = Error::InvalidParameter("count must be positive".to_string());
        assert_eq!(err.to_string(), "Invalid parameter: count must be positive");
    }
}
