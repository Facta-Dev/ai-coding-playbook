# 18 — Glossary

The vocabulary of the stack. The terms are used consistently across the
code, the playbooks and the review comments — a term that means two things
in two places is a defect.

## The framework

**GPUI** — the GPU-accelerated Rust UI framework this kit is built on.
Pre-1.0; the API breaks between releases, so the version is pinned
exactly.

**Application** — the owner of the foreground thread and the window
server. The entrypoint is `Application::new().run(...)`.

**App** — the application context: the foreground state, the entity
registry, the action dispatch. Not `Send`.

**Entity** — a retained piece of state with an id, owned by the app.

**Context\<T\>** — the handle to one entity's state and its subscriptions.

**View** — an entity that implements `Render`.

**Element** — a node in the render tree, built fresh each frame.

**Action** — a typed, clonable command with data. Every user-invokable
command is one.

**Keymap** — the binding from a key sequence to an action.

**Observer** — a callback fired when an entity changes.

**Subscription** — a live link between an observer and an entity.

**Taffy** — the layout engine behind gpui's flexbox-style layout.

**AccessKit** — the macOS accessibility bridge gpui exposes.

## The layers

**Contract** — a shape that crosses a boundary. Versioned, and the source
of truth for both ends.

**Domain rule** — a pure rule about the business. No I/O, no OS.

**Port** — an interface declared by its consumer and implemented by an
adapter.

**Adapter** — the implementation of a port that reaches the world.

**View-model** — the headless presentation state: typed state, a
`UiStatus`, and commands.

**UiStatus** — the eight-state presentation contract: `Loading`, `Ready`,
`Empty`, `Forbidden`, `NotFound`, `Offline`, `Error`, `PolicyBlocked`.

**Hexagon** — the shape: the domain in the middle, the adapters around
it, the arrows pointing inward.

**Vertical slice** — one feature end to end: contract, domain,
view-model, view, adapters, tests.

## The platform

**Platform adapter** — the per-OS implementation of a platform trait.
`crates/platform` owns all of them.

**PlatformPaths** — the trait that answers "where does this kind of file
live on this OS".

**Managed policy** — the administrator's configuration file, read from
the OS location. The strongest configuration source.

**Lock** — a setting the administrator has locked. The user interface
reflects it and the setting is not overridable.

**Keyring** — the OS secret store: the macOS Keychain, the Linux Secret
Service, the Windows Credential Manager.

**Single instance** — the rule that one running instance owns the app; a
second launch forwards its arguments and exits.

**Deep link** — a URI from another process that asks the app to navigate.
**Untrusted input**, always.

**Shell** — the `app`, `admin` or `partner` surface. Selects the UX and
the routing; never the authorisation.

## The build

**The default gate** — the portable CI gate: fmt, clippy, check, test and
the contract evals. It runs on a headless box.

**The UI gate** — the opt-in GPUI gate: `--features ui`. It needs the
platform dev libraries and a GPU.

**The feature gate** — the `ui` feature that keeps gpui out of the
default dependency graph.

**Pin chain** — the four mandatory transitive versions in the lockfile:
`libc` 0.2.189, `mio` 1.1.0, `tokio` 1.44.0, `tokio-util` 0.7.15.

**The staged verify** — `scripts/verify-template.sh`: a throwaway renamed
copy with every gate run on it.

**The leak guard** — the scan for residual placeholders and for secret
patterns.

**The instruction budget** — the cap on the always-on instruction set:
40,000 chars per file and 120,000 in total.

## The operations

**Update manifest** — the signed description of a release: the version,
the channel, the minimum supported version, and per target the URL, the
SHA-256 and the size.

**Monotonic** — the rule that a version is never installed over a newer
one.

**Rollback** — the path back to the previous working version after a
failed update.

**GPU safe mode** — the boot path for a machine whose GPU cannot run the
app: the software rasterizer, entered deliberately and reported.

**Crash-loop guard** — the counter that boots into the safe mode after
repeated start-up crashes.

**Diagnostics bundle** — the redacted archive written by `--doctor`.

**Kill switch** — the policy switch that disables the installation
entirely.

**Redaction** — the removal of the secrets and the personal identifiers
from a record, applied at the boundary rather than at each call site.
