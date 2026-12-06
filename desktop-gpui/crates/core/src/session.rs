//! The session — who is signed in, in which tenant, with which role.
//!
//! The session is data, not behaviour: it holds the identity, the active
//! tenant and the role, and it can be serialized and restored. The token
//! that proves the session lives in the OS keyring, never in here.

use serde::{Deserialize, Serialize};

use crate::ids::{TenantId, UserId};

/// The role a user holds in a tenant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActiveRole {
    /// Full access to the tenant.
    Owner,
    /// Administrative access.
    Admin,
    /// Ordinary access.
    Member,
    /// Read-only access.
    Viewer,
}

impl std::fmt::Display for ActiveRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl ActiveRole {
    /// The wire spelling of the role.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Admin => "admin",
            Self::Member => "member",
            Self::Viewer => "viewer",
        }
    }

    /// Parse a wire spelling back into the role.
    #[must_use]
    pub fn parse(role: &str) -> Option<Self> {
        match role {
            "owner" => Some(Self::Owner),
            "admin" => Some(Self::Admin),
            "member" => Some(Self::Member),
            "viewer" => Some(Self::Viewer),
            _ => None,
        }
    }

    /// Whether the role may change data.
    ///
    /// A viewer sees everything and changes nothing.
    #[must_use]
    pub const fn can_write(self) -> bool {
        !matches!(self, Self::Viewer)
    }
}

/// The signed-in user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserProfile {
    /// The user's id.
    pub id: UserId,
    /// The user's display name.
    pub display_name: String,
    /// The user's email. Never a secret: it is an identifier, not a
    /// credential.
    pub email: String,
}

/// The signed-in session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    /// The user.
    pub user: UserProfile,
    /// The tenant the session is active in.
    pub tenant_id: TenantId,
    /// The role the user holds in that tenant.
    pub role: ActiveRole,
    /// The Unix timestamp the session expires at.
    pub expires_at: i64,
}

impl Session {
    /// A session for the user in the tenant.
    #[must_use]
    pub fn new(user: UserProfile, tenant_id: TenantId, role: ActiveRole, expires_at: i64) -> Self {
        Self {
            user,
            tenant_id,
            role,
            expires_at,
        }
    }

    /// Whether the session is still valid at the given timestamp.
    ///
    /// The caller supplies the clock: the domain never reads one.
    #[must_use]
    pub fn is_valid_at(&self, now: i64) -> bool {
        now < self.expires_at
    }
}

/// Where the app is in the sign-in flow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthState {
    /// Nobody is signed in.
    Anonymous,
    /// A sign-in is in flight.
    Authenticating,
    /// The user is signed in.
    Authenticated(Session),
    /// The session expired; the app must sign the user in again.
    Expired,
}

impl AuthState {
    /// The session, when there is one.
    #[must_use]
    pub fn session(&self) -> Option<&Session> {
        match self {
            Self::Authenticated(session) => Some(session),
            _ => None,
        }
    }

    /// Whether a sign-in is in flight.
    #[must_use]
    pub const fn is_authenticating(&self) -> bool {
        matches!(self, Self::Authenticating)
    }
}

#[cfg(test)]
mod tests {
    use super::{ActiveRole, AuthState, Session, UserProfile};
    use crate::ids::{TenantId, UserId};

    fn session() -> Session {
        Session::new(
            UserProfile {
                id: UserId::new("u-1").expect("valid id"),
                display_name: "Ada".to_string(),
                email: "ada@example.com".to_string(),
            },
            TenantId::new("t-1").expect("valid id"),
            ActiveRole::Member,
            1_000,
        )
    }

    #[test]
    fn the_role_spelling_round_trips() {
        for role in [
            ActiveRole::Owner,
            ActiveRole::Admin,
            ActiveRole::Member,
            ActiveRole::Viewer,
        ] {
            assert_eq!(
                ActiveRole::parse(role.as_str()),
                Some(role),
                "{role} must round-trip"
            );
        }
        assert_eq!(ActiveRole::parse("wizard"), None);
    }

    #[test]
    fn a_viewer_cannot_change_data_and_the_others_can() {
        assert!(!ActiveRole::Viewer.can_write());
        assert!(ActiveRole::Member.can_write());
        assert!(ActiveRole::Admin.can_write());
        assert!(ActiveRole::Owner.can_write());
    }

    #[test]
    fn the_session_expires_at_its_deadline() {
        let session = session();
        assert!(session.is_valid_at(999));
        assert!(!session.is_valid_at(1_000));
        assert!(!session.is_valid_at(1_001));
    }

    #[test]
    fn only_the_authenticated_state_carries_a_session() {
        let session = session();
        assert_eq!(
            AuthState::Authenticated(session.clone()).session(),
            Some(&session)
        );
        assert!(AuthState::Anonymous.session().is_none());
        assert!(AuthState::Expired.session().is_none());
        assert!(AuthState::Authenticating.is_authenticating());
    }
}
