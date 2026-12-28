---
id: DESKTOP_GPUI
version: 1.0.0
status: active
last_reviewed: 2026-12-05
review_cadence_days: 30
owner: desktop + security
depends_on: [MASTER, URLS, BACKEND, SECURITY, TESTS, AUDIT, FRONTEND, DESKTOP_ELECTRON, DESKTOP_QT]
---

# PLAYBOOK_DESKTOP_GPUI-codex.md — Cross-platform GPU-accelerated Rust desktop application playbook using GPUI (Windows · Linux · macOS)

<!-- Generated from PLAYBOOK_DESKTOP_GPUI.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_DESKTOP_GPUI.md)
>
> Use `codex-ollama` or `codex-openai`. Route `crates/**`, `platform/**`, `contracts/**`, `tests/**` through `$recon` and record the applicable checks in `$spec-verify`.

## Parts

This playbook is split so each file stays navigable. Sections keep
their original numbers; a reference to a section not in this file lives in a
sibling part.

| Part | File | Covers |
|---|---|---|
| 1 | [`PLAYBOOK_DESKTOP_GPUI-codex.md`](PLAYBOOK_DESKTOP_GPUI-codex.md) | Table of Contents … 5. Hexagonal Architecture, Vertical Slices & ViewModel/Presentation Layer |
| 2 | [`PLAYBOOK_DESKTOP_GPUI_PART2-codex.md`](PLAYBOOK_DESKTOP_GPUI_PART2-codex.md) | 6. Complete Workspace & Crate Directory Structure … 12. Platform Adapters: macOS, Linux (Wayland/X11) & Windows |
| 3 | [`PLAYBOOK_DESKTOP_GPUI_PART3-codex.md`](PLAYBOOK_DESKTOP_GPUI_PART3-codex.md) | 13. Security, Threat Model, Memory Safety & Supply Chain … 22. Definition of Done & Acceptance Checklists |
| 4 | [`PLAYBOOK_DESKTOP_GPUI_PART4-codex.md`](PLAYBOOK_DESKTOP_GPUI_PART4-codex.md) | 23. Reference Appendices (Contracts, Sketches, CI & Support Matrix) |


> **Single-file comprehensive specification.** This document defines the complete
> architecture, engineering contract, state and concurrency model, security
> posture, testing strategy, and enterprise deployment lifecycle for building,
> shipping, and operating a **native Rust desktop application powered by GPUI**
> (the hybrid immediate/retained-mode GPU-accelerated UI framework originated
> in the Zed ecosystem) across **Windows, Linux (X11 and Wayland), and macOS**.

---

## Table of Contents

1. [Executive Scope, Core Invariants & GPUI Reality Check](#1-executive-scope-core-invariants--gpui-reality-check)
2. [Decisions Up Front (Record Each as an ADR)](#2-decisions-up-front-record-each-as-an-adr)
3. [Platform Matrix, Hardware Profiles & Performance Budgets](#3-platform-matrix-hardware-profiles--performance-budgets)
4. [GPUI Execution Model: Entities, Views, Elements, Actions & Foreground Threading](#4-gpui-execution-model-entities-views-elements-actions--foreground-threading)
5. [Hexagonal Architecture, Vertical Slices & ViewModel/Presentation Layer](#5-hexagonal-architecture-vertical-slices--viewmodelpresentation-layer)
6. [Complete Workspace & Crate Directory Structure](#6-complete-workspace-and-crate-directory-structure)
7. [Contracts, Generated SDK, Services & Backend Integration](#7-contracts-generated-sdk-services--backend-integration)
8. [Navigation, Routes, Deep Links, Multi-Window & Single-Instance Lifecycle](#8-navigation-routes-deep-links-multi-window--single-instance-lifecycle)
9. [Authentication, Session Lifecycle & OS Secret Storage](#9-authentication-session-lifecycle--os-secret-storage)
10. [Realtime Transports (SSE, WebSocket, Polling) & Offline/Outbox Sync](#10-realtime-transports-sse-websocket-polling--offlineoutbox-sync)
11. [Local Persistence, Migrations, Caching & Multi-Process Locking](#11-local-persistence-migrations-caching--multi-process-locking)
12. [Platform Adapters: macOS, Linux (Wayland/X11) & Windows](#12-platform-adapters-macos-linux-waylandx11--windows)
13. [Security, Threat Model, Memory Safety & Supply Chain](#13-security-threat-model-memory-safety--supply-chain)
14. [Enterprise Governance: Managed Policy, Kill Switch, Diagnostics & Audit](#14-enterprise-governance-managed-policy-kill-switch-diagnostics--audit)
15. [Observability, Structured Logging, Crash Recovery & GPU Safe Mode](#15-observability-structured-logging-crash-recovery--gpu-safe-mode)
16. [Packaging, Code Signing, Notarization & Signed Self-Updates](#16-packaging-code-signing-notarization--signed-self-updates)
17. [Comprehensive Testing Strategy: Unit, Integration, Contract, E2E, Perf & Security](#17-comprehensive-testing-strategy-unit-integration-contract-e2e-perf--security)
18. [CI/CD Pipelines, Release Engineering & Regulatory Compliance (CRA)](#18-cicd-pipelines-release-engineering--regulatory-compliance-cra)
19. [Working with AI Coding Agents on a GPUI Codebase](#19-working-with-ai-coding-agents-on-a-gpui-codebase)
20. [Enterprise Patterns Catalog](#20-enterprise-patterns-catalog)
21. [Anti-Patterns Catalog (Reject in Code Review)](#21-anti-patterns-catalog-reject-in-code-review)
22. [Definition of Done & Acceptance Checklists](#22-definition-of-done-and-acceptance-checklists)
23. [Reference Appendices (Contracts, Sketches, CI & Support Matrix)](#23-reference-appendices-contracts-sketches-ci--support-matrix)

---

## 1. Executive Scope, Core Invariants & GPUI Reality Check

This playbook specifies how to build, validate, package, sign, update, and
operate a **production desktop application in Rust using GPUI** across
**Windows, macOS, and Linux**. It sits alongside `PLAYBOOK_DESKTOP_ELECTRON-codex.md`
and `PLAYBOOK_DESKTOP_QT-codex.md` as a first-class desktop target within the broader
multi-client product architecture, sharing the same URL grammar, permission
catalog, error taxonomy, vertical slices, backend contracts, security principles,
and audit standards.

### 1.1 Why GPUI — and What You Must Know About the Ecosystem

**GPUI** is a GPU-accelerated UI framework written in Rust that blends
immediate-mode element construction per frame with retained, entity-backed
state, flexbox-style layout (via Taffy), batched GPU scene rendering
(Metal on macOS; DirectX/wgpu/Vulkan/Blade depending on platform and crate
backend), text shaping/caching, typed actions, keybindings, async tasks, and
AccessKit accessibility integration.

In real-world enterprise engineering as of late 2026, teams adopting GPUI must
account for several practical realities:

1. **Pre-1.0 / Active Evolution & Distribution Choices:** GPUI originated inside
   the Zed codebase and has historically evolved rapidly with breaking API
   changes between releases, alongside standalone/community/forked distributions
   and evolving standalone repository milestones. Never treat an unpinned `gpui`
   version as stable: **pin an exact version or commit/tag in `Cargo.lock` and
   `Cargo.toml`**, encapsulate GPUI behind internal UI/platform abstractions,
   and run a dedicated upgrade/compatibility gate when bumping versions.
2. **OS Maturity Asymmetry:** macOS has historically been the most mature GPUI
   environment (Metal + CoreText/font-kit), followed by Linux (X11 and Wayland
   windowing, Vulkan/wgpu/Blade rendering, `font-kit`/text shaping, IME and
   portal/sandbox nuances), with Windows support expanding rapidly (Win32/DirectX/
   wgpu, DirectWrite, IME/ConPTY/explorer integration). **Never assume parity
   without testing on all three OSes**, including both X11 and Wayland on
   Linux and both `x86_64` and `aarch64` where applicable.
3. **Foreground Single-Thread Discipline:** GPUI's `App` and `Context<T>` are
   not `Send`. All entity mutations, view renders, subscriptions, and observers
   occur on the main/UI foreground thread. Any CPU-heavy parsing, encryption,
   compression, SQLite batching, or network I/O must either execute on GPUI's
   background executor (`cx.background_spawn`), a dedicated `tokio` runtime
   bridge, or an isolated service/worker module—never blocking the frame loop.
4. **Native Speed ≠ Automatic Safety or Correctness:** A GPU-accelerated Rust
   binary gives you low baseline memory, fast startup, and crisp rendering, but
   it does **not** automatically protect you from path traversal, command/shell
   injection, SSRF/untrusted URLs, token leakage, unsigned updates,
   unbounded caches, or race conditions. Those require explicit architectural
   controls.

### 1.2 Core Invariants (Non-Negotiable)

1. **Domain and application know nothing about GPUI.** Domain models, use
   cases, and port traits never import `gpui`, `wgpu`, `reqwest`, `rusqlite`,
   or OS crates.
2. **The UI thread never blocks.** Frame rendering, layout, and event handling
   stay responsive; heavy I/O and CPU work run off-thread and report back via
   typed state updates or events.
3. **One source of truth per screen/workflow.** ViewModels/Entities expose
   explicit states (`loading`, `ready`, `empty`, `forbidden`, `not-found`,
   `offline`, `error`, `policy-blocked`) and typed commands; views only render
   state and dispatch actions/commands.
4. **The backend is the authoritative policy & authorization boundary.** The
   client may hide or disable controls based on cached permissions or roles for
   good UX, but every protected action is enforced server-side. `{userType}`
   (`app`, `admin`, `partner`) selects UX/routing, never authorization.
5. **Typed contracts everywhere.** API DTOs, error codes, realtime envelopes,
   policy schemas, and route definitions are versioned and generated or
   validated against shared schemas—never hand-guessed ad hoc.
6. **Realtime is an enhancement, never a single point of failure.** Every view
   and workflow functions correctly with SSE, WebSocket, polling fallback, or
   polling-only/offline modes.
7. **Untrusted input is hostile until validated and sanitized.** Deep links,
   dropped files, clipboard payloads, server strings, and external URLs pass
   strict validation, scheme/host allowlists, and path containment checks.
8. **Secrets never live in plaintext files or logs.** Credentials reside in the
   OS keyring/keystore (or ephemeral memory/scoped env in CI) with explicit
   handling when a desktop keyring daemon is unavailable.
9. **Platform specifics live strictly in `platform/`.** `#[cfg(target_os = ...)]`
   and OS-specific APIs stay isolated in `platform/` adapters and packaging/CI
   scripts.
10. **Admins can govern the deployment.** Managed enterprise policies, update
    channels/mirrors/pinning, kill switches, structured diagnostics, and
    redacted audit trails are first-class features.
11. **Every release is signed, verifiable, and reversible.** Artifacts are
    built reproducibly from locked dependencies, signed per OS, accompanied by
    SBOMs and signed update manifests, and supported by tested rollback.

---

## 2. Decisions Up Front (Record Each as an ADR)

Every decision below should be recorded in `docs/adr/` with context, options
considered, chosen approach, trade-offs, and revisit triggers.

| # | Decision | Enterprise Recommendation | Rationale & Alternatives |
|---|---|---|---|
| **ADR-0001** | **Desktop UI Framework** | **GPUI** (`gpui` + platform/text crates pinned to an exact version/tag) | Native Rust GPU-accelerated UI with retained entities, Taffy layout, typed actions, and low overhead compared to Electron. Alternatives: **Electron** (`PLAYBOOK_DESKTOP_ELECTRON-codex.md`) when sharing TS React code/WebView ecosystem is paramount; **Qt** (`PLAYBOOK_DESKTOP_QT-codex.md`) when mature C++/QML tooling or legacy hardware support dominates. |
| **ADR-0002** | **Rust & Async Runtime** | **Rust (edition 2024, pinned toolchain)** + **`tokio`** bridged cleanly with GPUI's foreground/background executors | `tokio` powers SDK/HTTP, SSE/WebSocket streams, timers, and background services while GPUI drives windowing, rendering, and UI entities. |
| **ADR-0003** | **Architecture Style** | **Hexagonal Architecture + Vertical Slices + MVVM/Elm-style UI state** | Keeps business logic portable and testable without GPU windows; isolates external services (`sdk`, `realtime`, `storage`, `auth`, `updater`, `policy`). |
| **ADR-0004** | **Generated SDK & Contracts** | Workspace `contracts` crate + generated `sdk` crate over `reqwest` + `tower` middleware | Guarantees route, DTO, error code, idempotency key, and tenant header alignment with backend contracts. |
| **ADR-0005** | **Authentication** | **OAuth 2.0 Authorization Code + PKCE (RFC 8252)** via system browser + **Device Authorization Grant (RFC 8628)** for restricted/headless sessions; service tokens for CI | Avoids embedded webviews for third-party login; uses system browser and loopback/deep-link callback with strict validation. |
| **ADR-0006** | **Secret Storage** | **OS Keyring / Keystore** (`keyring` + platform-specific integrations) with explicit fallback reporting in `doctor` | Never writes access/refresh tokens or signing material into plaintext JSON/TOML config or diagnostic bundles. |
| **ADR-0007** | **Local Storage & Sync** | **SQLite** (`rusqlite` / `sqlx` with forward-only migrations, WAL mode, bounded cache) + **Idempotent Outbox** for offline mutations | Enables fast local queries, offline read caching, and safe replay with `Idempotency-Key` and conflict handling. |
| **ADR-0008** | **Realtime Transport** | **SSE** (`reqwest` byte stream) & **WebSocket** (`tokio-tungstenite`) with **polling fallback** and unified state machine | Handles transient disconnects, deduplication, `Last-Event-ID` / sequence resume, gap resync, and frame coalescing. |
| **ADR-0009** | **Packaging & Distribution** | Native installers/packages per OS/arch (**Windows**: MSI / WiX / zip / Winget / Scoop; **macOS**: `.app` / `.dmg` / `.pkg` / Homebrew; **Linux**: `.deb` / `.rpm` / AppImage / Flatpak / tar.gz) | Matches enterprise IT tooling (Intune/GPO/SCCM, Jamf/MDM, `apt`/`dnf`/Flatpak) and user-level installs. |
| **ADR-0010** | **Self-Update & Signing** | **Ed25519-signed update manifest** + SHA-256 artifact verification + monotonic version checks + atomic staging & rollback | Prevents supply-chain tampering, silent downgrades, and broken rollouts; respects enterprise update policies. |
| **ADR-0011** | **Testing & Verification** | `cargo test` (unit/ViewModel/contract/integration), `wiremock` HTTP/SSE/WS mocks, headless/offscreen & platform E2E harness, `criterion` benchmarks, `proptest` / `cargo-fuzz` | Validates every architectural layer and OS behavior before shipping. |
| **ADR-0012** | **Telemetry & Diagnostics** | **Opt-in redacted telemetry** (`tracing` + `tracing-opentelemetry`) + local rotating logs (`tracing-appender`) + `myapp doctor` & `bug-report` bundle | Provides deep operational visibility while respecting enterprise privacy and data minimization. |

---

## 3. Platform Matrix, Hardware Profiles & Performance Budgets

### 3.1 Supported Platform Matrix

| Dimension | Linux | macOS | Windows |
|---|---|---|---|
| **Architectures** | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` (optional `musl` for static/containerized CLI/helper tools) | `aarch64-apple-darwin` (Apple Silicon), `x86_64-apple-darwin` (Intel) | `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc` |
| **OS Baseline** | Modern LTS distros (e.g., Ubuntu 22.04/24.04 LTS, Debian 12+, Fedora recent) with up-to-date Mesa/Vulkan/X11/Wayland libs **(verify)** | macOS 13 (Ventura)+ / current supported macOS releases **(verify against GPUI target)** | Windows 10 (22H2+) and Windows 11 with DirectX/GPU driver support **(verify)** |
| **Windowing / Graphics** | Wayland & X11 windowing, Vulkan/wgpu/Blade rendering, `font-kit` / text shaping, IME/XDG portals | Cocoa windowing, Metal rendering, CoreText / font shaping, macOS IME & Keychain | Win32 windowing, DirectX / wgpu rendering, DirectWrite text shaping, Win32 IME & DPAPI/Credential Manager |
| **Enterprise Policy Path** | `/etc/<app>/policy.json` (and optional `/etc/<app>/policy.d/*.json`) | `/Library/Managed Preferences/<bundle-id>.plist` or `/Library/Application Support/<App>/policy.json` | `%PROGRAMDATA%\<App>\policy.json` and/or `HKLM\SOFTWARE\Policies\<Vendor>\<App>` |
| **Packages** | `.deb`, `.rpm`, AppImage, Flatpak, `.tar.gz` | `.dmg`, `.pkg`, signed `.zip`, Homebrew cask | `.msi`, signed `.zip`, Winget, Scoop, Chocolatey |

### 3.2 Hardware Profiles & Performance Budgets

Calibrate budgets on real reference hardware in CI and track trends across every
release.

| Profile | Spec Baseline | Cold Start to First Frame | Warm Start | Idle RSS (Single Window) | Idle CPU | Frame Pacing & Input Latency |
|---|---|---|---|---|---|---|
| **Floor** | 2 vCPU, 4 GB RAM, SSD, integrated/software GPU, 1366×768 @ 100% DPI | ≤ 1.5 s | ≤ 600 ms | ≤ 120–180 MB | ≈ 0% (≤ 1% avg) | 60 fps target on active scroll/stream; input-to-paint ≤ 16–25 ms |
| **Typical** | 4–8 vCPU, 8–16 GB RAM, NVMe SSD, integrated GPU, 1920×1080 @ 125% DPI | ≤ 800 ms | ≤ 350 ms | ≤ 150–240 MB | ≈ 0% | 60–120 fps; input-to-paint ≤ 10–16 ms |
| **High-DPI / Workstation** | 8+ vCPU, 16–32+ GB RAM, NVMe SSD, discrete/modern GPU, 4K @ 200% DPI | ≤ 800 ms | ≤ 350 ms | ≤ 200–320 MB | ≈ 0% | 120 fps / display refresh; input-to-paint ≤ 8–16 ms |

Additional quantitative budgets:

* **8-hour soak test:** No monotonic memory leak; RSS growth after initial cache warm-up stays bounded within expected cache/log retention limits.
* **Realtime event burst (1,000+ events/sec):** Coalesced/batched UI updates keep UI thread responsive without frame drops or unbounded queues.
* **Large lists / tables / logs:** Virtualized viewport rendering so 50,000+ rows/items do not instantiate 50,000 heavy layout nodes per frame.
* **Binary & installer footprint:** Track stripped release binary size and installer size per target in CI; fail builds on unexplained regressions past threshold.

---

## 4. GPUI Execution Model: Entities, Views, Elements, Actions & Foreground Threading

Understanding GPUI's runtime mechanics prevents subtle panics, double-borrows,
stale closures, and frame stalls.

### 4.1 Core GPUI Primitives

1. **`App` & `Context<T>`:** GPUI coordinates application state, windows,
   globals, actions, keybindings, and tasks through `App` and typed contexts
   (`&mut App`, `&mut Context<V>`, `AsyncApp`, `AsyncWindowContext`). Because
   state mutations happen on GPUI's foreground model, **never hold a borrow
   across an `.await` or re-entrantly mutate the exact same entity inside an
   active update closure**.
2. **`Entity<T>` & `WeakEntity<T>`:** Persistent state lives in entities managed
   by GPUI. Use `WeakEntity<T>` when background/async tasks or child components
   reference a parent view or state object so views can be closed and dropped
   cleanly without leaking memory or panicking on closed windows.
3. **Views (`impl Render`):** A view is an entity whose `render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement`
   builds the element tree for the current frame. Keep `render` **pure and
   fast**: read already-computed ViewModel state, apply theme tokens, wire
   actions/listeners, and avoid disk I/O, network calls, heavy sorting, or
   expensive string formatting inside `render`.
4. **Elements & Virtualization:** GPUI elements are constructed per frame, laid
   out (e.g., flexbox/grid layout), and painted into GPU primitives. For large
   collections, logs, audit streams, or tables, use virtualized/windowed list
   containers or custom elements so only visible items (plus a small overscan
   buffer) are built and laid out.
5. **Typed Actions & Keybindings:** Define actions via GPUI's action macros /
   `#[derive(Action)]` with typed payloads where needed. Bind key sequences to
   actions in keymap contexts (global, window, workspace, editor/input, modal)
   and handle them with `.on_action(...)` rather than scattering raw key-code
   `if/else` chains across leaf widgets.
6. **Subscriptions & Observers:** Store `Subscription` handles on structs/views
   so observers (`cx.observe`) and event subscriptions (`cx.subscribe`)
   automatically clean up when the owner drops.

### 4.2 Foreground vs. Background Concurrency Rules

```text
┌────────────────────────────────────────────────────────────────────────┐
│ GPUI FOREGROUND THREAD (App / Window / Context<V> / Render / Actions)  │
│  • Owns Entities, Views, FocusHandles, KeyBindings, Theme, UI state    │
│  • Receives UI-ready state snapshots & typed ViewEvents                │
└───────────────▲─────────────────────────────────────────▲──────────────┘
                │ cx.update / AsyncApp                  │ channel / event bridge
┌───────────────┴─────────────────────────────────────────┴──────────────┐
│ BACKGROUND / ASYNC EXECUTORS (cx.background_spawn + tokio runtime)       │
│  • Generated SDK calls, token refresh, SSE/WebSocket loops, polling    │
│  • SQLite queries/migrations, outbox sync, file I/O, Ed25519/SHA-256   │
│  • Search, indexing, export generation, JSON/schema parsing            │
└────────────────────────────────────────────────────────────────────────┘
```

* Use `cx.background_spawn(...)` for CPU or blocking work and `cx.spawn(...)`
  for GPUI-integrated async tasks, returning results cleanly to update
  entities/ViewModels.
* Bridge `tokio` tasks/streams (`mpsc` / `watch` / `broadcast` channels with
  bounded capacities and explicit backpressure) so network/realtime/storage
  services never block GPUI's event loop.
* Always pass `CancellationToken` (or abort/drop task handles on view close /
  route change / sign-out) so in-flight requests don't mutate state after a
  user navigates away or logs out.

---

## 5. Hexagonal Architecture, Vertical Slices & ViewModel/Presentation Layer

### 5.1 Dependency Direction & Layer Boundaries

```text
┌─────────────────────────────────────────────────────────────────────────┐
│                    INBOUND ADAPTERS (UI & Triggers)                     │
│  GPUI Views (Render / RenderOnce) · Actions & Keymaps · ViewModels       │
│  Deep-link / URL router · OS tray/menu/notification/protocol handlers   │
└────────────────────────────────────┬────────────────────────────────────┘
                                     │ calls commands / observes state
                                     ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                  APPLICATION LAYER (Use Cases & Ports)                  │
│  Command & Query Use Cases · Port Traits · Policy Resolver · Sync/Outbox │
│  Permission UX Helper · Session & Realtime Orchestrators                │
└────────────────────────────────────┬────────────────────────────────────┘
                                     │ depends on abstractions
                                     ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                     DOMAIN LAYER (Pure Rust Core)                       │
│  Entities · Value Objects / Newtypes · Business Invariants · Events     │
│  (Zero GPUI, zero HTTP, zero SQL, zero OS/filesystem imports)           │
└─────────────────────────────────────────────────────────────────────────┘
                                     ▲
                                     │ implements port traits
┌─────────────────────────────────────────────────────────────────────────┐
│            OUTBOUND ADAPTERS & PLATFORM (Infrastructure & OS)           │
│  SDK Client (reqwest/tower) · SSE/WS/Polling · SQLite · OS Keyring      │
│  Updater · Policy Readers · Telemetry · platform/{macos,linux,windows}  │
└─────────────────────────────────────────────────────────────────────────┘
```

### 5.2 Layer Rules

| Layer | Allowed Dependencies | Forbidden Dependencies |
|---|---|---|
| `domain` | `std`, `thiserror`, `serde` (only if domain events need serialization), internal IDs/value objects | `gpui`, `reqwest`, `tokio`, `rusqlite`/`sqlx`, `keyring`, `directories`, OS crates |
| `application` | `domain`, `contracts`, port traits, async primitives (`tokio`/`futures` channels/tokens) | Concrete GPUI views, concrete HTTP/SQL/keyring implementations, OS-specific APIs |
| `viewmodels` / `ui` (`gpui` layer) | `application` use cases/commands/DTOs/ViewModels, `contracts`, `gpui`, theme/design tokens | Direct `reqwest`/SQL calls bypassing use cases; authorization bypass logic |
| `infrastructure` | `application` ports, `contracts`, `sdk`, `platform`, `tokio`, `reqwest`, `rusqlite`, `keyring`, crypto crates | GPUI view trees or UI styling code |
| `platform` | OS APIs (`#[cfg(target_os = ...)]`), `directories`, `keyring`, window/shell/notification helpers | `domain`, `application`, UI views |
| `contracts` | `serde`, `schemars` / validation types, error & route & event definitions | Adapters, UI views, runtime state |

### 5.3 MVVM / Elm-Style ViewModel Contract

Every feature screen or panel uses a **ViewModel** (an entity or state struct
paired with GPUI view rendering) that exposes:

* **Explicit Status (`UiStatus`):**
  `Loading | Ready | Empty | Forbidden { required_permission: Option<String> } | NotFound | Offline | Error { code: String, message: String, correlation_id: Option<String> } | PolicyBlocked { reason: String }`
* **Typed State Data:** Read-only view data (`id`, labels, formatted values,
  pagination metadata, selection state, form draft/validation errors, sync/outbox
  badge).
* **Explicit Commands / Actions:** Methods or dispatched actions such as
  `refresh()`, `retry()`, `select_item(id)`, `submit_form()`,
  `update_stage(target_stage)`, `dismiss_banner()`.
* **No Business Rules in Views:** Views never compute permission rules, retry
  backoff, outbox enqueueing, or API URLs.

### 5.4 Vertical Slices & Backend Alignment

Organize features as **vertical slices** aligned with backend slices and URL
modules so ownership and testing stay modular:

| Vertical Slice | URL / Domain Scope | Core Responsibilities | Test Suite Path |
|---|---|---|---|
| `identity` | Auth, session, profile, tenant selection | OIDC PKCE / device code login, token lifecycle, active tenant/role switch | `tests/identity/desktop-gpui/` |
| `projects` | `/app/projects`, `/partner/projects` | Project list/detail, status, actions, realtime updates | `tests/projects/desktop-gpui/` |
| `funnels` | `/app/funnels`, leads & stages | Funnel pipeline, lead inspection, stage transitions, optimistic/outbox sync | `tests/funnels/desktop-gpui/` |
| `campaigns` | `/app/campaigns` | Campaign management, metrics, actions | `tests/campaigns/desktop-gpui/` |
| `tenants` | `/admin/tenants`, users & roles | Administrative tenant/user management (server-authorized) | `tests/tenants/desktop-gpui/` |
| `usage_billing` | `/admin/usage`, `/admin/billing` | Usage telemetry views, quotas, billing/plan visibility | `tests/usage_billing/desktop-gpui/` |
| `settings_policy` | App preferences, diagnostics, policy status | User settings, effective policy viewer, `doctor`, `bug-report` | `tests/settings_policy/desktop-gpui/` |
| `updater` | Self-update & channels | Manifest verification, channel/rollout checks, staged apply & rollback | `tests/updater/desktop-gpui/` |

---

---

> Continues in [`PLAYBOOK_DESKTOP_GPUI_PART2-codex.md`](PLAYBOOK_DESKTOP_GPUI_PART2-codex.md).
