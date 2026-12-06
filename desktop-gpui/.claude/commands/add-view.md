---
name: add-view
description: "Delegate to the add-view skill — add a GPUI view to the <app> desktop app (render tree, theme tokens, the UiStatus rendering for every state, accessibility and virtualization) without blocking the UI thread."
division: client
---

# /add-view

## Delegate

Delegate to the **add-view** skill. Activate when a change to `<app>` needs a
new rendered surface, rather than a change inside an existing view.
