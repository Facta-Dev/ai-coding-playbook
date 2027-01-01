# 16 — Testing and CI

The test tiers, the two-tier gate, and the CI stages.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §17-§18.

## The test tiers

| Tier | Lives in | Needs | Runs in |
|-------|----------|-------|----------|
| **unit** | `crates/core/src/**` | nothing | the default gate |
| **contract** | `crates/contracts/`, `evals/tests/contracts.rs` | nothing | the default gate |
| **architecture** | `crates/contracts/tests/architecture.rs` | nothing | the default gate |
| **headless view-model** | `crates/viewmodels/tests/` | nothing | the default gate |
| **gpui harness** | `crates/ui_kit/tests/gpui_headless.rs` | the `ui` feature | the UI gate |
| **evals** | `evals/` | nothing | the default gate |
| **integration** | `crates/*/tests/` | the fakes | the default gate |
| **e2e** | `tests/<slice>/desktop-gpui/e2e/` | a display | the E2E job |
| **perf** | `tests/_platform/perf/` | a quiet machine | the perf job |

The first five tiers need **nothing** — no display, no GPU, no network, no
platform libraries. That is the point of the architecture: the portable
crates carry the behaviour, so most of the behaviour is testable
everywhere.

## The headless view-model tier

The `UiStatus` state machines live in `crates/viewmodels` with **no gpui
dependency**, so the whole presentation contract is covered in the default
gate.

Every view-model test covers **every** state — `Loading`, `Ready`, `Empty`,
`Forbidden`, `NotFound`, `Offline`, `Error` and `PolicyBlocked` — and every
transition between them. The three most often forgotten are `Empty`,
`Forbidden` and `PolicyBlocked`, and each is a user-facing blank screen
when missing.

## The gpui harness tier

The `#[gpui::test]` macro and the `TestAppContext` cover the behaviour
that is genuinely about gpui: the render tree, the focus order, the action
dispatch. The harness needs the `test-support` feature and runs with **no
display, no `WAYLAND_DISPLAY` and no GPU** — see
[ADR-0003](adr/0003-headless-ui-tests-over-real-windows.md).

## The two-tier gate

### The default gate (portable)

```bash
cargo fmt --all -- --check
cargo fmt --manifest-path evals/Cargo.toml -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --manifest-path evals/Cargo.toml --all-targets -- -D warnings
cargo check --workspace --all-targets
cargo test --workspace
cargo test --manifest-path evals/Cargo.toml
```

**It MUST NOT pass `--all-features`.** `--all-features` pulls gpui into
the graph, which needs the platform dev libraries and adds about seven
minutes to every run. A single stray flag in a justfile recipe or a CI
step silently re-breaks the headless gate. See
[ADR-0002](adr/0002-two-tier-gate-portable-default-ui-optional.md).

`scripts/ci-check.sh` is the single entry point, and the CI job calls it
by name.

### The UI gate (opt-in)

```bash
cargo build --workspace --features ui
cargo test --workspace --features ui
```

It needs the platform dev libraries and a GPU-capable machine.
`scripts/verify-ui.sh` checks the prerequisites and **skips with exit 0**
when they are absent, so it never blocks a headless runner. The UI CI job
passes `--require`, where a missing prerequisite is a failure.

## The CI stages

```text
fmt ─┐
clippy ─┤
check ─┤   the default gate — every push and PR, every OS
test ─┤
eval ─┘

ui        the GPUI tier — its own job, with the platform libraries
audit     cargo-deny and cargo-audit — the supply-chain gate
release   the three-OS matrix + the smoke binary
e2e       the E2E suite — needs a display
```

The `release` matrix builds the artifact for Linux, macOS and Windows and
runs the `smoke` binary on each. A binary that boots nowhere is a build
log, not a release.

## The lockfile and `--locked`

This kit **commits** `Cargo.lock` with four mandatory transitive pins, and
the CI build jobs therefore run `--locked`: a lockfile drift is a red
build, not a silent re-resolve. See
[ADR-0001](adr/0001-gpui-pinned-version-and-lockfile.md).

## The staged verification

`scripts/verify-template.sh` stages a throwaway copy of the template in a
temp dir, renames it with example values, and runs every gate on the
instantiated copy — the leak guard, the three `.claude` linters, the
instruction budget, a `bash -n` sweep, the cargo gates and the evals. It
never mutates the working tree.

The UI gate is **not** part of it: that gate needs the platform libraries
and a GPU, so it has its own script.

## The hermetic rule

Tests are hermetic: no real clock, no real network, no real keyring, no
real display, no real GPU. Each of those is a hand-written fake behind a
port. A test that reaches the real world is a test that fails on someone
else's machine.

## The vulnerability handling

`cargo audit` and `cargo deny` run on every commit. An advisory with no
fixed upgrade gets an entry in `deny.toml` **with the id and the reason**,
and the entry is removed the moment a fix ships. The CRA alignment is in
the playbook; the operational half is the release checklist.
