# MEMORY.md — the durable premises of the `<app>` Rust CLI kit

Read this before changing anything here. It records the decisions that are
expensive to rediscover.

## The crate graph

```text
cli-contracts  <-  cli-core  <-  cli
```

`cli-contracts` depends inward on nothing — no internal crate, no terminal,
no filesystem, no clock. `cli-core` depends on `cli-contracts` only, and is
pure: no filesystem, no environment, no process, no terminal types. `cli`
depends on both and owns every effect.

**Crate names are literal** (`cli`, `cli-core`, `cli-contracts`). Cargo
rejects `<` and `>` in a package name, so a placeholder-named workspace does
not parse and the gates can never run on the template itself. The product
token stays a `rename.sh` text substitution plus one `[[bin]]` name rewrite.
No crate directory is renamed.

## The envelope and the exit-code table are contracts

`--json` output is always one versioned envelope:
`{v, ok, data}` or `{v, ok, error{code, message, requiredPermission?,
correlationId}}`. `v` is 1.

The exit-code table: `0` ok, `1` general, `2` usage, `3` auth, `4`
forbidden, `5` not found, `6` conflict, `7` validation, `8` rate limited, `9`
network, `10` server, `11` upgrade required, `130` SIGINT, `143` SIGTERM.

A change to either is a **breaking** change: bump the envelope version,
regenerate the golden fixture and update the consumers in the same change.
The contract is enforced by `crates/cli/tests/cli_contract.rs` and the
`exit-code-contract` skill.

## The sanitizer rule

Untrusted text — server content, file content, filenames, model output — is
passed through `cli_core::sanitize::sanitize` before it reaches the
terminal. It strips CSI / OSC / DCS / APC / PM / SOS sequences, every other
`ESC` escape, the C0 controls (except newline and tab) and the C1 controls.
Only renderer-generated sequences may reach a terminal.

## The config precedence

Strongest first:

```text
managed policy (locks keys) > CLI flags > environment > project local
  > project > user > defaults
```

The resolver is pure: it takes already-loaded layers and returns the
effective settings with their provenance and the `locked_by_policy` flag. The
**managed-policy reader is not wired** in this slice — the OS-policy
locations are listed for `doctor`, but nothing reads them, and `config list`
says so rather than implying a policy that is not read.

## The stream split

stdout carries **data only**. stderr carries **diagnostics**. A command that
writes UI chrome to stdout corrupts the pipeline. A command that prompts
when stdout is not a TTY hangs the pipeline — the rule is promptless
degradation, never a hang.

## Test tiers

- **unit** — pure code in `cli-core`: the greeting, the precedence resolver,
  the sanitizer.
- **contract** — the envelope, the exit codes, the `--json` shapes, in
  `crates/cli/tests/cli_contract.rs`.
- **architecture** — the crate wall, in
  `crates/cli/tests/architecture.rs`.
- **evals** — the `.claude` layer: the fixture contract tests, the tree-wide
  sweep and the schema-parity test, in `evals/`. Zero dependencies, offline.

The schema docs in `.claude/schemas/` are the source of truth for the
`.claude` file format. The bash linters parse them at runtime; the Rust
evals mirror them as static lists and `evals/tests/schema_parity.rs`
asserts the mirror matches — a schema list changed without the mirror
fails the gate instead of drifting.

## The gates

`make ci` = fmt-check + clippy `-D warnings` + check + `cargo test
--workspace` + the offline contract evals. `make verify` stages a throwaway
renamed copy in a temp dir and runs every gate on it without touching the
working tree.

The gate uses plain `cargo test`, **not** `cargo nextest`, so it matches the
stated acceptance commands exactly.

## Lockfile policy

No `Cargo.lock` is committed. After `rename.sh`, run `cargo build` and commit
the lockfile to your **product** repo for reproducible CI — never inside the
skeleton.

## Out of scope in this slice

The interactive TUI, the `stream-json` mode, the SDK / HTTP transport, the
updater and signing, and the managed-policy reader. The mode router names
`InteractiveTui` and `ServeRpc` and reports them as not wired, so the
boundary is explicit instead of implied.
