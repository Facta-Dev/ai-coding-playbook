# 03 — Hexagonal layers and MVVM

The layer rules, the crate graph, and the ViewModel contract.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §5.1-§5.3.

## The crate graph

```text
contracts  <-  core  <-  viewmodels  <-  services
                                      ^
                                      |
                                   platform

                       ui_kit  (GPUI widgets, `ui` feature)
                          ^
                          |
                       gpui_app  (the binary)
```

| Crate | Owns | Never imports |
|-------|------|----------------|
| `contracts` | the error taxonomy, the permission catalog, the route grammar and the deep-link parser, the realtime envelope, the policy model, the update manifest | any internal crate, gpui, HTTP, fs, OS crates |
| `core` | the typed ids, the session, the funnel and stage rules, the project invariants, the outbox, the domain events | gpui, HTTP, SQL, fs, env, process |
| `viewmodels` | the `UiStatus` state machines, the command dispatch, the view-model state | gpui, HTTP, SQL, fs, env, process |
| `services` | the SDK client, the OIDC flows, the keyring store, the SQLite store, the file lock, the realtime transports, the policy loader, the updater, the telemetry subscriber | gpui |
| `platform` | `PlatformPaths`, `PlatformShell`, `PlatformNotifications`, `PlatformTray` and the per-OS implementations | gpui |
| `ui_kit` | the design tokens, the theme, the shared status renderer, the virtual list, the modal primitives, the a11y helpers | — |
| `gpui_app` | the views, the typed actions, the router, the service wiring, the composition root | — |

## The layer rules

1. **The direction never reverses.** A dependency arrow points inward, from
   the effect toward the rule.
2. **The domain and the application know nothing about GPUI.** No `gpui`,
   no `wgpu`. The rule is asserted by
   `crates/contracts/tests/architecture.rs`, which parses the workspace
   manifests and the crate sources and fails on a forbidden import. A
   change that needs the wall relaxed is a design change, not a
   lint-ignore.
3. **The world arrives as ports.** A port is declared by its consumer — the
   view-model that needs it — and implemented by the adapter that can
   satisfy it. The port signature never grows an OS-specific parameter.
4. **The effect leaves through an adapter.** A use case that writes a file,
   opens a socket or reads a clock directly is a layer violation.
5. **`#[cfg(target_os)]` is confined to `crates/platform`** and the
   packaging and CI scripts.

## The MVVM contract

### The ViewModel

A view-model holds:

- **typed state** — the domain shapes, never a widget,
- **a state** — one of the eight `UiStatus` values,
- **commands** — the explicit set of things the user can do.

A view-model never:

- renders,
- calls HTTP, SQL or the OS directly,
- owns a widget, a cursor or a keymap,
- sorts a large collection during a frame.

### The View

A view renders pre-computed state and dispatches typed actions. The
render function is **pure**: it reads the state, applies the theme, and
returns an element tree. It performs no I/O, no await and no heavy sort.

### The UiStatus contract

`crates/ui_kit/src/ui_status.rs` carries the enum, and it is
**portable** — no gpui import — precisely so the default gate can test it.

| State | Meaning | Retryable |
|-------|---------|-----------|
| `Loading` | a request is in flight and there is nothing to show | no |
| `Ready` | the request succeeded and there is data | no |
| `Empty` | the request succeeded and there is no data | no |
| `Forbidden` | the user lacks the permission | no |
| `NotFound` | the entity does not exist | no |
| `Offline` | the client is offline and the cache is stale | **yes** |
| `Error` | the request failed | **yes** |
| `PolicyBlocked` | a managed policy forbids the action | no |

Three distinctions matter and are easy to lose:

- **`Empty` is not `Error`.** An empty list is a first-class outcome with
  its own rendering and its own copy.
- **`Forbidden` is not `PolicyBlocked`.** The first is the user's
  permission; the second is the operator's policy. The user needs to know
  whether to ask for access or to ask the administrator.
- **`Offline` and `Error` are the only retryable states.** A forbidden
  surface does not grow a retry button.

### Every state is rendered

A surface that handles only `Ready` and `Error` is a **BLOCK**. Each of
the eight states needs a rendering, an accessibility announcement and a
defined behaviour. The `Empty`, `Forbidden` and `PolicyBlocked` states are
the three most often forgotten, and each is a user-facing blank screen when
missing.

## The feature gate

The `ui` feature lives on `ui_kit` and is forwarded by `gpui_app`. The
default graph contains no gpui at all, so the default gate runs on a
headless box — see
[ADR-0002](adr/0002-two-tier-gate-portable-default-ui-optional.md).
