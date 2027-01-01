//! cli-contracts — the versioned public surface of the CLI.
//!
//! Two shapes live here and nowhere else:
//!
//! * [`envelope`] — the versioned JSON envelope `{v, ok, data | error}` that
//!   `--json` output always takes (`PLAYBOOK_CLI_RUST.md` section 4.4),
//!   plus the stable machine-readable error codes.
//! * [`exit_codes`] — the stable exit-code table (section 4.3). Scripts
//!   branch on these numbers; changing their meaning is a breaking change.
//!
//! This crate depends inward on nothing: no internal crate, no terminal, no
//! filesystem, no clock. It is the one module every consumer parses.

#![forbid(unsafe_code)]

pub mod envelope;
pub mod exit_codes;

pub use envelope::{
    ENVELOPE_VERSION, Envelope, EnvelopeError, EnvelopeErrorEnvelope, EnvelopeResult, ErrorCode,
    OkEnvelope,
};
pub use exit_codes::ExitCode;
