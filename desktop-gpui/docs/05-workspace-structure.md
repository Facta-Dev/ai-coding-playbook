# 05 — Workspace structure

The crate and directory layout of the kit.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` PART2 §6.

## The tree

```text
.
├── Cargo.toml                    the workspace root: members, lints, the
│                                 release profile, the pinned gpui entry
├── Cargo.lock                    COMMITTED, with the four mandatory pins
│                                 (ADR-0001)
├── rust-toolchain.toml           the pinned toolchain and its components
├── rustfmt.toml                  the shared rustfmt config
├── clippy.toml                   the clippy MSRV and the disallowed methods
├── deny.toml                     the cargo-deny policy
├── justfile                      the task runner: `just ci`
├── Makefile                      the public gate surface
├── contracts/
│   ├── v1/                       the versioned wire schemas
│   └── fixtures/                 the shared JSON fixtures
├── crates/
│   ├── contracts/                the versioned public surface
│   ├── core/                     the pure domain layer
│   ├── viewmodels/               the headless view-model layer
│   ├── services/                 the outbound adapters
│   ├── platform/                 the OS adapters behind common traits
│   ├── ui_kit/                   the shared GPUI widgets and tokens
│   └── gpui_app/                 the binary
├── evals/                        the offline .claude-layer contract tests
│   ├── src/lib.rs                the pure-std frontmatter validator
│   ├── tests/                    the contract, tree and parity tests
│   ├── fixtures/                 the frozen valid/invalid fixture pairs
│   └── run-live.sh               the live tier (opt-in)
├── scripts/                      the shell gates and the release scripts
│   ├── ci-check.sh               the default gate as one entry point
│   ├── verify-template.sh        the staged renamed copy + every gate
│   ├── verify-ui.sh              the opt-in UI gate
│   ├── install-system-deps.sh    the platform packages the ui feature needs
│   ├── build-target.sh           the per-target release build
│   ├── sign-artifacts.sh         the per-OS signing and notarization
│   ├── make-update-manifest.sh   the signed update manifest
│   ├── run-e2e.sh                the E2E suite
│   ├── rename.sh                 the placeholder substitution
│   ├── leak-guard.sh             the placeholder and the secret scan
│   ├── lint-agents.sh            the three .claude linters
│   ├── lint-skills.sh
│   ├── lint-commands.sh
│   ├── instruction-budget.sh     the always-on instruction budget
│   ├── install-claude-runtime.sh the runtime installer
│   └── hooks/                    the Claude Code hooks
├── packaging/                    the per-OS installer definitions
├── tests/                        the multi-layer test tree
├── docs/                         this handbook and the ADRs
└── .claude/                      the agents, skills, commands and schemas
```

## The workspace root

```toml
[workspace]
resolver = "3"
members = [
    "crates/contracts",
    "crates/core",
    "crates/viewmodels",
    "crates/services",
    "crates/platform",
    "crates/ui_kit",
    "crates/gpui_app",
]
```

The `[workspace.lints]` table is inherited by every member through
`[lints] workspace = true`. The release profile is `lto = "thin"`,
`strip = "symbols"` and `codegen-units = 1`.

## The gpui entry

```toml
[workspace.dependencies]
gpui = { version = "=0.2.2", default-features = false,
         features = ["font-kit", "wayland", "test-support"] }
```

**Non-optional, and that is deliberate.** Cargo rejects an optional
workspace dependency:

```text
error: gpui is optional, but workspace dependencies cannot be optional
```

The `optional = true` lives in the member — `crates/ui_kit/Cargo.toml` —
and that is what actually keeps gpui out of the default feature graph.

## The crate names are literal

`contracts`, `core`, `viewmodels`, `services`, `platform`, `ui_kit`,
`gpui_app`. Cargo rejects `<` and `>` in a package name, so a
placeholder-named workspace would not even parse — the gates could never
run on the template itself. The product token stays a `rename.sh` text
substitution plus one `[[bin]]` name rewrite.

## The two workspace boundaries

**`evals/` is its own workspace.** An empty `[workspace]` table at the
bottom of `evals/Cargo.toml` marks it as its own root, so cargo does not
absorb it into the parent. That is why the gate names it explicitly:

```bash
cargo fmt --manifest-path evals/Cargo.toml -- --check
cargo clippy --manifest-path evals/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path evals/Cargo.toml
```

Without those three lines, the evals source is never formatted or linted
and drifts from the kit's own config.

**`contracts/` is not a crate.** It is the wire schemas, consumed by the
server and by any sibling client. The Rust types in `crates/contracts` are
derived from or validated against it — they are not written independently
and hoped to agree.

## The test tree

`tests/_platform/` holds the cross-cutting assertions — the crate wall, the
contract validation, the realtime, storage, policy, updater and security
suites, and the perf benchmarks. The per-slice tree mirrors the app's
slices, with the `unit`, `integration`, `contract` and `e2e` tiers inside
each.

## The docs tree

`docs/` is the handbook and the ADRs. `docs/adr/` holds the decisions that
are expensive to reverse. The playbooks at the kit root are the contract;
the handbook is the working reference next to the code.
