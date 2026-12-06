# 12 — Testing & CI

The tiers, the gates and the commands.

## The tiers

| Tier | What it proves | Where |
| --- | --- | --- |
| **unit** | the pure rules — the greeting, the precedence resolver, the sanitizer | `crates/cli-core/src/*.rs` (`#[cfg(test)]` modules) |
| **contract** | the envelope, the exit codes, the `--json` shapes | `crates/cli/tests/cli_contract.rs` |
| **architecture** | the crate wall | `crates/cli/tests/architecture.rs` |
| **evals** | the `.claude` layer — the agents, the skills, the commands, the placeholder leaks | `evals/` |
| **schema parity** | the evals validator and the schema docs agree | `evals/tests/schema_parity.rs` |

A fifth tier, **PTY / e2e**, spawns the compiled binary in a pseudo-terminal
and asserts the screen content. It is documented and the `pty-tests` skill
writes it; it is not part of the first slice, because there is no TUI to
drive yet.

## Hermeticity

Every test is hermetic: no real terminal, no network, no real keystore, no
clock that is not injected. The clock is a port, so `greet` is tested with a
frozen one. The IO is a trait, so a test writes into a `MemoryIo`.

## The commands

```bash
cargo fmt --all -- --check
cargo fmt --manifest-path evals/Cargo.toml -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo clippy --manifest-path evals/Cargo.toml --all-targets -- -D warnings
cargo check --workspace --all-targets --all-features
cargo test --workspace
cargo test --manifest-path evals/Cargo.toml
cargo build --release
cargo deny check advisories bans licenses
```

The gate uses plain `cargo test`, **not** `cargo nextest` — the stated
acceptance commands are `cargo test --workspace`, and the gate must match
them exactly. nextest is faster and stays optional.

## `make ci` and `make verify`

`make ci` runs the whole chain through `just`.

`make verify` is the template's own self-test: it stages a throwaway
**renamed** copy of the kit in a temp dir, runs `rename.sh` on it, and then
runs every gate on the copy — the leak guard, the three `.claude` linters,
the instruction budget, `bash -n` over the shell scripts, `cargo fmt`,
`cargo clippy`, `cargo test` and the contract evals. It prints one
PASS/FAIL per stage and **never mutates the working tree**.

That is why the template ships with literal placeholders: the gates can only
run against an instantiated copy, and `verify` is what instantiates one.

## The CI lanes

| Lane | What it runs |
| --- | --- |
| `fmt` | `cargo fmt --all -- --check`, then the same for the evals package |
| `clippy` | clippy with `-D warnings` for the workspace and the evals package, then `cargo check` |
| `test` | `cargo test --workspace` |
| `audit` | `cargo deny` + `cargo audit` |
| `eval` | the offline contract evals |
| `release` | the three-OS matrix: build `--release` per target, then run the `smoke` binary |

`evals/` is its own workspace (an empty `[workspace]` table keeps cargo from
absorbing it into the template's workspace), so every workspace-wide command
skips it. The `fmt`, `clippy` and `eval` lanes therefore name the package
explicitly — without that, the evals source is never formatted or linted by
the gate and drifts from the kit's own `rustfmt.toml` and lint config.

The `release` lane is the one that proves the artifact **starts**. A binary
that compiles but boots nowhere is a build log, not a release.

`evals-live.yml` is separate, `workflow_dispatch`-only, and fail-closed: a
repository without `ANTHROPIC_API_KEY` gets a clean skip, never a failure.

## The lockfile and reproducibility

The skeleton ships no `Cargo.lock`, so CI runs without `--locked` and cargo
generates one. After `rename.sh`, commit the lockfile to your **product**
repo and add `--locked` to the build and clippy steps.

## Writing a test

1. pick the tier that matches what it proves;
2. write the failing test first and watch it fail **for the right reason**;
3. implement the minimum;
4. re-run the whole gate, not only the test.
