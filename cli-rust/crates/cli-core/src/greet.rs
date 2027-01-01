//! greet — the example use case: a command as a pure function over
//! consumer-owned ports.
//!
//! It touches no I/O and reads no clock of its own: the caller supplies
//! `now()`, so tests can freeze time and the function stays a plain input
//! to plain output.
//!
//! The layer contract it demonstrates end to end: **core returns data (never
//! writes a stream), adapters own argv/stdio, and the binary maps the
//! returned envelope onto stdout/stderr plus a versioned exit code.**

use cli_contracts::{ENVELOPE_VERSION, EnvelopeError, EnvelopeResult, ErrorCode, OkEnvelope};

/// The input of the greet use case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GreetInput {
    /// The name to greet. Trimmed; empty is a validation failure.
    pub name: String,
}

/// The consumer-owned ports the use case needs.
pub trait GreetPorts {
    /// The current time, in milliseconds since the Unix epoch.
    fn now(&self) -> u64;
}

/// The payload of a successful greet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Greeting {
    /// The rendered greeting text.
    pub greeting: String,
    /// The instant the greeting was produced, from the injected clock.
    pub at: u64,
}

/// Greet `input.name`.
///
/// Returns a validation error envelope when the name is empty or blank.
pub fn greet(input: &GreetInput, ports: &dyn GreetPorts) -> EnvelopeResult<Greeting> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(EnvelopeError::new(
            ErrorCode::ValidationFailed,
            "name must not be empty",
        ));
    }
    Ok(OkEnvelope {
        v: ENVELOPE_VERSION,
        ok: true,
        data: Greeting {
            greeting: format!("Hello, {name}!"),
            at: ports.now(),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FrozenClock(u64);

    impl GreetPorts for FrozenClock {
        fn now(&self) -> u64 {
            self.0
        }
    }

    fn frozen() -> FrozenClock {
        FrozenClock(1_700_000_000_000)
    }

    #[test]
    fn returns_a_versioned_ok_envelope_with_a_greeting() {
        let result = greet(
            &GreetInput {
                name: "Ada".to_owned(),
            },
            &frozen(),
        );
        let ok = result.expect("greet should succeed");
        assert_eq!(ok.v, ENVELOPE_VERSION);
        assert!(ok.ok);
        assert_eq!(ok.data.greeting, "Hello, Ada!");
        assert_eq!(ok.data.at, 1_700_000_000_000);
    }

    #[test]
    fn trims_surrounding_whitespace_from_the_name() {
        let result = greet(
            &GreetInput {
                name: "  Ada  ".to_owned(),
            },
            &frozen(),
        );
        let ok = result.expect("greet should succeed");
        assert_eq!(ok.data.greeting, "Hello, Ada!");
    }

    #[test]
    fn rejects_an_empty_name_with_the_validation_error() {
        let result = greet(
            &GreetInput {
                name: "   ".to_owned(),
            },
            &frozen(),
        );
        let err = result.expect_err("blank name must fail");
        assert_eq!(err.code, ErrorCode::ValidationFailed.as_str());
        assert_eq!(err.message, "name must not be empty");
        // A validation failure exits 7 — the envelope says so without the
        // caller having to know the table.
        assert_eq!(err.exit_code().code(), 7);
    }

    #[test]
    fn the_version_stamp_comes_from_the_injected_clock() {
        struct OtherClock;
        impl GreetPorts for OtherClock {
            fn now(&self) -> u64 {
                42
            }
        }
        let ok = greet(
            &GreetInput {
                name: "Ada".to_owned(),
            },
            &OtherClock,
        )
        .expect("succeeds");
        assert_eq!(ok.data.at, 42);
    }
}
