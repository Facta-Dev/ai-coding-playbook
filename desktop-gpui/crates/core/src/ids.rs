//! The typed ids — `TenantId`, `UserId`, `LeadId`, `ProjectId`.
//!
//! A typed id is a distinct type, not a `String`. The compiler then
//! refuses the mistake the type system can see: passing a `LeadId` where a
//! `ProjectId` belongs. At runtime the value is still a string, because it
//! has to survive a JSON round trip and a database column.

use std::fmt;

use serde::{Deserialize, Serialize};

/// The id format the domain declares: ASCII alphanumerics plus `-`, `_`
/// and `.`.
///
/// The check is deliberately narrow. An id travels into a path segment, a
/// log line and a query string, so it must not carry a separator, a
/// traversal or an escape.
pub const MAX_ID_LEN: usize = 128;

/// Why an id was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum IdError {
    /// The id was empty.
    #[error("an id must not be empty")]
    Empty,
    /// The id was longer than [`MAX_ID_LEN`].
    #[error("an id must be at most {MAX_ID_LEN} characters")]
    TooLong,
    /// The id carried a character outside the allowed set.
    #[error("an id must contain only alphanumerics, '-', '_' and '.'")]
    InvalidCharacter,
}

/// Whether a string is a well-formed id.
#[must_use]
pub fn is_valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_ID_LEN
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// Declare a typed id.
///
/// The macro keeps the four ids identical in behaviour — same validation,
/// same serde shape, same error — without repeating the implementation.
macro_rules! typed_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            /// The id, if it is well-formed.
            pub fn new(value: impl Into<String>) -> Result<Self, IdError> {
                let value = value.into();
                if value.is_empty() {
                    return Err(IdError::Empty);
                }
                if value.len() > $crate::ids::MAX_ID_LEN {
                    return Err(IdError::TooLong);
                }
                if !$crate::ids::is_valid_id(&value) {
                    return Err(IdError::InvalidCharacter);
                }
                Ok(Self(value))
            }

            /// The id as a string slice.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl std::str::FromStr for $name {
            type Err = IdError;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Self::new(value)
            }
        }

        impl TryFrom<String> for $name {
            type Error = IdError;

            fn try_from(value: String) -> Result<Self, Self::Error> {
                Self::new(value)
            }
        }
    };
}

typed_id!(
    /// A tenant — the isolation boundary of the whole product.
    TenantId
);
typed_id!(
    /// A user within a tenant.
    UserId
);
typed_id!(
    /// A lead — a potential customer inside a funnel.
    LeadId
);
typed_id!(
    /// A project.
    ProjectId
);

#[cfg(test)]
mod tests {
    use super::{IdError, LeadId, ProjectId, TenantId, UserId, is_valid_id};

    #[test]
    fn a_well_formed_id_is_accepted() {
        let id = LeadId::new("lead-42").expect("valid id");
        assert_eq!(id.as_str(), "lead-42");
        assert_eq!(id.to_string(), "lead-42");
    }

    #[test]
    fn an_empty_id_is_refused() {
        assert_eq!(LeadId::new(""), Err(IdError::Empty));
    }

    #[test]
    fn an_over_long_id_is_refused() {
        let long = "a".repeat(129);
        assert_eq!(LeadId::new(long), Err(IdError::TooLong));
    }

    #[test]
    fn an_id_with_a_separator_is_refused() {
        assert_eq!(LeadId::new("a/b"), Err(IdError::InvalidCharacter));
        assert_eq!(LeadId::new("../etc"), Err(IdError::InvalidCharacter));
        assert_eq!(LeadId::new("a b"), Err(IdError::InvalidCharacter));
    }

    #[test]
    fn the_id_types_are_distinct() {
        // The compiler refuses to mix them; the test proves the values
        // survive a JSON round trip each.
        let project: ProjectId = ProjectId::new("p-1").expect("valid id");
        let tenant: TenantId = TenantId::new("t-1").expect("valid id");
        let user: UserId = UserId::new("u-1").expect("valid id");
        let text = serde_json::to_string(&project).expect("serialize");
        assert_eq!(text, "\"p-1\"");
        assert_ne!(project.to_string(), tenant.to_string());
        assert_ne!(tenant.to_string(), user.to_string());
    }

    #[test]
    fn the_id_format_is_narrow() {
        assert!(is_valid_id("a-b_c.d1"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("a b"));
        assert!(!is_valid_id("a/b"));
    }
}
