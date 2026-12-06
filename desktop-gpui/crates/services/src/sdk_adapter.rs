//! The SDK client — the one place a request to the backend leaves the
//! process.
//!
//! It owns the **host allowlist** (a request to an unlisted host never
//! leaves), the **middleware pipeline** (bearer token, tenant id,
//! correlation id, retry) and the **error mapper** (an HTTP status and a
//! problem body into an [`AppError`]).
//!
//! The token is attached in exactly one place, here. It never reaches a
//! view, a view-model, a log line or a crash report — that is what makes
//! the redaction rule enforceable.

use contracts::{AppError, ErrorKind};

/// The hosts the client is allowed to talk to.
///
/// An empty allowlist allows nothing: a client that has not been told
/// where the backend is makes no requests at all. That is the safe
/// default, not a bug.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostAllowlist {
    hosts: Vec<String>,
}

impl HostAllowlist {
    /// An allowlist of the given hosts.
    ///
    /// The hosts are compared case-insensitively: a DNS name is
    /// case-insensitive, and a scheme or a port typo must not become a
    /// silent refusal.
    #[must_use]
    pub fn new<I, S>(hosts: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        Self {
            hosts: hosts
                .into_iter()
                .map(|host| host.as_ref().to_ascii_lowercase())
                .collect(),
        }
    }

    /// Whether a request to the host may leave the process.
    #[must_use]
    pub fn allows(&self, host: &str) -> bool {
        let host = host.to_ascii_lowercase();
        self.hosts.iter().any(|allowed| {
            allowed == &host
                || allowed
                    .strip_prefix("*.")
                    .is_some_and(|domain| host.ends_with(&format!(".{domain}")))
        })
    }

    /// The allowed hosts.
    #[must_use]
    pub fn hosts(&self) -> &[String] {
        &self.hosts
    }
}

/// The headers every request carries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RequestHeaders {
    /// The bearer token.
    ///
    /// It lives here and nowhere else.
    pub bearer_token: Option<String>,
    /// The tenant the request acts in.
    pub tenant_id: Option<String>,
    /// The correlation id that ties the request to the server log.
    pub correlation_id: Option<String>,
    /// The idempotency key, for a request that must not be applied twice.
    pub idempotency_key: Option<String>,
}

impl RequestHeaders {
    /// The headers as a name/value list, in a stable order.
    ///
    /// The bearer token is included: this is the ONE place it is
    /// attached, so it must be present here.
    #[must_use]
    pub fn to_pairs(&self) -> Vec<(&'static str, &str)> {
        let mut pairs: Vec<(&'static str, &str)> = Vec::new();
        if let Some(token) = &self.bearer_token {
            pairs.push(("Authorization", token));
        }
        if let Some(tenant) = &self.tenant_id {
            pairs.push(("X-Tenant-Id", tenant));
        }
        if let Some(correlation) = &self.correlation_id {
            pairs.push(("X-Correlation-Id", correlation));
        }
        if let Some(key) = &self.idempotency_key {
            pairs.push(("Idempotency-Key", key));
        }
        pairs
    }

    /// The headers with every secret replaced, for a log line.
    ///
    /// A diagnostics bundle carries these, never the real ones.
    #[must_use]
    pub fn redacted(&self) -> Vec<(&'static str, &'static str)> {
        self.to_pairs()
            .into_iter()
            .map(|(name, _)| match name {
                "Authorization" => (name, "<redacted>"),
                _ => (name, "<value>"),
            })
            .collect()
    }
}

/// How many times a failed request is retried, and how long to wait.
///
/// The retry is **bounded** and **idempotency-aware**: a request without
/// an idempotency key is not retried, because the server may have
/// applied it before the response was lost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    /// The maximum number of attempts, including the first.
    pub max_attempts: u32,
    /// The delay before the second attempt.
    pub base_delay_ms: u64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            base_delay_ms: 500,
        }
    }
}

impl RetryPolicy {
    /// Whether a request may be attempted again.
    ///
    /// A request without an idempotency key is not retried: the server
    /// may have applied it before the response was lost, and a blind
    /// retry would apply it twice.
    #[must_use]
    pub fn may_retry(&self, attempt: u32, idempotency_key: Option<&str>) -> bool {
        attempt < self.max_attempts && idempotency_key.is_some()
    }

    /// The delay before the given attempt, with exponential backoff.
    #[must_use]
    pub fn delay_ms(&self, attempt: u32) -> u64 {
        self.base_delay_ms
            .saturating_mul(2u64.saturating_pow(attempt.saturating_sub(1)))
    }
}

/// The error mapper: an HTTP status and a problem body into an
/// [`AppError`].
///
/// The mapping lives in one place, not at each call site, so the same
/// status always produces the same state.
#[must_use]
pub fn map_status(status: u16, body: Option<&str>) -> AppError {
    let message = body.unwrap_or_default();
    match status {
        400 | 422 => AppError::new(ErrorKind::Validation, message),
        401 => AppError::new(ErrorKind::Auth, message),
        403 => AppError::forbidden(message),
        404 => AppError::not_found(message),
        409 => AppError::new(ErrorKind::Conflict, message),
        429 => AppError::new(ErrorKind::RateLimited, message),
        500..=599 => AppError::new(ErrorKind::Server, message),
        _ => AppError::new(ErrorKind::Internal, message),
    }
}

#[cfg(test)]
mod tests {
    use super::{HostAllowlist, RequestHeaders, RetryPolicy, map_status};
    use contracts::ErrorKind;

    #[test]
    fn an_empty_allowlist_allows_nothing() {
        let allowlist = HostAllowlist::new(Vec::<String>::new());
        assert!(!allowlist.allows("api.example.com"));
    }

    #[test]
    fn the_allowlist_is_case_insensitive() {
        let allowlist = HostAllowlist::new(["API.example.com"]);
        assert!(allowlist.allows("api.example.com"));
        assert!(allowlist.allows("API.EXAMPLE.COM"));
        assert!(!allowlist.allows("evil.example.com"));
    }

    #[test]
    fn a_wildcard_allowlist_matches_the_subdomains_only() {
        let allowlist = HostAllowlist::new(["*.example.com"]);
        assert!(allowlist.allows("api.example.com"));
        assert!(!allowlist.allows("example.com"));
        assert!(!allowlist.allows("evil.com"));
    }

    #[test]
    fn the_headers_carry_the_token_the_tenant_and_the_correlation_id() {
        let headers = RequestHeaders {
            bearer_token: Some("secret-token".to_string()),
            tenant_id: Some("t-1".to_string()),
            correlation_id: Some("cid-1".to_string()),
            idempotency_key: None,
        };
        let pairs = headers.to_pairs();
        assert_eq!(pairs[0], ("Authorization", "secret-token"));
        assert!(pairs.contains(&("X-Tenant-Id", "t-1")));
        assert!(pairs.contains(&("X-Correlation-Id", "cid-1")));
        assert!(!pairs.iter().any(|(name, _)| *name == "Idempotency-Key"));
    }

    #[test]
    fn the_redacted_headers_never_carry_the_token() {
        let headers = RequestHeaders {
            bearer_token: Some("secret-token".to_string()),
            ..RequestHeaders::default()
        };
        let text = format!("{:?}", headers.redacted());
        assert!(!text.contains("secret-token"), "{text}");
    }

    #[test]
    fn a_request_without_an_idempotency_key_is_not_retried() {
        let policy = RetryPolicy::default();
        assert!(!policy.may_retry(1, None));
        assert!(policy.may_retry(1, Some("key-1")));
        assert!(!policy.may_retry(policy.max_attempts, Some("key-1")));
    }

    #[test]
    fn the_retry_delay_grows() {
        let policy = RetryPolicy::default();
        assert!(policy.delay_ms(2) > policy.delay_ms(1));
    }

    #[test]
    fn the_status_maps_onto_the_error_taxonomy() {
        assert_eq!(map_status(400, None).kind, ErrorKind::Validation);
        assert_eq!(map_status(401, None).kind, ErrorKind::Auth);
        assert_eq!(map_status(403, None).kind, ErrorKind::Forbidden);
        assert_eq!(map_status(404, None).kind, ErrorKind::NotFound);
        assert_eq!(map_status(409, None).kind, ErrorKind::Conflict);
        assert_eq!(map_status(429, None).kind, ErrorKind::RateLimited);
        assert_eq!(map_status(503, None).kind, ErrorKind::Server);
        assert_eq!(map_status(418, None).kind, ErrorKind::Internal);
    }
}
