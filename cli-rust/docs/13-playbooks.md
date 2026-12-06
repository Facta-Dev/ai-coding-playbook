# 13 — Playbooks

The changes you will make most, and the playbook each one follows. The
playbook is the contract; the code is the implementation. When they
disagree, the running gate is the truth and the playbook is the bug.

## The stack playbook

[`PLAYBOOK_CLI_RUST.md`](../PLAYBOOK_CLI_RUST.md) is the stack contract for
this kit, with its `_PART2` and `_PART3` companions. It covers the core
invariants, the decisions (D1-D15), the execution modes, the command
taxonomy, the layers and the vertical slices, the streams and the exit
codes, the OS matrix, the config precedence, the threat model, the
performance budgets, the distribution, the test pyramid, and Appendices A-J.

The shared contracts ship alongside it:

| Playbook | Covers |
| --- | --- |
| [`PLAYBOOK_BACKEND.md`](../PLAYBOOK_BACKEND.md) | the language-agnostic backend contract: slices, realtime, idempotency |
| [`PLAYBOOK_SECURITY.md`](../PLAYBOOK_SECURITY.md) | the shared security contract |
| [`PLAYBOOK_TESTS.md`](../PLAYBOOK_TESTS.md) | the test tiers and the gate surface |
| [`PLAYBOOK_URLS.md`](../PLAYBOOK_URLS.md) | the canonical source URLs |
| [`PLAYBOOK_AUDIT.md`](../PLAYBOOK_AUDIT.md) | the audit checklist |
| [`PLAYBOOK_CLAUDE_CODE.md`](../PLAYBOOK_CLAUDE_CODE.md) | the `.claude` layer conventions |

## The routing rule

`.claude/rules/playbooks.md` is a **path-scoped** rule: it loads when a file
under `crates/**` is touched and points at the local playbook copies. It
never `@`-imports a playbook — the always-on instruction set stays inside
the harness budget, and `scripts/instruction-budget.sh` enforces it.

## The common changes

| You are adding… | Read first | Then |
| --- | --- | --- |
| a new subcommand | `PLAYBOOK_CLI_RUST.md` §2.2 and §4 | the `add-command` skill |
| a new exit code or an output shape | §4.3 and §4.4 | the `exit-code-contract` skill |
| a new configuration key | §8.1 | the config resolver + `adapters/config.rs` |
| a new OS-specific behaviour | §6.1 | `adapters/paths.rs` — nowhere else |
| a new dependency | §1 (the crate ecosystem) | `cargo deny` must stay green |
| a new agent or skill | `PLAYBOOK_CLAUDE_CODE.md` | `scripts/lint-agents.sh` / `lint-skills.sh` |
| a release | §12.1 and §15.1 | the `packaging` and `release-prep` skills |

## The skills

Each skill in `.claude/skills/` has a 1:1 slash command in
`.claude/commands/` of the same slug. The name of a command **must** equal
the slug of the skill it delegates to; `scripts/lint-commands.sh` and the
evals tree sweep both enforce it.

The skills that map most directly onto this kit:

- `add-command` — scaffold a subcommand with its contract and its tests;
- `exit-code-contract` — change an exit code or an output shape safely;
- `packaging` — build, sign and ship the artifact;
- `pty-tests` — write the pseudo-terminal e2e tests;
- `unsafe-guard` — the `unsafe_code = "forbid"` soundness review;
- `tdd` — the red-green-refactor loop.

## The checklists

**Before landing a change**

```text
[ ] cargo fmt --all -- --check
[ ] cargo clippy --workspace --all-targets --all-features -- -D warnings
[ ] cargo test --workspace
[ ] cargo test --manifest-path evals/Cargo.toml
[ ] stdout carries data only; stderr carries diagnostics
[ ] no prompt when stdout is not a TTY
[ ] untrusted text sanitized before it renders
[ ] a changed exit code bumps the envelope version and the golden fixture
[ ] the layer wall still holds (architecture test green)
```

**Before a release**

```text
[ ] the full matrix is green on Linux, macOS and Windows
[ ] the release artifact starts on every target (smoke binary)
[ ] the artifact is signed and the update manifest is monotonic
[ ] the changelog entry and the version bump are in the same change
[ ] the rollback path exists and is tested
```
