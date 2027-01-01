//! cli-core — the pure use-case layer of the `<app>` Rust CLI.
//!
//! Modules:
//!
//! * [`greet`] — the one typed feature slice: a pure use case over a
//!   consumer-owned port (the clock).
//! * [`config`] — the layered configuration resolver with the documented
//!   precedence (`PLAYBOOK_CLI_RUST.md` section 8.1, Appendix F).
//! * [`sanitize`] — the terminal output sanitizer (Appendix D).
//!
//! The rule this crate exists to enforce: **no filesystem, no environment,
//! no process, no terminal types**. The use cases take their world as ports
//! and return data; the adapters in `crates/cli` own the effects. The
//! architecture test in `crates/cli/tests/architecture.rs` parses this
//! crate's sources and fails if any of those leak in.
//!
//! The three modules are the crate's public surface: `cli` reaches them as
//! `cli_core::<module>::…` and nothing deeper.

#![forbid(unsafe_code)]

pub mod config;
pub mod greet;
pub mod sanitize;
