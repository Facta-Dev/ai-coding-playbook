//! The versioned JSON envelope.
//!
//! `--json` output is always one of these two shapes, so a pipeline never
//! has to parse stderr and never has to guess:
//!
//! ```json
//! { "v": 1, "ok": true,  "data": { … } }
//! { "v": 1, "ok": false, "error": { "code": "…", "message": "…" } }
//! ```
//!
//! The `v` field is the envelope version. Bump it when the shape changes;
//! a bump without a fixture is a BLOCK (the exit-code-contract skill).

use serde::{Deserialize, Serialize};

use crate::exit_codes::ExitCode;

/// The current envelope version.
///
/// ponytail: bump this only with a versioned consumer contract — the
/// `exit-code-contract` skill owns the bump + fixture + consumer update.
pub const ENVELOPE_VERSION: u32 = 1;

/// The stable machine-readable error codes.
///
/// A script branches on the `code` string, so it is part of the contract in
/// the same way the exit-code table is. Each code maps to exactly one exit
/// code — that mapping is what lets a consumer read the envelope alone and
/// still know how the process ended.
///
/// The wire form is the `snake_case` variant name (`validation_failed`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ErrorCode {
    /// Invalid CLI usage, arguments or flags.
    Usage,
    /// Authentication missing, invalid or expired.
    AuthFailed,
    /// Authorization or permission denied.
    Forbidden,
    /// Resource not found.
    NotFound,
    /// Conflict (version mismatch, duplicate).
    Conflict,
    /// Input or schema validation error.
    ValidationFailed,
    /// Rate limited.
    RateLimited,
    /// Network failure, DNS/TLS error, timeout or offline.
    Network,
    /// Server error.
    Server,
    /// Client upgrade required.
    UpgradeRequired,
    /// Unclassified error.
    Internal,
}

impl ErrorCode {
    /// The wire string a consumer sees in `error.code`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Usage => "usage",
            Self::AuthFailed => "auth_failed",
            Self::Forbidden => "forbidden",
            Self::NotFound => "not_found",
            Self::Conflict => "conflict",
            Self::ValidationFailed => "validation_failed",
            Self::RateLimited => "rate_limited",
            Self::Network => "network",
            Self::Server => "server",
            Self::UpgradeRequired => "upgrade_required",
            Self::Internal => "internal",
        }
    }

    /// The exit code this error maps to.
    ///
    /// The mapping is one-to-one with the exit-code table, so the envelope
    /// alone tells the consumer how the process ended.
    #[must_use]
    pub fn exit_code(self) -> ExitCode {
        match self {
            Self::Usage => ExitCode::Usage,
            Self::AuthFailed => ExitCode::Auth,
            Self::Forbidden => ExitCode::Forbidden,
            Self::NotFound => ExitCode::NotFound,
            Self::Conflict => ExitCode::Conflict,
            Self::ValidationFailed => ExitCode::Validation,
            Self::RateLimited => ExitCode::RateLimited,
            Self::Network => ExitCode::Network,
            Self::Server => ExitCode::Server,
            Self::UpgradeRequired => ExitCode::UpgradeRequired,
            Self::Internal => ExitCode::GeneralError,
        }
    }

    /// Parse a wire code back into the table.
    ///
    /// Unknown codes return `None`: a newer producer may send a code this
    /// build does not know, and that is a version difference, not an error.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "usage" => Some(Self::Usage),
            "auth_failed" => Some(Self::AuthFailed),
            "forbidden" => Some(Self::Forbidden),
            "not_found" => Some(Self::NotFound),
            "conflict" => Some(Self::Conflict),
            "validation_failed" => Some(Self::ValidationFailed),
            "rate_limited" => Some(Self::RateLimited),
            "network" => Some(Self::Network),
            "server" => Some(Self::Server),
            "upgrade_required" => Some(Self::UpgradeRequired),
            "internal" => Some(Self::Internal),
            _ => None,
        }
    }
}

/// The error payload of a failed envelope.
///
/// Field names are camelCase on the wire (`requiredPermission`), per the
/// documented envelope shape — a `snake_case` wire form would be a breaking
/// contract change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvelopeError {
    /// Stable, machine-readable error code (e.g. `validation_failed`).
    ///
    /// A plain string, not the [`ErrorCode`] enum: a newer producer may
    /// send a code this build does not know, and an unknown code must not
    /// make the envelope undeserializable.
    pub code: String,
    /// Human-readable message. Never carries a secret.
    pub message: String,
    /// The permission the operation required, when the failure was a
    /// permission denial. Its presence means exit code 4.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub required_permission: Option<String>,
    /// Correlation id tying the failure to a log line or a server request.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub correlation_id: Option<String>,
}

impl EnvelopeError {
    /// A failure with the given code and message.
    #[must_use]
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code: code.as_str().to_owned(),
            message: message.into(),
            required_permission: None,
            correlation_id: None,
        }
    }

    /// The exit code this failure maps to.
    ///
    /// A permission denial exits 4 whatever the code says, because the
    /// presence of `requiredPermission` *is* the permission-denial signal.
    /// An unknown code exits 1 (general error) — a code this build does not
    /// know is still a failure, and the process must not report success.
    #[must_use]
    pub fn exit_code(&self) -> ExitCode {
        if self.required_permission.is_some() {
            return ExitCode::Forbidden;
        }
        ErrorCode::from_code(&self.code).map_or(ExitCode::GeneralError, ErrorCode::exit_code)
    }
}

/// A successful envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OkEnvelope<T> {
    /// Envelope version.
    pub v: u32,
    /// Always `true` on the ok variant.
    pub ok: bool,
    /// The payload.
    pub data: T,
}

/// The versioned envelope: exactly one of `data` or `error` is present.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Envelope<T> {
    /// Success.
    Ok(OkEnvelope<T>),
    /// Failure.
    Err(EnvelopeErrorEnvelope),
}

/// The failure envelope. Named to avoid colliding with [`EnvelopeError`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvelopeErrorEnvelope {
    /// Envelope version.
    pub v: u32,
    /// Always `false` on the error variant.
    pub ok: bool,
    /// The error payload.
    pub error: EnvelopeError,
}

/// The result shape a use case returns.
pub type EnvelopeResult<T> = Result<OkEnvelope<T>, EnvelopeError>;

impl<T> Envelope<T> {
    /// Build a successful envelope at the current version.
    #[must_use]
    pub fn ok(data: T) -> Self {
        Self::Ok(OkEnvelope {
            v: ENVELOPE_VERSION,
            ok: true,
            data,
        })
    }

    /// Build a failed envelope at the current version.
    #[must_use]
    pub fn err(error: EnvelopeError) -> Self {
        Self::Err(EnvelopeErrorEnvelope {
            v: ENVELOPE_VERSION,
            ok: false,
            error,
        })
    }

    /// The envelope version carried by this value.
    #[must_use]
    pub fn version(&self) -> u32 {
        match self {
            Self::Ok(o) => o.v,
            Self::Err(e) => e.v,
        }
    }

    /// Whether this is the successful variant.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        matches!(self, Self::Ok(_))
    }
}

impl<T> From<EnvelopeResult<T>> for Envelope<T> {
    fn from(result: EnvelopeResult<T>) -> Self {
        match result {
            Ok(o) => Self::Ok(o),
            Err(e) => Self::err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_envelope_round_trips() {
        let env = Envelope::ok(serde_json::json!({ "greeting": "Hello, Ada!" }));
        let text = serde_json::to_string(&env).expect("serialize");
        let back: Envelope<serde_json::Value> = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(back, env);
        assert_eq!(back.version(), ENVELOPE_VERSION);
        assert!(back.is_ok());
    }

    #[test]
    fn error_envelope_round_trips() {
        let env = Envelope::<serde_json::Value>::err(EnvelopeError::new(
            ErrorCode::ValidationFailed,
            "name must not be empty",
        ));
        let text = serde_json::to_string(&env).expect("serialize");
        let back: Envelope<serde_json::Value> = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(back, env);
        assert!(!back.is_ok());
    }

    #[test]
    fn absent_optional_fields_are_omitted() {
        let env =
            Envelope::<serde_json::Value>::err(EnvelopeError::new(ErrorCode::Forbidden, "nope"));
        let text = serde_json::to_string(&env).expect("serialize");
        assert!(!text.contains("requiredPermission"), "{text}");
        assert!(!text.contains("correlationId"), "{text}");
    }

    #[test]
    fn error_carries_the_required_permission() {
        let mut error = EnvelopeError::new(ErrorCode::Forbidden, "needs admin");
        error.required_permission = Some("admin".to_owned());
        error.correlation_id = Some("cid-1".to_owned());
        let env = Envelope::<serde_json::Value>::err(error);
        let text = serde_json::to_string(&env).expect("serialize");
        assert!(text.contains("requiredPermission"), "{text}");
    }

    #[test]
    fn the_error_code_is_the_snake_case_variant_name_on_the_wire() {
        let env = Envelope::<serde_json::Value>::err(EnvelopeError::new(
            ErrorCode::ValidationFailed,
            "name must not be empty",
        ));
        let text = serde_json::to_string(&env).expect("serialize");
        assert!(text.contains("\"code\":\"validation_failed\""), "{text}");
    }

    #[test]
    fn every_error_code_maps_to_a_documented_exit_code() {
        let all = [
            ErrorCode::Usage,
            ErrorCode::AuthFailed,
            ErrorCode::Forbidden,
            ErrorCode::NotFound,
            ErrorCode::Conflict,
            ErrorCode::ValidationFailed,
            ErrorCode::RateLimited,
            ErrorCode::Network,
            ErrorCode::Server,
            ErrorCode::UpgradeRequired,
            ErrorCode::Internal,
        ];
        for code in all {
            // The wire spelling round-trips through the table.
            assert_eq!(ErrorCode::from_code(code.as_str()), Some(code), "{code:?}");
            // And maps to an exit code from the documented table.
            let exit = code.exit_code();
            assert_ne!(exit, ExitCode::Ok, "{code:?}");
            assert_eq!(ExitCode::from_code(exit.code()), exit, "{code:?}");
        }
    }

    #[test]
    fn a_permission_denial_exits_4_whatever_the_code_says() {
        let mut error = EnvelopeError::new(ErrorCode::Internal, "needs admin");
        error.required_permission = Some("admin".to_owned());
        assert_eq!(error.exit_code(), ExitCode::Forbidden);
        assert_eq!(error.exit_code().code(), 4);
    }

    #[test]
    fn an_error_without_a_permission_maps_through_its_code() {
        let error = EnvelopeError::new(ErrorCode::ValidationFailed, "bad input");
        assert_eq!(error.exit_code(), ExitCode::Validation);
        assert_eq!(error.exit_code().code(), 7);
    }

    #[test]
    fn an_unknown_code_still_deserializes_and_exits_1() {
        // A newer producer may send a code this build does not know. The
        // envelope must stay readable, and the process must not claim
        // success.
        let env: Envelope<serde_json::Value> = serde_json::from_str(
            r#"{"v":1,"ok":false,"error":{"code":"quantum_flux","message":"nope"}}"#,
        )
        .expect("an unknown code must still deserialize");
        let Envelope::Err(e) = &env else {
            panic!("expected the error variant");
        };
        assert_eq!(e.error.code, "quantum_flux");
        assert_eq!(e.error.exit_code(), ExitCode::GeneralError);
        assert_eq!(e.error.exit_code().code(), 1);
    }
}
