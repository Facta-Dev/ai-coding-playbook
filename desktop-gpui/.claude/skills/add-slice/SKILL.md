---
name: "add-slice"
description: "Scaffolds a new vertical slice in the <app> GPUI desktop tree - contracts, core, view-model, view, adapters and tests - with the UiStatus state machine, the thread split and the feature gate that keep the headless default gate green."
division: core
---

# `<app>` add-slice skill

> Reusable workflow for adding one vertical slice to `<app>`. An agent invokes
> this skill; the requester supplies the feature, the skill supplies the
> scaffolding, the layer discipline and the gate ladder.

## When to Activate

Activate this skill when the request is a new feature that owns its own
domain - a new kind of entity, screen or workflow that will grow: a new
"projects" slice, a new "settings" slice, a new billing slice.

Do NOT activate this skill when:

- The change adds a field, a rule or a widget to an **existing** slice - that
  is a change inside `crates/viewmodels/src/<slice>_vm.rs`, not a new slice.
- The change is a bug fix (fix it in place, with a red test first).
- The request only adds a GPUI widget or a typed action - use the dedicated
  skills for those; this skill may consume them.

## Core Principles

- **Vertical, not horizontal.** A slice owns one feature end to end: the
  shared shape, the domain rules, the view-model, the view and the adapters.
  Nothing about the feature is scattered across another slice.
- **The view-model is headless.** The state machine lives in
  `crates/viewmodels/src/<slice>_vm.rs` with NO gpui dependency, so the
  default gate proves the presentation contract with no display and no GPU.
  The GPUI view in `crates/gpui_app/src/views/` reads that state and owns no
  business rule.
- **Every state is named.** The slice declares which of `Loading`, `Ready`,
  `Empty`, `Forbidden`, `NotFound`, `Offline`, `Error` and `PolicyBlocked` it
  can be in, and the transitions between them. A state the slice cannot
  express is a state the user will see as a blank screen.
- **Ports are consumer-defined.** The interface a view-model needs lives
  beside the view-model; the adapter that satisfies it lives in
  `crates/services/` or `crates/platform/` and may depend on the SDK, the
  keyring or the OS.
- **Layer walls are enforced, not promised.** `contracts`, `core` and
  `viewmodels` never import gpui, HTTP, SQL, the keyring, `std::fs`,
  `std::env` or `std::process`; the architecture test in
  `crates/contracts/tests/architecture.rs` must stay honest.
- **The feature gate is not touched.** The default gate must keep building
  with NO gpui in the dependency graph; a slice that needs the GPUI widgets
  is verified under `--features ui` and never in the default recipes.

## Rules

- No fabricated paths: every file created must be listed with its real path,
  and every existing path referenced must exist in the tree.
- The view-model reaches the world only through ports it declares; the
  adapter implements them and lives in `crates/services/`.
- No gpui, no HTTP, no SQL and no OS call enters the domain, the core or the
  view-model layers.
- The slice ships with at least one test per layer: a domain test, a
  headless view-model test covering every UiStatus state, and a
  architecture-test update if the slice introduces a new rule.
- No new third-party dependency without an ADR.
- No step is "done" until `make ci` is green; run it and report the real
  output.

## Research References

| Claim | Source | Year | Link |
|-------|--------|------|------|
| The layer rules and the crate graph | `PLAYBOOK_DESKTOP_GPUI.md` §5 | - | `PLAYBOOK_DESKTOP_GPUI.md` |
| The ViewModel contract and the UiStatus set | `PLAYBOOK_DESKTOP_GPUI.md` §5.3, Appendix B | - | `crates/ui_kit/src/ui_status.rs` |
| The vertical slicing rules | `PLAYBOOK_DESKTOP_GPUI.md` §5.4 | - | `PLAYBOOK_DESKTOP_GPUI.md` |
| The two-tier gate and the `ui` feature | ADR-0002 | - | `docs/adr/0002-two-tier-gate-portable-default-ui-optional.md` |

## Output Format

```
Slice: <name> — path: crates/viewmodels/src/<name>_vm.rs
Created:
  contracts/  <files> — <the shared shapes>
  core/       <files> — <the domain rules>
  viewmodels/ <files> — <the state machine and the commands>
  views/      <files> — <the GPUI views>
  services/   <files> — <the port implementations>
  tests/      <files> — <cases>
States: Loading|Ready|Empty|Forbidden|NotFound|Offline|Error|PolicyBlocked
Threads: <each hop and the thread it runs on>
Gates:
  cargo fmt --all -- --check → <result>
  cargo clippy --workspace --all-targets -- -D warnings → <result>
  cargo test --workspace → <result>
  cargo test --manifest-path evals/Cargo.toml → <result>
Open: <anything left for the next slice>
```
