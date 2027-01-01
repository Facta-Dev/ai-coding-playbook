# 00 — Overview and principles

The scope of the `<app>` desktop product, the core invariants it must never
break, and the GPUI reality check every adopter has to pass first.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §1-§2.

## Why GPUI

GPUI is a GPU-accelerated UI framework written in Rust. It blends
immediate-mode element construction per frame with retained, entity-backed
state, flexbox-style layout, batched GPU scene rendering (Metal on macOS;
DirectX/wgpu/Vulkan elsewhere), text shaping and caching, typed actions,
keybindings, async tasks and AccessKit accessibility integration.

It is fast, and it is a small binary. Neither fact makes it safe. The
controls for path traversal, shell injection, SSRF, token leakage, unsigned
updates, unbounded caches and race conditions are architectural, and they
are the subject of this handbook.

## The GPUI reality check

Four practical realities decide whether an adoption succeeds.

### 1. It is pre-1.0, and the API breaks

GPUI came out of the Zed codebase and has changed shape between releases.
**Never treat an unpinned `gpui` version as stable.** Pin an exact version
*and* commit the lockfile; encapsulate GPUI behind the internal UI and
platform abstractions; and run a dedicated upgrade gate on every bump.

This kit pins `gpui = "=0.2.2"` and commits `Cargo.lock` with four
mandatory transitive pins — see
[ADR-0001](adr/0001-gpui-pinned-version-and-lockfile.md).

### 2. The OS support is asymmetric

macOS is the most mature environment (Metal plus CoreText and `font-kit`).
Linux follows (X11 and Wayland, Vulkan/wgpu, `font-kit` text shaping, IME
and portal nuances). Windows is expanding rapidly (Win32/DirectX/wgpu,
DirectWrite, IME and ConPTY integration).

**Never assume parity without testing on all three OSes** — including both
X11 and Wayland on Linux, and both `x86_64` and `aarch64` where
applicable. See the [support matrix](support-matrix.md).

### 3. The UI thread is single-threaded and non-negotiable

`App` and `Context<T>` are not `Send`. Every entity mutation, every
render, every subscription and every observer runs on the main thread.
Heavy parsing, encryption, compression, SQLite batching and network I/O
run on a background executor or a tokio runtime — never on the frame loop.
See [02 — The GPUI execution model](02-gpui-execution-model.md).

### 4. Native speed is not correctness

A GPU-accelerated Rust binary gives a low baseline memory, a fast startup
and crisp rendering. It does not protect you from a path traversal, a token
in a log file or an unsigned update. Those need explicit controls.

## The core invariants

Non-negotiable. Each one is asserted somewhere, not merely documented.

1. **The domain and the application know nothing about GPUI.** No `gpui`,
   no `wgpu`, no `reqwest`, no `rusqlite`, no OS crate in the domain, the
   use cases or the port traits.
2. **The UI thread never blocks.** Rendering, layout and event handling
   stay responsive; heavy work runs off-thread and reports back as typed
   state updates.
3. **One source of truth per screen.** A view-model exposes explicit states
   and typed commands; the view renders state and dispatches actions.
4. **The backend is the authoritative policy and authorisation boundary.**
   The client may hide controls for good UX; every protected action is
   enforced server-side. The `userType` (`app`, `admin`, `partner`) selects
   UX and routing, never authorisation.
5. **Typed contracts everywhere.** DTOs, error codes, realtime envelopes,
   policy schemas and route definitions are versioned and validated against
   the shared schemas.
6. **Realtime is an enhancement, never a single point of failure.** Every
   view works with SSE, with WebSocket, with the polling fallback, or
   offline.
7. **Untrusted input is hostile until validated.** Deep links, dropped
   files, clipboard payloads, server strings and external URLs pass strict
   validation, scheme and host allowlists, and path containment checks.
8. **Secrets never live in plaintext files or logs.** They live in the OS
   keyring, or in ephemeral memory or a scoped environment variable in CI.
9. **Platform specifics live strictly in `platform/`.** The
   `#[cfg(target_os = ...)]` calls stay in the platform adapters and the
   packaging and CI scripts.
10. **Admins can govern the deployment.** Managed policies, update channels
    and mirrors, kill switches, structured diagnostics and redacted audit
    trails are first-class features.
11. **Every release is signed, verifiable and reversible.** Reproducible
    builds from locked dependencies, per-OS signing, SBOMs, signed update
    manifests, tested rollback.

## The decisions to record as ADRs

The decisions that are expensive to reverse are recorded, not debated in a
thread: the gpui version and the lockfile policy, the feature gate and the
two-tier gate, and the headless test strategy. The first three ADRs live
in [`adr/`](adr/); the rest land as the corresponding decisions are made.
