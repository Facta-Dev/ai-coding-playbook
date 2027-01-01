# Rust CLI/TUI Template — Documentation

The handbook of the `<app>` Rust CLI/TUI template: **Rust 2024 edition,
cargo, clippy pedantic + nursery, a three-crate workspace and a `cargo`
gate**. It describes the kit as it is — one pure core over consumer-owned
ports, the crate wall, the versioned stream and exit-code contracts, and the
gates.

> 15 chapters · 2 ADRs.

## The one rule

**The process is an adapter.** `crates/cli/src/adapters/` is the only place
allowed to name the filesystem, the environment or the process streams;
`crates/cli-core/` is pure and `crates/cli/src/main.rs` only wires. See
[Hexagonal Layers & Crate Topology](03-hexagonal-layers-and-crate-topology.md)
and [Overview & Principles](00-overview-and-principles.md).

```text
crates/cli-contracts  <-  crates/cli-core  <-  crates/cli
   the versioned          the pure use        the binary:
   public surface         cases               adapters + router
```

## Start here

New to the kit? Read [00 — Overview & Principles](00-overview-and-principles.md),
then [01 — Platform Model](01-platform-model-and-execution-contexts.md) and
[03 — Layers & Crate Topology](03-hexagonal-layers-and-crate-topology.md).
Starting a project? Jump to [05 — Workspace Structure](05-workspace-structure.md)
and [13 — Playbooks](13-playbooks.md). Reviewing a change? Read
[07 — Output & Exit-Code Contract](07-output-and-exit-code-contract.md) and
[10 — Security & the Sanitizer](10-security-and-sanitizer.md).

## Chapters

| #  | Chapter                                                                | What it covers                                       |
| -- | ---------------------------------------------------------------------- | ---------------------------------------------------- |
| 00 | [Overview & Principles](00-overview-and-principles.md)                  | The one idea, the five principles, the chapter map    |
| 01 | [Platform Model & Execution Contexts](01-platform-model-and-execution-contexts.md) | TTY vs pipe, the modes, the trust boundary    |
| 02 | [Terminal Lifecycle](02-terminal-lifecycle.md)                         | Owning and restoring the terminal; the guard          |
| 03 | [Hexagonal Layers & Crate Topology](03-hexagonal-layers-and-crate-topology.md) | The three crates, the ports, the wall           |
| 04 | [Vertical Slicing](04-vertical-slicing.md)                             | One feature per slice, the rules                      |
| 05 | [Workspace Structure](05-workspace-structure.md)                       | The tree, instantiation, the lockfile policy         |
| 06 | [Command & Permission Surface](06-command-and-permission-surface.md)   | The taxonomy, the permissions, workspace trust        |
| 07 | [Output & Exit-Code Contract](07-output-and-exit-code-contract.md)     | The table, the envelope, the stream split             |
| 08 | [Config & State](08-config-and-state.md)                               | The precedence chain, the sources, the directories    |
| 09 | [Managed Enterprise Policy](09-managed-enterprise-policy.md)           | The fleet layer; what is and is not wired             |
| 10 | [Security & the Sanitizer](10-security-and-sanitizer.md)               | The threat model, the sanitizer, `unsafe`             |
| 11 | [Observability](11-observability.md)                                   | The channels, the correlation id, the redaction       |
| 12 | [Testing & CI](12-testing-and-ci.md)                                   | The tiers, the gates, the commands                    |
| 13 | [Playbooks](13-playbooks.md)                                           | The changes you make most, and the checklists         |
| 14 | [Glossary](14-glossary.md)                                             | Every term used in this set                           |

## Reference

| Document                                                                 | What it covers                                   |
| ------------------------------------------------------------------------ | ------------------------------------------------ |
| [ADR 0001 — Rust + cargo, no heavy runtime in the core](adr/0001-rust-cargo-no-heavy-runtime.md) | The stack, the trade-offs, the rollback criteria |
| [ADR 0002 — contracts / core / cli crate graph](adr/0002-contracts-core-cli-crate-graph.md) | Why the graph is the wall; why the names stay literal |

## The gates

| Command                          | What it proves                                                |
| -------------------------------- | ------------------------------------------------------------- |
| `make ci`                        | fmt, clippy `-D warnings`, check, tests, contract evals        |
| `cargo test --workspace`         | the unit, contract and architecture tests                     |
| `cargo test --manifest-path evals/Cargo.toml` | the `.claude` layer: agents, skills, commands, leaks, schema parity |
| `cargo build --release`          | lto=thin, strip=symbols, panic=abort                           |
| `cargo deny check advisories bans licenses` | the supply-chain policy                             |
| `bash scripts/verify-template.sh` | the template itself, renamed in a temp dir, gate by gate     |

## Where the code is

| Topic                | File                                                        |
| -------------------- | ----------------------------------------------------------- |
| The envelope         | [`crates/cli-contracts/src/envelope.rs`](../crates/cli-contracts/src/envelope.rs) |
| The exit-code table  | [`crates/cli-contracts/src/exit_codes.rs`](../crates/cli-contracts/src/exit_codes.rs) |
| The example use case | [`crates/cli-core/src/greet.rs`](../crates/cli-core/src/greet.rs) |
| The config resolver  | [`crates/cli-core/src/config.rs`](../crates/cli-core/src/config.rs) |
| The sanitizer        | [`crates/cli-core/src/sanitize.rs`](../crates/cli-core/src/sanitize.rs) |
| The mode router      | [`crates/cli/src/app/mod.rs`](../crates/cli/src/app/mod.rs) |
| The composition root | [`crates/cli/src/app/container.rs`](../crates/cli/src/app/container.rs) |
| The stdio adapter    | [`crates/cli/src/adapters/io.rs`](../crates/cli/src/adapters/io.rs) |
| The layer walls      | [`crates/cli/tests/architecture.rs`](../crates/cli/tests/architecture.rs) |
| The contract tests   | [`crates/cli/tests/cli_contract.rs`](../crates/cli/tests/cli_contract.rs) |
| The agent guide      | [`AGENTS.md`](../AGENTS.md)                                   |
