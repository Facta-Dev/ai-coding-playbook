# ADR 0001 — Rust + cargo, no heavy runtime in the pure core

- **Status:** accepted
- **Applies to:** the `<app>` Rust CLI kit
- **Playbook:** `PLAYBOOK_CLI_RUST.md` sections 1 and 3

## Context

The kit needs a language whose binary starts fast, ships as one file per
OS/arch, has no garbage-collector pause in a `--version` fast path, and
whose dependency graph the compiler can enforce rather than a linter.

The template also needs a **pure core**: use cases that take their world as
ports and return data, with no filesystem, no environment, no process and no
terminal types. That is what makes the core testable without a real
terminal and what lets the same use case serve the TUI, print mode and a
future RPC server.

The tension is that Rust ecosystems tend to pull a runtime into everything:
`tokio` for async, a framework for the CLI, a crate for JSON, a crate for
errors. Each pull is individually reasonable and collectively it turns a
pure core into a program that owns a reactor.

## Decision

1. **Rust 2024 edition, `cargo` as the only build tool.** No bundler, no
   wrapper runtime, no transpiler. `cargo build` produces the binary.
2. **The pure core has no async runtime.** `cli-core` depends on
   `cli-contracts` and `serde_json` only. `tokio` is a dependency of the
   **binary** crate, not of the core, and the core's functions are
   synchronous.
3. **`clap` with the derive feature is the only argv parser.** The
   generated `--help` is the help text — there is no hand-written help to
   drift.
4. **`thiserror` for the error types, `serde`/`serde_json` for the wire
   shapes.** No framework, no reflection, no code generation step.
5. **The workspace lint set is strict**: `unsafe_code = "forbid"`, clippy
   `pedantic` and `nursery` at warn, `-D warnings` in the gate. The
   targeted opt-outs in `Cargo.toml` are deliberate and few.
6. **The release profile is hardened**: `lto = "thin"`,
   `strip = "symbols"`, `panic = "abort"`, `codegen-units = 1`.

## Consequences

**Good**

- The startup budget is auditable: the `--version` path touches no
  filesystem, no environment and no reactor. A heavy import in that path is
  a measurable regression, not a style nit.
- The core's tests are hermetic by construction — there is no reactor to
  drive and no clock to freeze beyond the injected port.
- The binary ships as one file per target, with no runtime to install.
- The compiler enforces the layer wall; a reviewer cannot forget a rule.

**Bad**

- Async support means the core's signatures would need to change (or a
  `blocking` bridge would be needed) if a use case becomes genuinely
  concurrent. That is a real cost, paid later.
- `pedantic` + `nursery` at `-D warnings` means a toolchain bump can turn
  the gate red on a technicality. `clippy.toml` pins the MSRV the lints are
  evaluated against to damp this, but it does not eliminate it.
- `panic = "abort` removes unwinding: a panic cannot be caught by a
  `catch_unwind` in the binary. This is deliberate for a CLI (fail fast,
  smaller binary, no unwinding surface) but it forecloses per-command
  error recovery via unwinding.

## Alternatives considered

**Node + TypeScript** (the `cli` kit): faster iteration, a much larger
dependency tree, and a runtime to ship. Rejected for a tool that ships as a
single binary and must start in tens of milliseconds.

**A Rust web framework (axum) for the binary**: it brings the runtime into
the core and couples the CLI to an HTTP shape. Rejected; the RPC mode, when
it lands, gets its own crate rather than a framework in the core.

**`cargo-nextest` as the test runner**: faster, but the stated acceptance
is `cargo test --workspace` and the gate must match it exactly. nextest
stays optional.

## Rollback criteria

Revisit this ADR when one of these becomes true:

- a core use case becomes genuinely concurrent (many in-flight requests, or
  a streaming model) and the synchronous signature is a real blocker rather
  than an inconvenience;
- the measured startup budget is exceeded by something other than the
  application's own code;
- the clippy strictness costs more in gate churn than it saves in defects
  (measure it: count the toolchain-bump red builds over two quarters).
