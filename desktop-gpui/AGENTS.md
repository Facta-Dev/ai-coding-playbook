# AGENTS.md — agent instructions for the `<app>` GPUI desktop kit

## Language

All code, identifiers, comments, docstrings, tests, specs and documentation
are in English. Non-English text appears only in user-facing localization.

## The gate

`make ci` must be green before anything lands. It runs `cargo fmt --all -- --
check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo
check --workspace --all-targets`, `cargo test --workspace` and the offline
contract evals. A change that leaves the gate red is not done.

`evals/` is its own workspace, so the workspace-wide commands skip it. The
gate names the package explicitly for `fmt` and `clippy` too — a change under
`evals/` that is not formatted and linted is not done either.

`make verify` stages a throwaway renamed copy in a temp dir and runs every
gate on it. It never mutates the working tree.

**The default gate MUST NOT pass `--all-features`.** `--all-features` pulls
`gpui` into the dependency graph, which needs the platform dev libraries and
adds about seven minutes to every run. The `ui` feature lives in its own
recipes (`just ui-build`, `just ui-test`) and its own CI job.

## Layers

```text
contracts  <-  core  <-  viewmodels  <-  services
                                      ^
                                      |
                                   platform
                                 (OS adapters)

                       ui_kit  (GPUI widgets, `ui` feature)
                          ^
                          |
                       gpui_app  (the binary)
```

- `contracts` — the versioned public surface: the error taxonomy, the
  permission catalog, the route grammar and the deep-link parser, the
  realtime envelope, the policy model, the update manifest. It depends
  inward on nothing.
- `core` — the pure domain layer. **No gpui, no HTTP, no SQL, no OS crate,
  no filesystem, no environment, no process.** The world arrives as ports;
  the result leaves as data.
- `viewmodels` — the headless presentation layer: the `UiStatus` state
  machines and the command dispatch, with **no gpui dependency**. This is
  what makes the default gate meaningful on a headless box.
- `services` — the outbound adapters: the SDK client, the OIDC flows, the
  OS keyring, the SQLite store, the file lock, the realtime transports, the
  policy loader, the updater and the telemetry subscriber. **Never on
  gpui.**
- `platform` — the OS adapters behind common traits. `#[cfg(target_os)]`
  lives here and in the packaging scripts, nowhere else.
- `ui_kit` — the shared GPUI widgets and design tokens. `gpui` is an
  optional dependency behind the non-default `ui` feature.
- `gpui_app` — the binary: the views, the typed actions, the router, the
  service wiring and the composition root.

The direction never reverses. The architecture test asserts the wall; a
change that needs the wall relaxed is a design change, not a lint-ignore.

## The gpui pin chain

`gpui = "=0.2.2"` — an EXACT pin. gpui is pre-1.0 and its API breaks
between releases (PLAYBOOK §1.1 item 1).

The workspace entry for `gpui` is **non-optional** because cargo rejects an
optional workspace dependency. The `optional = true` lives in the member
crate (`crates/ui_kit/Cargo.toml`), which is what actually keeps gpui out of
the default feature graph.

The committed `Cargo.lock` carries four mandatory transitive pins:

```text
libc        0.2.189
mio         1.1.0
tokio       1.44.0
tokio-util  0.7.15
```

**Why:** `xattr` 0.2.3 (a transitive dependency of `gpui_http_client` →
`zed-async-tar`) references `libc::ENOATTR`. libc 0.2.189 still defines it;
libc 0.2.190 removed it from the Linux targets, so a fresh resolve picks a
version that does not compile. Do not "fix" the resolution by bumping libc.

The lockfile is generated with the pinned toolchain (cargo 1.93.1, matching
`rust-toolchain.toml`); a resolve from a different toolchain drifts.

## The gpui 0.2.2 API (verified)

- The entrypoint is `Application::new().run(|cx: &mut App| ...)`, **not**
  `App::new()`.
- `impl Render::render` takes **three** parameters in 0.2.2:
  `fn render(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) -> impl IntoElement`
  — not the two-parameter Zed-internal shape.
- `div()` is `gpui::div()`, not a prelude import. The traits come from
  `gpui::prelude::*`.
- `Application::headless()` exists for the headless harness.
- `cx.new(|cx| T)` takes `FnOnce(&mut Context<T>) -> T`.

## The headless test rule

UI tests use gpui's own `#[gpui::test]` macro and `TestAppContext`, not
real windows. The harness needs the `test-support` feature and runs with no
display, no GPU and no X server.

Prefer the headless view-model tier: `crates/viewmodels` has no gpui
dependency, so the whole presentation contract is testable in the default
gate. Reach for `#[gpui::test]` only when the behaviour is about gpui
itself.

## Hard rules

- **No `unsafe`.** The workspace sets `unsafe_code = "forbid"`. An `unsafe`
  block, an `extern "C"` boundary or a relaxation of the lint is a BLOCK.
- **The UI thread never blocks.** A render performs no I/O, no await and no
  unbounded sort. Work runs on the tokio runtime; results cross to the UI
  thread over a bounded channel plus a cancellation token.
- **Deep links are untrusted input.** A strict URI parse, a scheme and host
  allowlist, an ID format and length check, no control characters. A deep
  link is a remote command from another process.
- **Secrets never land in a config file, a log, a crash report or a
  transcript.** The token lives in the OS keyring; everything else redacts.
- **Every state is rendered.** A surface that handles only `Ready` and
  `Error` is a BLOCK: `Empty`, `Forbidden` and `PolicyBlocked` are the ones
  most often forgotten, and each is a user-facing blank screen when
  missing.
- **`cfg(target_os)` is confined to `crates/platform`** and the packaging
  scripts.

## Style

- The smallest correct structure wins. A new crate, a new port or a new
  abstraction needs a stated reason the existing seam cannot carry.
- The core returns data; the adapter owns the effect. A use case that
  writes a file, opens a socket or reads a clock directly is a layer
  violation.
- Comments explain **why**, not **what**. A `ponytail:` comment marks a
  deliberate simplification and names the upgrade path.
- Tests are hermetic: no real clock, no network, no real keyring, no real
  display.
