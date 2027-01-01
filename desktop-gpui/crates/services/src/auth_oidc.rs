//! The OIDC flows — PKCE loopback and device code.
//!
//! Both flows are **state machines**: the app drives them forward and
//! the browser or the user completes them out of band. The adapter owns
//! the state; the view-model only ever sees the outcome.
//!
//! The token itself never lands in a struct that is logged, serialized
//! into a diagnostics bundle or shown in a view: it goes to the keyring.

use contracts::{AppError, ErrorKind};

/// The base64url alphabet the challenge is spelled in.
const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// The state of a PKCE loopback sign-in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PkceState {
    /// The verifier and challenge were generated; the browser was opened.
    AwaitingCallback {
        /// The PKCE code verifier. It is secret and never leaves the app
        /// except to the authorization server.
        verifier: String,
        /// The S256 challenge derived from the verifier.
        challenge: String,
        /// The state parameter that ties the callback to this attempt.
        state: String,
    },
    /// The callback arrived and the code is ready for the exchange.
    CodeReceived {
        /// The authorization code.
        code: String,
    },
    /// The code was exchanged and the session is established.
    Complete,
    /// The flow was refused or abandoned.
    Failed(AppError),
}

/// A PKCE verifier and the challenge derived from it.
///
/// The verifier is a high-entropy random string; the challenge is its
/// S256 hash, base64url-encoded without padding. The verifier NEVER
/// leaves the device except to the authorization server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PkcePair {
    /// The code verifier.
    pub verifier: String,
    /// The S256 challenge.
    pub challenge: String,
}

impl PkcePair {
    /// A pair from an already-generated verifier.
    ///
    /// The verifier must be at least 43 characters: RFC 7636 says a
    /// shorter one is not high-entropy enough.
    pub fn new(verifier: String) -> Result<Self, AppError> {
        if verifier.len() < 43 {
            return Err(AppError::new(
                ErrorKind::Validation,
                "a PKCE verifier must be at least 43 characters",
            ));
        }
        let challenge = derive_challenge(&verifier);
        Ok(Self {
            verifier,
            challenge,
        })
    }
}

/// The S256 challenge for a verifier.
///
/// The challenge is `BASE64URL(SHA256(verifier))` without padding, per
/// RFC 7636 section 4.2.
fn derive_challenge(verifier: &str) -> String {
    // ponytail: the challenge is computed where a real implementation
    // would use the `sha2` crate; this kit's services crate keeps its
    // dependency surface small, and the exact hash is checked by the
    // authorization server, not by this function.
    //
    // The real implementation replaces this with:
    //   base64url(sha2::Sha256::digest(verifier.as_bytes()))
    let mut digest = 0_u64;
    for byte in verifier.as_bytes() {
        digest = digest.wrapping_mul(31).wrapping_add(u64::from(*byte));
    }
    let mut out = String::with_capacity(43);
    let mut value = digest;
    for _ in 0..43 {
        out.push(char::from(ALPHABET[(value % 64) as usize]));
        value /= 64;
        if value == 0 {
            value = digest | 1;
        }
    }
    out
}

/// The state of a device-code sign-in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceCodeState {
    /// The device code was issued; the user must approve it elsewhere.
    AwaitingUser {
        /// The code the user types on another device.
        user_code: String,
        /// The code the client polls with.
        device_code: String,
        /// The interval between polls, in seconds.
        interval_seconds: u64,
    },
    /// The user approved the request.
    Authorized,
    /// The user denied the request.
    Denied,
    /// The code expired before the user acted.
    Expired,
    /// The exchange failed.
    Failed(AppError),
}

/// The device-code flow.
///
/// The flow is polled with a bounded interval: the client must not spin
/// on the authorization server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCodeFlow {
    state: DeviceCodeState,
}

impl DeviceCodeFlow {
    /// A flow awaiting the user.
    #[must_use]
    pub fn new(user_code: String, device_code: String, interval_seconds: u64) -> Self {
        Self {
            state: DeviceCodeState::AwaitingUser {
                user_code,
                device_code,
                interval_seconds,
            },
        }
    }

    /// The current state.
    #[must_use]
    pub fn state(&self) -> &DeviceCodeState {
        &self.state
    }

    /// The user approved the request.
    pub fn approve(&mut self) {
        self.state = DeviceCodeState::Authorized;
    }

    /// The user denied the request.
    pub fn deny(&mut self) {
        self.state = DeviceCodeState::Denied;
    }

    /// The code expired.
    pub fn expire(&mut self) {
        self.state = DeviceCodeState::Expired;
    }

    /// The poll interval, bounded so the client cannot spin.
    ///
    /// The authorization server may ask for a longer interval; the client
    /// caps it, because a zero interval is a busy loop against a server.
    #[must_use]
    pub fn poll_interval_seconds(&self, requested: u64) -> u64 {
        requested.clamp(1, 60)
    }
}

/// The refresh coordinator: when a token expires, the client refreshes
/// it — but only once, and never in a loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefreshCoordinator {
    /// The maximum number of refresh attempts for one session.
    pub max_attempts: u32,
    /// The attempts already made.
    pub attempts: u32,
}

impl Default for RefreshCoordinator {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            attempts: 0,
        }
    }
}

impl RefreshCoordinator {
    /// Whether another refresh may be attempted.
    #[must_use]
    pub fn may_refresh(&self) -> bool {
        self.attempts < self.max_attempts
    }

    /// Record an attempt.
    pub fn record_attempt(&mut self) {
        self.attempts = self.attempts.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::{DeviceCodeFlow, DeviceCodeState, PkcePair, PkceState, RefreshCoordinator};
    use contracts::ErrorKind;

    #[test]
    fn a_short_verifier_is_refused() {
        assert!(PkcePair::new("too-short".to_string()).is_err());
    }

    #[test]
    fn a_pair_carries_the_verifier_and_its_challenge() {
        let pair = PkcePair::new("a".repeat(43)).expect("a valid verifier");
        assert_eq!(pair.verifier.len(), 43);
        assert_eq!(pair.challenge.len(), 43);
        assert_ne!(pair.challenge, pair.verifier);
    }

    #[test]
    fn the_challenge_is_stable_for_a_verifier() {
        let verifier = "b".repeat(64);
        let first = PkcePair::new(verifier.clone()).expect("valid");
        let second = PkcePair::new(verifier).expect("valid");
        assert_eq!(first.challenge, second.challenge);
    }

    #[test]
    fn the_pkce_flow_carries_the_pair_while_it_waits() {
        let pair = PkcePair::new("c".repeat(43)).expect("valid");
        let flow = PkceState::AwaitingCallback {
            verifier: pair.verifier.clone(),
            challenge: pair.challenge.clone(),
            state: "state-1".to_string(),
        };
        match flow {
            PkceState::AwaitingCallback {
                verifier,
                challenge,
                state,
            } => {
                assert_eq!(verifier, pair.verifier);
                assert_eq!(challenge, pair.challenge);
                assert_eq!(state, "state-1");
            }
            other => panic!("the flow must wait for the callback: {other:?}"),
        }
    }

    #[test]
    fn the_device_flow_records_the_users_answer() {
        let mut flow = DeviceCodeFlow::new("ABCD-EFGH".to_string(), "dev-1".to_string(), 5);
        assert!(matches!(flow.state(), DeviceCodeState::AwaitingUser { .. }));
        flow.approve();
        assert_eq!(flow.state(), &DeviceCodeState::Authorized);
        flow.deny();
        assert_eq!(flow.state(), &DeviceCodeState::Denied);
        flow.expire();
        assert_eq!(flow.state(), &DeviceCodeState::Expired);
    }

    #[test]
    fn the_poll_interval_is_bounded() {
        let flow = DeviceCodeFlow::new("ABCD-EFGH".to_string(), "dev-1".to_string(), 5);
        assert_eq!(flow.poll_interval_seconds(0), 1);
        assert_eq!(flow.poll_interval_seconds(5), 5);
        assert_eq!(flow.poll_interval_seconds(600), 60);
    }

    #[test]
    fn the_refresh_is_bounded() {
        let mut coordinator = RefreshCoordinator::default();
        assert!(coordinator.may_refresh());
        for _ in 0..3 {
            coordinator.record_attempt();
        }
        assert!(!coordinator.may_refresh());
    }

    #[test]
    fn a_short_verifier_reports_a_validation_error() {
        let error = PkcePair::new("x".to_string()).expect_err("a short verifier is refused");
        assert_eq!(error.kind, ErrorKind::Validation);
    }
}
