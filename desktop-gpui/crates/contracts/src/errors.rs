//! The error taxonomy — the stable codes the client and the server share.
//!
//! Every failure that crosses a boundary is an [`AppError`]: a stable
//! [`ErrorKind`], a message that never carries a secret, and the
//! correlation id that ties the report to the server log.
//!
//! The taxonomy is a contract. A new code is a version change; an existing
//! code never changes meaning.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// The stable, machine-readable failure classes.
///
/// The wire spelling is the `snake_case` variant name (`not_found`). A
/// consumer branches on that string, so it is part of the contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    /// The request was malformed or failed a business rule.
    Validation,
    /// The credentials are missing, invalid or expired.
    Auth,
    /// The user is authenticated but lacks the permission.
    Forbidden,
    /// The entity does not exist.
    NotFound,
    /// The request conflicts with the current state (version, duplicate).
    Conflict,
    /// The caller exceeded a quota; a later retry can succeed.
    RateLimited,
    /// The client is offline and the cached state is stale.
    Offline,
    /// The transport failed: DNS, TLS, timeout.
    Network,
    /// The server failed.
    Server,
    /// The client is too old to talk to this server.
    UpgradeRequired,
    /// A managed policy forbids the operation.
    Policy,
    /// Anything unclassified.
    Internal,
}

impl ErrorKind {
    /// The wire spelling of this kind.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Validation => "validation",
            Self::Auth => "auth",
            Self::Forbidden => "forbidden",
            Self::NotFound => "not_found",
            Self::Conflict => "conflict",
            Self::RateLimited => "rate_limited",
            Self::Offline => "offline",
            Self::Network => "network",
            Self::Server => "server",
            Self::UpgradeRequired => "upgrade_required",
            Self::Policy => "policy",
            Self::Internal => "internal",
        }
    }

    /// Whether a retry can succeed without the user changing anything.
    ///
    /// A forbidden surface does not grow a retry button, and neither does
    /// a validation failure.
    #[must_use]
    pub const fn is_retryable(self) -> bool {
        matches!(
            self,
            Self::RateLimited | Self::Offline | Self::Network | Self::Server
        )
    }

    /// Parse a wire spelling back into the taxonomy.
    ///
    /// An unknown spelling returns `None`: a newer producer may send a code
    /// this build does not know, and that is a version difference, not an
    /// error.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "validation" => Some(Self::Validation),
            "auth" => Some(Self::Auth),
            "forbidden" => Some(Self::Forbidden),
            "not_found" => Some(Self::NotFound),
            "conflict" => Some(Self::Conflict),
            "rate_limited" => Some(Self::RateLimited),
            "offline" => Some(Self::Offline),
            "network" => Some(Self::Network),
            "server" => Some(Self::Server),
            "upgrade_required" => Some(Self::UpgradeRequired),
            "policy" => Some(Self::Policy),
            "internal" => Some(Self::Internal),
            _ => None,
        }
    }
}

impl std::fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A failure that crossed a boundary.
///
/// The message is for the user and never carries a secret: the token lives
/// in the OS keyring and the diagnostics bundle redacts it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Error)]
#[error("{kind}: {message}")]
pub struct AppError {
    /// The stable failure class.
    pub kind: ErrorKind,
    /// The human-readable message. Never carries a secret.
    pub message: String,
    /// The id that ties this report to the server log line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
    /// The permission the operation needed, when it was a permission denial.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_permission: Option<String>,
}

impl AppError {
    /// A failure of the given kind.
    #[must_use]
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            correlation_id: None,
            required_permission: None,
        }
    }

    /// A permission denial. The permission travels with the error so the
    /// surface can say which access to ask for.
    #[must_use]
    pub fn forbidden(permission: impl Into<String>) -> Self {
        let permission = permission.into();
        Self {
            kind: ErrorKind::Forbidden,
            message: format!("the '{permission}' permission is required"),
            correlation_id: None,
            required_permission: Some(permission),
        }
    }

    /// A missing entity.
    #[must_use]
    pub fn not_found(what: impl Into<String>) -> Self {
        Self::new(
            ErrorKind::NotFound,
            format!("{} was not found", what.into()),
        )
    }

    /// A managed policy forbids the operation.
    #[must_use]
    pub fn policy(reason: impl Into<String>) -> Self {
        Self::new(ErrorKind::Policy, reason)
    }

    /// Attach the correlation id that ties this failure to the server log.
    #[must_use]
    pub fn with_correlation_id(mut self, correlation_id: impl Into<String>) -> Self {
        self.correlation_id = Some(correlation_id.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{AppError, ErrorKind};

    #[test]
    fn the_wire_spelling_round_trips_through_the_taxonomy() {
        for kind in [
            ErrorKind::Validation,
            ErrorKind::Auth,
            ErrorKind::Forbidden,
            ErrorKind::NotFound,
            ErrorKind::Conflict,
            ErrorKind::RateLimited,
            ErrorKind::Offline,
            ErrorKind::Network,
            ErrorKind::Server,
            ErrorKind::UpgradeRequired,
            ErrorKind::Policy,
            ErrorKind::Internal,
        ] {
            assert_eq!(ErrorKind::from_code(kind.as_str()), Some(kind));
        }
    }

    #[test]
    fn an_unknown_code_is_a_version_difference_not_an_error() {
        assert_eq!(ErrorKind::from_code("quantum_flux"), None);
    }

    #[test]
    fn only_the_transient_kinds_are_retryable() {
        for kind in [
            ErrorKind::RateLimited,
            ErrorKind::Offline,
            ErrorKind::Network,
            ErrorKind::Server,
        ] {
            assert!(kind.is_retryable(), "{kind} must be retryable");
        }
        for kind in [
            ErrorKind::Validation,
            ErrorKind::Auth,
            ErrorKind::Forbidden,
            ErrorKind::NotFound,
            ErrorKind::Conflict,
            ErrorKind::UpgradeRequired,
            ErrorKind::Policy,
            ErrorKind::Internal,
        ] {
            assert!(!kind.is_retryable(), "{kind} must not be retryable");
        }
    }

    #[test]
    fn a_permission_denial_carries_the_permission_it_needed() {
        let error = AppError::forbidden("leads.write");
        assert_eq!(error.kind, ErrorKind::Forbidden);
        assert_eq!(error.required_permission.as_deref(), Some("leads.write"));
        assert!(!error.kind.is_retryable());
    }

    #[test]
    fn the_error_serializes_with_optional_fields_omitted() {
        let error = AppError::new(ErrorKind::Server, "boom");
        let text = serde_json::to_string(&error).expect("serialize");
        assert!(text.contains("\"kind\":\"server\""), "{text}");
        assert!(!text.contains("correlation_id"), "{text}");
        assert!(!text.contains("required_permission"), "{text}");
    }
}
