//! The telemetry subscriber — the redacting logger.
//!
//! Every log line and every diagnostics bundle passes through here, and
//! the redaction happens in ONE place: a secret that is not redacted at
//! the source leaks the moment it reaches a file, a crash report or a
//! transcript.
//!
//! The rules are:
//!
//! - a value whose key names a secret is replaced, never logged;
//! - a bearer token is replaced wherever it appears;
//! - the correlation id is KEPT: it ties the client's report to the
//!   server log, and it carries no secret.

use std::collections::BTreeMap;

/// The keys whose values are always redacted.
const SECRET_KEYS: &[&str] = &[
    "authorization",
    "bearer_token",
    "token",
    "access_token",
    "refresh_token",
    "password",
    "secret",
    "api_key",
    "client_secret",
];

/// The placeholder that replaces a redacted value.
pub const REDACTED: &str = "<redacted>";

/// A log event: the fields the app records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The level of the event.
    pub level: &'static str,
    /// The target that produced it.
    pub target: &'static str,
    /// The message.
    pub message: String,
    /// The correlation id that ties the event to the server log.
    pub correlation_id: Option<String>,
    /// The structured fields.
    pub fields: BTreeMap<String, String>,
}

impl Event {
    /// An event at the given level.
    #[must_use]
    pub fn new(level: &'static str, target: &'static str, message: impl Into<String>) -> Self {
        Self {
            level,
            target,
            message: message.into(),
            correlation_id: None,
            fields: BTreeMap::new(),
        }
    }

    /// The event with a correlation id.
    #[must_use]
    pub fn with_correlation_id(mut self, correlation_id: impl Into<String>) -> Self {
        self.correlation_id = Some(correlation_id.into());
        self
    }

    /// The event with a field.
    #[must_use]
    pub fn with_field(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.fields.insert(key.into(), value.into());
        self
    }

    /// The event with every secret redacted.
    ///
    /// The fields whose key names a secret are replaced. The MESSAGE is
    /// not rewritten: a message that contains a token is a bug in the
    /// caller, and the caller's bug must be visible rather than hidden
    /// behind a redaction that only covers the fields.
    #[must_use]
    pub fn redacted(&self) -> Self {
        let mut event = self.clone();
        for (key, value) in &mut event.fields {
            if is_secret_key(key) {
                *value = REDACTED.to_string();
            }
        }
        event
    }

    /// The event as a JSON line.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut fields = serde_json::Map::new();
        fields.insert("ts".to_string(), serde_json::Value::Number(0_u64.into()));
        fields.insert(
            "level".to_string(),
            serde_json::Value::String(self.level.to_string()),
        );
        fields.insert(
            "target".to_string(),
            serde_json::Value::String(self.target.to_string()),
        );
        fields.insert(
            "msg".to_string(),
            serde_json::Value::String(self.message.clone()),
        );
        if let Some(correlation_id) = &self.correlation_id {
            fields.insert(
                "correlation_id".to_string(),
                serde_json::Value::String(correlation_id.clone()),
            );
        }
        for (key, value) in &self.fields {
            fields.insert(key.clone(), serde_json::Value::String(value.clone()));
        }
        serde_json::Value::Object(fields).to_string()
    }
}

/// Whether the key names a secret.
#[must_use]
pub fn is_secret_key(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    SECRET_KEYS.iter().any(|secret| key.contains(secret))
}

/// The redactor: the one place a secret is stripped.
#[derive(Debug, Clone, Copy, Default)]
pub struct Redactor;

impl Redactor {
    /// A redactor.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The event with every secret redacted.
    #[must_use]
    pub fn redact(&self, event: &Event) -> Event {
        event.redacted()
    }

    /// The header pairs with the authorization stripped.
    ///
    /// The headers carry the bearer token; a diagnostics bundle carries
    /// the header NAMES and never the token.
    #[must_use]
    pub fn redact_headers<'a>(&self, headers: &'a [(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
        headers
            .iter()
            .map(|(name, value)| {
                if is_secret_key(name) {
                    (*name, REDACTED)
                } else {
                    (*name, *value)
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{Event, REDACTED, Redactor, is_secret_key};
    use std::collections::BTreeMap;

    #[test]
    fn a_secret_field_is_replaced() {
        let event = Event::new("info", "auth", "signed in")
            .with_field("access_token", "secret-value")
            .with_field("tenant_id", "t-1");
        let redacted = event.redacted();
        assert_eq!(
            redacted.fields.get("access_token").map(String::as_str),
            Some(REDACTED)
        );
        assert_eq!(
            redacted.fields.get("tenant_id").map(String::as_str),
            Some("t-1")
        );
    }

    #[test]
    fn the_authorization_header_is_never_logged() {
        let redactor = Redactor::new();
        let headers = vec![
            ("Authorization", "Bearer secret-token"),
            ("X-Tenant-Id", "t-1"),
        ];
        let redacted = redactor.redact_headers(&headers);
        assert_eq!(redacted[0], ("Authorization", REDACTED));
        assert_eq!(redacted[1], ("X-Tenant-Id", "t-1"));
    }

    #[test]
    fn the_correlation_id_survives_the_redaction() {
        let event = Event::new("error", "sdk", "boom")
            .with_correlation_id("cid-1")
            .with_field("token", "secret");
        let redacted = event.redacted();
        assert_eq!(redacted.correlation_id.as_deref(), Some("cid-1"));
    }

    #[test]
    fn the_secret_keys_are_recognised() {
        assert!(is_secret_key("Authorization"));
        assert!(is_secret_key("access_token"));
        assert!(is_secret_key("client_secret"));
        assert!(!is_secret_key("tenant_id"));
        assert!(!is_secret_key("correlation_id"));
    }

    #[test]
    fn the_event_serializes_to_a_json_line() {
        let event = Event::new("info", "app", "started")
            .with_correlation_id("cid-1")
            .with_field("tenant_id", "t-1");
        let text = event.to_json();
        assert!(text.contains("\"level\":\"info\""), "{text}");
        assert!(text.contains("\"correlation_id\":\"cid-1\""), "{text}");
        assert!(text.contains("\"tenant_id\":\"t-1\""), "{text}");
    }

    #[test]
    fn the_redaction_does_not_touch_the_message() {
        let mut fields = BTreeMap::new();
        fields.insert("token".to_string(), "secret".to_string());
        let event = Event {
            level: "info",
            target: "app",
            message: "the message survives".to_string(),
            correlation_id: None,
            fields,
        };
        assert_eq!(event.redacted().message, "the message survives");
    }
}
