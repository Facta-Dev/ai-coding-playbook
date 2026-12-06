# `<app>` — Rust CLI/TUI template

A runnable Rust command-line template: the layered crates, the versioned
output contract, the config precedence resolver, the terminal sanitizer, the
`cargo` gate and the `.claude` agent/skill/command layer — one kit you
instantiate with a single script.

It implements [`PLAYBOOK_CLI_RUST.md`](PLAYBOOK_CLI_RUST.md) and merges the
client-kit machinery of [`../cli`](../cli) with the Rust machinery of
[`../rust`](../rust).

## Layout

```text
cli-rust/
  Cargo.toml              workspace root: members, lints, release profile
  rust-toolchain.toml     the pinned toolchain (single source of truth)
  rustfmt.toml            shared rustfmt config
  clippy.toml             clippy MSRV + disallowed methods
  deny.toml               cargo-deny policy (advisories, bans, licenses)
  justfile                the task runner (just ci)
  Makefile                the public gate surface (make ci / evals / verify)
  crates/
    cli-contracts/        the versioned public surface: envelope + exit codes
    cli-core/             the pure use cases: greet, config, sanitize
    cli/                  the binary: clap router, composition root, adapters
  evals/                  native contract tests for the .claude layer
  scripts/                the six shell gates + the runtime installer
  .claude/                agents, skills, commands, schemas, hooks
  docs/                   the 15-chapter handbook + the ADRs
```

## The dependency rule

```text
cli-contracts  <-  cli-core  <-  cli
```

`cli-contracts` depends inward on nothing. `cli-core` is pure: no
filesystem, no environment, no process, no terminal types — the use cases
take their world as ports and return data. `cli` owns the effects: the argv
parser, the stdio adapter, the config file sources and the platform paths.
The wall is asserted by `crates/cli/tests/architecture.rs`, not only by
review.

## Gates

```bash
make ci       # fmt + clippy (-D warnings) + check + tests + contract evals
make evals    # the offline .claude-layer contract tests
make verify   # a throwaway renamed copy in a temp dir, every gate run on it
```

The individual commands:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo test --manifest-path evals/Cargo.toml   # offline .claude contract tier

# evals/ is its own workspace, so the two commands above skip it. The gate
# names the package explicitly for fmt and clippy too.
cargo fmt --manifest-path evals/Cargo.toml -- --check
cargo clippy --manifest-path evals/Cargo.toml --all-targets -- -D warnings
cargo build --release                          # lto=thin, strip=symbols, panic=abort
cargo deny check advisories bans licenses
bash scripts/verify-template.sh                # exits 0 without mutating the tree
```

## How to instantiate

```bash
bash scripts/rename.sh <new-app-slug> <new-org-scope>
cargo build
make ci
```

`rename.sh` substitutes `<app>` / `<APP>` / `<scope>` across the text files
and rewrites the `[[bin]]` name in `crates/cli/Cargo.toml`.

**Crate names stay literal** (`cli`, `cli-core`, `cli-contracts`). Cargo
rejects `<` and `>` in a package name, so a placeholder-named workspace would
not even parse — the gates could never run on the template itself. If you
want product-prefixed crates, rename the directories and rewrite the
`members` / `[workspace.dependencies]` paths yourself.

## Out of scope in this slice

The template deliberately does **not** implement:

- **the interactive TUI** — the mode router names `InteractiveTui` and
  reports it as not wired; a real TUI means `ratatui` + `crossterm` and
  several more crates;
- **the `stream-json` mode** — NDJSON event streaming;
- **the SDK / HTTP transport** — the `ServeRpc` mode is named and not wired;
- **the updater and signing** — no artifact is signed in this kit;
- **the managed-policy reader** — the precedence resolver is implemented and
  the OS-policy source is not; `config list` says so rather than implying a
  policy that is not read.

Each is a documented boundary, not an oversight: the exit codes 130/143 and
the terminal-restore guarantee only hold once a TUI owns the terminal.

## Docs

- [`docs/README.md`](docs/README.md) — the handbook index
- [`docs/adr/0001-rust-cargo-no-heavy-runtime.md`](docs/adr/0001-rust-cargo-no-heavy-runtime.md)
- [`docs/adr/0002-contracts-core-cli-crate-graph.md`](docs/adr/0002-contracts-core-cli-crate-graph.md)
- [`MEMORY.md`](MEMORY.md) — the durable premises of this kit
