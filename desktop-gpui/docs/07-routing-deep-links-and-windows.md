# 07 — Routing, deep links and windows

The route grammar, the deep-link allowlist, and the window lifecycle.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §8.

## The route grammar

A route is a typed value, never a string that is parsed at the call site:

```text
/<shell>/<resource>/<id>/<action>?
```

- `shell` — `app`, `admin` or `partner`. The shell selects the **UX and
  the routing**. It never selects authorisation.
- `resource` — the kind of entity.
- `id` — the entity id, in the format the domain declares.
- `action` — the optional verb (`edit`, `archive`).

The route types live in `crates/contracts/src/routes.rs`, and the grammar
is `contracts/v1/routes.json`. The typed route and the schema must agree —
the parity test is where that is checked.

## The three shells

| Shell | Who | What it changes |
|-------|-----|-----------------|
| `app` | the ordinary user | the navigation tree and the default landing surface |
| `admin` | the administrator | the extra surfaces, the policy editor, the diagnostics |
| `partner` | the external partner | a reduced tree and a reduced permission set |

A user with the `admin` shell but without the permission sees the shell and
is refused the action — exactly as a user without the shell is. The shell
is never an authorisation.

## Deep links are untrusted input

A deep link is a **remote command from another process**. Another
application, a browser, a mail client and a chat message can all hand the
app a URI. The handler therefore validates strictly:

```text
1. parse the URI strictly            — no lenient fallback, no relative resolution
2. check the scheme against the allowlist
3. check the host against the allowlist
4. check the id format and the length
5. reject any control character
6. resolve to a route that exists and that the user may reach
```

The allowlist is `contracts/v1/routes.json`. The scheme and the host must
match what the packaging registers — the `Info.plist` URL scheme on macOS,
the registry entry on Windows, the `.desktop` file on Linux. A mismatch
means the deep link silently never fires, which is why the two are named
from the same string.

**A deep link never bypasses the permission check.** It resolves to a
route; the route's surface then renders `Forbidden` if the user may not
reach it.

## The single-instance lifecycle

1. The app takes the single-instance lock **before** opening a window.
2. A second launch finds the lock, forwards its arguments — the deep link
   — to the running instance over the local IPC channel, and exits.
3. The running instance validates the forwarded URI with the same strict
   parser and routes it.

The lock is an OS-level file lock, owned by `crates/services/src/fs_lock.rs`.
A stale lock from a crashed process must not block the app forever: the
lock carries the process id and the OS releases it when the process dies.

## The window lifecycle

- One main window, plus secondary windows for the flows that need them.
- The window bounds are persisted through the platform adapter, never
  directly to a file — the path semantics differ per OS and only the
  adapter knows them.
- The shell (app/admin/partner) selects the window layout, not the
  permissions.
- The secondary windows are owned by their feature, not by the main
  window: a secondary window that dies takes its own state with it.

## The router

`crates/gpui_app/src/router.rs` owns the route parsing, the shell
selection and the navigation. It:

- parses a typed route from a `gpui::Window` navigation event or from a
  deep-link URI,
- rejects anything the grammar does not cover,
- dispatches to the view-model that owns the surface.

It performs **no I/O**. The surface's view-model asks for the data it
needs; the router only decides where the user is.
