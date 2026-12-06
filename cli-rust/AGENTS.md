# AGENTS.md — agent instructions for the `<app>` Rust CLI kit

## Language

All code, identifiers, comments, docstrings, tests, specs and documentation
are in English. Non-English text appears only in user-facing localization.

## The gate

`make ci` must be green before anything lands. It runs `cargo fmt --all -- --
check`, `cargo clippy --workspace --all-targets --all-features -- -D
warnings`, `cargo check`, `cargo test --workspace` and the offline contract
evals. A change that leaves the gate red is not done.

`evals/` is its own workspace, so the workspace-wide commands skip it. The
gate names the package explicitly for `fmt` and `clippy` too — a change
under `evals/` that is not formatted and linted is not done either.

`make verify` stages a throwaway renamed copy in a temp dir and runs every
gate on it. It never mutates the working tree.

## Layers

```text
cli-contracts  <-  cli-core  <-  cli
```

- `cli-contracts` — the versioned public surface: the JSON envelope and the
  exit-code table. It depends inward on nothing.
- `cli-core` — the pure use cases. **No filesystem, no environment, no
  process, no terminal types.** The world arrives as ports; the result
  leaves as data.
- `cli` — the binary: the argv parser, the mode router, the composition
  root and the adapters (stdio, config sources, platform paths).

The direction never reverses. `crates/cli/tests/architecture.rs` asserts the
wall; a change that needs the wall relaxed is a design change, not a
lint-ignore.

## Hard rules

- **No `unsafe`.** The workspace sets `unsafe_code = "forbid"`. An `unsafe`
  block, an `extern "C"` boundary or a relaxation of the lint is a BLOCK.
- **stdout is data, stderr is diagnostics.** A command writes its result to
  stdout and its warnings to stderr. UI chrome on stdout corrupts the data
  stream every script consumes.
- **Never prompt when stdout is not a TTY.** A pipe has no human at the
  other end; a prompt there is a hang.
- **Sanitize untrusted text before it reaches the terminal.** Every byte
  from a server, a file, a filename or a model goes through
  `cli_core::sanitize::sanitize` first.
- **The exit-code table is a contract.** Changing the meaning of a code is a
  breaking change: bump the envelope version, regenerate the golden fixture
  and update the consumers in the same change.
- **Secrets never land in a config file, a log, an argv or a transcript.**
  The token lives in the OS keystore or the environment.

## Style

- The smallest correct structure wins. A new crate, a new port or a new
  abstraction needs a stated reason the existing seam cannot carry.
- The core returns data; the adapter owns the effect. A use case that
  writes to a stream, reads a file or reads a clock directly is a layer
  violation.
- Comments explain **why**, not what. A `ponytail:` comment marks a
  deliberate simplification and names the upgrade path.
- Tests are hermetic: no real terminal, no network, no real clock that is
  not injected.
