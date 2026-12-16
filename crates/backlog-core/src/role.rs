use crate::Error;
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::{fmt, str::FromStr};

#[cfg(feature = "schemars")]
use schemars::JsonSchema;

/// A member's space role, serialized as a numeric code and displayed as a lowercase name.
#[repr(i8)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize_repr, Deserialize_repr,
)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
pub enum Role {
    /// Space administrator.
    Admin = 1,
    /// Regular space member.
    User = 2,
    /// Member with reporter permissions.
    Reporter = 3,
    /// Member with read-only access.
    Viewer = 4,
    /// Guest on a classic plan.
    Guest = 5,
}

impl Role {
    /// All roles in ascending API code order, available without allocation.
    pub const ALL: [Self; 5] = [
        Self::Admin,
        Self::User,
        Self::Reporter,
        Self::Viewer,
        Self::Guest,
    ];

    /// Returns an owned list of roles in the same order as [`Self::ALL`].
    #[must_use]
    pub fn all() -> Vec<Self> {
        Self::ALL.to_vec()
    }

    /// Returns the lowercase name accepted by [`str::parse`].
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::User => "user",
            Self::Reporter => "reporter",
            Self::Viewer => "viewer",
            Self::Guest => "guest",
        }
    }
}

impl FromStr for Role {
    type Err = Error;

    /// # Errors
    ///
    /// Returns [`Error::InvalidRole`] for an unknown or incorrectly capitalized name.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|role| role.as_str() == s)
            .ok_or_else(|| Error::InvalidRole(s.to_owned()))
    }
}

impl TryFrom<i32> for Role {
    type Error = Error;

    /// # Errors
    ///
    /// Returns [`Error::InvalidRoleId`] if the code does not identify a role.
    fn try_from(value: i32) -> Result<Self, Self::Error> {
        Self::ALL
            .into_iter()
            .find(|role| *role as i32 == value)
            .ok_or(Error::InvalidRoleId(value))
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_str_success() {
        assert_eq!(Role::from_str("admin").unwrap(), Role::Admin);
        assert_eq!(Role::from_str("user").unwrap(), Role::User);
        assert_eq!(Role::from_str("reporter").unwrap(), Role::Reporter);
        assert_eq!(Role::from_str("viewer").unwrap(), Role::Viewer);
        assert_eq!(Role::from_str("guest").unwrap(), Role::Guest);
    }

    #[test]
    fn test_from_str_error() {
        assert_eq!(
            Role::from_str("invalid"),
            Err(Error::InvalidRole("invalid".to_string()))
        );
        assert_eq!(
            Role::from_str("Admin"),
            Err(Error::InvalidRole("Admin".to_string()))
        );
    }

    #[test]
    fn test_try_from_i32_success() {
        assert_eq!(Role::try_from(1).unwrap(), Role::Admin);
        assert_eq!(Role::try_from(2).unwrap(), Role::User);
        assert_eq!(Role::try_from(3).unwrap(), Role::Reporter);
        assert_eq!(Role::try_from(4).unwrap(), Role::Viewer);
        assert_eq!(Role::try_from(5).unwrap(), Role::Guest);
    }

    #[test]
    fn test_try_from_i32_error() {
        assert_eq!(Role::try_from(0), Err(Error::InvalidRoleId(0)));
        assert_eq!(Role::try_from(6), Err(Error::InvalidRoleId(6)));
        assert_eq!(Role::try_from(-1), Err(Error::InvalidRoleId(-1)));
    }

    #[test]
    fn test_display() {
        assert_eq!(Role::Admin.to_string(), "admin");
        assert_eq!(Role::User.to_string(), "user");
        assert_eq!(Role::Reporter.to_string(), "reporter");
        assert_eq!(Role::Viewer.to_string(), "viewer");
        assert_eq!(Role::Guest.to_string(), "guest");
    }

    #[test]
    fn test_all() {
        let roles = Role::all();
        assert_eq!(roles.len(), 5);
        assert!(roles.contains(&Role::Admin));
        assert!(roles.contains(&Role::User));
        assert!(roles.contains(&Role::Reporter));
        assert!(roles.contains(&Role::Viewer));
        assert!(roles.contains(&Role::Guest));
    }
}
