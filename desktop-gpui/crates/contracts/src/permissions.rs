//! The permission catalog — `module.resource.action` codes.
//!
//! A permission is a string, not a struct: the server sends it, the
//! catalog in `contracts/v1/permissions.json` lists it, and the client
//! checks it. Splitting it into parts is a convenience for the surfaces
//! that group by module.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// A single permission code.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Permission(String);

impl Permission {
    /// A permission code.
    ///
    /// The empty string is rejected: a permission that names nothing is a
    /// bug, and a check against it would silently succeed.
    pub fn new(code: impl Into<String>) -> Result<Self, PermissionError> {
        let code = code.into();
        if code.trim().is_empty() {
            return Err(PermissionError::Empty);
        }
        Ok(Self(code))
    }

    /// The code as the wire spells it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The module part of the code (`leads` in `leads.lead.write`).
    ///
    /// An empty string when the code has no dot.
    #[must_use]
    pub fn module(&self) -> &str {
        self.0.split('.').next().unwrap_or_default()
    }
}

impl std::fmt::Display for Permission {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Why a permission code was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PermissionError {
    /// The code was empty or blank.
    #[error("a permission code must not be empty")]
    Empty,
}

/// The set of permissions a session holds.
///
/// A `BTreeSet` so the set is stable and comparable: two sessions with the
/// same permissions are equal, and a diagnostics dump is reproducible.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PermissionSet(BTreeSet<Permission>);

impl PermissionSet {
    /// An empty set: nothing is permitted.
    #[must_use]
    pub fn empty() -> Self {
        Self(BTreeSet::new())
    }

    /// A set from the codes it grants.
    ///
    /// # Errors
    ///
    /// Returns the first empty code.
    pub fn from_codes<I, S>(codes: I) -> Result<Self, PermissionError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut set = BTreeSet::new();
        for code in codes {
            set.insert(Permission::new(code)?);
        }
        Ok(Self(set))
    }

    /// Whether the set grants the permission.
    ///
    /// The server authorizes. The client uses this to hide or disable a
    /// control; it never grants.
    #[must_use]
    pub fn allows(&self, permission: &Permission) -> bool {
        self.0.contains(permission)
    }

    /// Whether the set grants the permission with this code.
    #[must_use]
    pub fn allows_code(&self, code: &str) -> bool {
        Permission::new(code).is_ok_and(|p| self.allows(&p))
    }

    /// The number of permissions granted.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether the set grants nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::{Permission, PermissionError, PermissionSet};

    #[test]
    fn an_empty_code_is_rejected() {
        assert_eq!(Permission::new(""), Err(PermissionError::Empty));
        assert_eq!(Permission::new("   "), Err(PermissionError::Empty));
    }

    #[test]
    fn the_module_is_the_first_segment() {
        let permission = Permission::new("leads.lead.write").expect("valid");
        assert_eq!(permission.module(), "leads");
        assert_eq!(permission.as_str(), "leads.lead.write");
    }

    #[test]
    fn a_code_without_a_dot_has_no_module() {
        let permission = Permission::new("admin").expect("valid");
        assert_eq!(permission.module(), "admin");
    }

    #[test]
    fn the_set_answers_exactly_what_it_grants() {
        let set = PermissionSet::from_codes(["leads.lead.write", "projects.project.read"])
            .expect("valid codes");
        assert!(set.allows_code("leads.lead.write"));
        assert!(!set.allows_code("leads.lead.delete"));
        assert_eq!(set.len(), 2);
        assert!(!set.is_empty());
    }

    #[test]
    fn an_empty_set_grants_nothing() {
        let set = PermissionSet::empty();
        assert!(set.is_empty());
        assert!(!set.allows_code("leads.lead.write"));
    }

    #[test]
    fn a_set_rejects_an_empty_code() {
        assert_eq!(
            PermissionSet::from_codes(["leads.lead.write", ""]),
            Err(PermissionError::Empty)
        );
    }
}
