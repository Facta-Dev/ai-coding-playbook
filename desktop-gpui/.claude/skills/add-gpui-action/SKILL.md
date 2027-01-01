---
name: "add-gpui-action"
description: "Adds a typed GPUI action and its keybinding to the <app> desktop app - the action struct, the register_action call, the on_action handler, the keymap entry and the context menu item - so every command is reachable without a raw key-code branch."
division: client
---

# `<app>` add-gpui-action skill

> Reusable workflow for adding one typed action to `<app>`. An agent invokes
> this skill; the requester supplies the intent, the skill supplies the
> action, its registration, its handler and its keybindings.

## When to Activate

Activate this skill when the request is a new user-invokable command in the
GPUI shell: a new menu item, a new keyboard shortcut, a new context-menu
entry, a new route action.

Do NOT activate this skill when:

- The change is a business rule rather than a command - that belongs in the
  view-model, not in an action.
- The change is a bug fix in an existing handler (fix it in place).
- The request is only a new keybinding for an existing action - that is a
  one-line change in the keymap, not a new action.

## Core Principles

- **Every command is a typed action.** A keyboard shortcut, a menu item and a
  context-menu item all dispatch the SAME action. A raw key-code branch
  inside `render` is a BLOCK: it duplicates the command and drifts from the
  menu.
- **The action carries data.** The action struct holds the arguments the
  command needs (the selected row, the target id), so one action serves
  every trigger.
- **The handler lives in one place.** `on_action` dispatches to the
  view-model command; the action handler never performs the work itself.
- **The handler is on the UI thread and is quick.** It forwards to the
  view-model and returns; anything slow belongs on the tokio runtime.
- **Registration is explicit.** `register_action` is called once at app
  start-up, and the keymap entry names the action - not a key code.

## Rules

- No `ctx.on_key` / raw key-code comparison in a view; bind a keymap entry
  to the action instead.
- The action struct derives the traits gpui requires (`Action`, `Debug`,
  `Clone`, `PartialEq`) and holds only data that is cheap to clone.
- The action handler calls a view-model command; it does not query, does not
  await and does not sort.
- Every action that mutates state has a visible affordance (a menu item, a
  toolbar button, a context-menu entry) with the same name and the same
  keyboard shortcut.
- Every action is reachable by keyboard, and the shortcut does not collide
  with an existing binding.
- The action ships with a test: a dispatch test in the headless harness that
  asserts the command was invoked with the action's data.

## Research References

| Claim | Source | Year | Link |
|-------|--------|------|------|
| Typed actions and the keymap registration | `PLAYBOOK_DESKTOP_GPUI.md` §4.1 item 5 | - | `PLAYBOOK_DESKTOP_GPUI.md` |
| The foreground-thread rule the handler must respect | `PLAYBOOK_DESKTOP_GPUI.md` §4.2 | - | `PLAYBOOK_DESKTOP_GPUI.md` |
| The view-model command contract | `PLAYBOOK_DESKTOP_GPUI.md` §5.3 | - | `crates/viewmodels/src/` |
| The headless harness for the dispatch test | ADR-0003 | - | `docs/adr/0003-headless-ui-tests-over-real-windows.md` |

## Output Format

```
Action: <Name> — path: crates/gpui_app/src/actions.rs
  data:     <the fields the action carries>
  triggers: keyboard=<shortcut> | menu=<location> | context=<target>
  handler:  <the on_action arm and the view-model command it calls>
  view-model command: <the command and the states it can produce>
Threads:  <the handler thread and where the work happens>
Test:     <the dispatch test and what it asserts>
Gates:
  cargo fmt --all -- --check → <result>
  cargo clippy --workspace --all-targets -- -D warnings → <result>
  cargo test --workspace --features ui → <result>
Open:     <anything left>
```
