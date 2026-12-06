---
name: "add-view"
description: "Adds a GPUI view to the <app> desktop app - the render tree, the theme tokens, the UiStatus rendering for every state, the accessibility role and label, and the virtualized list - without blocking the UI thread."
division: client
---

# `<app>` add-view skill

> Reusable workflow for adding one rendered surface to `<app>`. An agent
> invokes this skill; the requester supplies the screen, the skill supplies
> the render skeleton, the state coverage and the accessibility contract.

## When to Activate

Activate this skill when the request is a new screen or a new widget in the
GPUI shell: a new list surface, a new detail pane, a new settings section, a
new modal.

Do NOT activate this skill when:

- The change adds a state or a command to an **existing** view-model - that
  is a change inside `crates/viewmodels/`, not a new view.
- The change is a bug fix in a render function (fix it in place, with a red
  test first).
- The request is only a new shared widget for the design system - use the
  widget vocabulary in `crates/ui_kit` instead.

## Core Principles

- **The view renders; the view-model decides.** The render function reads
  pre-computed state and applies the theme. It performs no I/O, no network
  call and no heavy sort (PLAYBOOK §21, anti-pattern 1).
- **Every state has a rendering.** The view handles all eight `UiStatus`
  states. `Empty`, `Forbidden` and `PolicyBlocked` are the ones most often
  forgotten, and each of them is a user-facing blank screen when missing.
- **The UI thread never blocks.** A render never awaits, never queries and
  never sorts an unbounded collection; the ordering is computed in the
  view-model or in a virtualized list.
- **The gpui 0.2.2 API shape is exact.** `Application::new().run(...)` is the
  entrypoint; `Render::render` takes THREE parameters in 0.2.2 -
  `fn render(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) ->
  impl IntoElement`; `div()` is `gpui::div()` and the traits come from
  `gpui::prelude::*`.
- **Tokens, not literals.** Colours, spacing, radii and typography come from
  the theme; a hard-coded value is a drift defect.
- **Accessibility is part of correctness.** Every control carries a role, a
  label and an action, and the whole surface is reachable by keyboard.

## Rules

- No I/O, no await and no unbounded sort inside `render`.
- Every one of the eight UiStatus states is rendered, or the view states
  explicitly which one cannot occur and why.
- A list over a large dataset is virtualized: a window of rows with a fixed
  known row height, not the whole collection.
- Key sequences bind to a registered typed action, never to a raw key-code
  branch in `render`.
- Colours and spacing come from the theme tokens; no literal hex or pixel
  value in a view.
- The view ships with a test: the headless `#[gpui::test]` harness under
  `--features ui`, or a view-model test when the behaviour is portable.
- No new third-party dependency without an ADR.

## Research References

| Claim | Source | Year | Link |
|-------|--------|------|------|
| The gpui primitives and the render signature | `PLAYBOOK_DESKTOP_GPUI.md` §4.1 | - | `PLAYBOOK_DESKTOP_GPUI.md` |
| The foreground-thread rule | `PLAYBOOK_DESKTOP_GPUI.md` §4.2 | - | `PLAYBOOK_DESKTOP_GPUI.md` |
| The UiStatus set and the shared status renderer | `PLAYBOOK_DESKTOP_GPUI.md` Appendix B | - | `crates/ui_kit/src/ui_status.rs` |
| The headless gpui test harness | ADR-0003 | - | `docs/adr/0003-headless-ui-tests-over-real-windows.md` |

## Output Format

```
View: <name> — path: crates/gpui_app/src/views/<name>_view.rs
Created:
  views/      <files> — <the render tree>
  widgets/    <files> — <any reusable widget>
States rendered: <the eight UiStatus values, and the one that cannot occur>
Tokens used: <the theme tokens the view reads>
Accessibility: role=<role> label=<label> keyboard=<the path>
Threads: <the render thread and every crossing>
Tests:
  <the test file and the states it covers>
Gates:
  cargo fmt --all -- --check → <result>
  cargo clippy --workspace --all-targets -- -D warnings → <result>
  cargo test --workspace --features ui → <result>
Open: <anything left>
```
