# 04 — Vertical Slicing

A feature is a **vertical** slice: it runs from the command line down to the
output, and every layer of it lives together. A horizontal slice — "all the
handlers here, all the domain there" — makes every change a merge conflict.

## The shape of a slice

For a feature `<slice>` in this kit the shape is:

```text
crates/cli-core/src/<slice>.rs   the pure rules and the use case
crates/cli/src/app/...           the argv handler (thin)
crates/cli/src/adapters/...      the outbound effects
crates/cli/tests/...             the tiered tests
```

The `greet` slice is the worked example:

| Layer | File | What it holds |
| --- | --- | --- |
| core | `crates/cli-core/src/greet.rs` | the trimming rule, the validation rule, the clock port |
| contract | `crates/cli-contracts/src/envelope.rs` | the versioned result shape |
| adapter | `crates/cli/src/app/container.rs` | the argv handler and the stdout write |
| test | `crates/cli-core/src/greet.rs` (unit) + `crates/cli/tests/cli_contract.rs` (contract) | the two obligations |

## The rules

- **A slice never imports another slice.** A shape shared by two slices moves
  down into `cli-contracts` (a shared DTO) or into `cli-core` (a shared
  rule), never sideways.
- **The handler is thin.** It parses flags and shapes the output. A handler
  that carries business logic is a REVISE.
- **The contract comes first.** The envelope shape and the exit-code mapping
  land before the handler that emits them.
- **Every slice ships two tests** — a contract test and a golden-output
  test. A command that parses correctly but formats wrong breaks every
  script that consumes it, and only the golden test catches that.
- **A new crate needs an ADR.** The three crates are the graph; a fourth
  means the wall moved.

## Slicing an agentic feature

When a feature calls a model, runs a tool or writes a file, the extra
seams are still ports on the core:

```text
ModelPort        streaming deltas, tool requests, usage
ToolRegistry     typed tools, each with a required permission
PermissionEngine modes and pattern rules; an explicit deny wins
SessionStore     append-only JSONL in the state dir
```

The TUI, print mode and the (future) RPC server are three consumers of the
same use case — never three implementations of it.

## What "vertical" buys you

One boundary crossed per change keeps the tests fast, the commits
bisectable, the startup budget auditable, and the review small. A change
that crosses three layers at once is three changes.
