---
id: DESKTOP_GPUI_PART2
version: 1.0.0
status: active
last_reviewed: 2026-12-05
review_cadence_days: 30
owner: desktop + security
depends_on: [DESKTOP_GPUI]
---

# PLAYBOOK_DESKTOP_GPUI_PART2-codex.md — PLAYBOOK_DESKTOP_GPUI-codex.md — Cross-platform GPU-accelerated Rust desktop application playbook using GPUI (Windows · Linux · macOS) (part 2)

<!-- Generated from PLAYBOOK_DESKTOP_GPUI_PART2.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_DESKTOP_GPUI_PART2.md)
>
> Use `codex-ollama` or `codex-openai`. Route `crates/**`, `platform/**`, `contracts/**`, `tests/**` through `$recon` and record the applicable checks in `$spec-verify`.

> Part 2 of 4. Main entry: [`PLAYBOOK_DESKTOP_GPUI-codex.md`](PLAYBOOK_DESKTOP_GPUI-codex.md). Covers: 6. Complete Workspace & Crate Directory Structure … 12. Platform Adapters: macOS, Linux (Wayland/X11) & Windows.

## 6. Complete Workspace & Crate Directory Structure

A clean **Cargo workspace** separates shared contracts, generated SDK, core
domain/application logic, platform adapters, GPUI presentation, services,
packaging, and comprehensive multi-layer tests (`unit`, `integration`,
`contract`, `e2e`, `perf`, `security`).

```text
.
├── Cargo.toml                                      # Cargo workspace root ([workspace.package], [workspace.dependencies])
├── Cargo.lock                                      # Committed lockfile (enforced with --locked in CI)
├── rust-toolchain.toml                             # Pinned Rust version, clippy/rustfmt components & targets
├── clippy.toml                                     # Workspace lint thresholds & forbidden/restricted rules
├── deny.toml                                       # cargo-deny policy (advisories, licenses, bans, sources)
├── contracts/                                      # Versioned cross-client & wire schemas
│   ├── v1/
│   │   ├── error-taxonomy.json                     # Canonical error codes & retry/UX classifications
│   │   ├── permissions.json                        # Permission catalog (module.resource.action)
│   │   ├── routes.json                             # Route grammar, userTypes & deep-link templates
│   │   ├── realtime-events.schema.json             # SSE/WebSocket envelope & domain event schemas
│   │   ├── policy.schema.json                      # Enterprise managed policy schema
│   │   └── update-manifest.schema.json             # Signed update manifest schema
│   └── fixtures/                                   # Shared JSON fixtures for contract & parity tests
├── crates/
│   ├── app_contracts/                              # Rust types, validators & constants derived from /contracts
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── errors.rs                           # AppError, ErrorKind, correlation/request IDs
│   │       ├── permissions.rs                      # Permission codes & UX capability helpers
│   │       ├── routes.rs                           # Typed routes, userType shells & deep-link parser/builder
│   │       ├── realtime.rs                         # RealtimeEnvelope, event types, resume/gap contracts
│   │       ├── policy.rs                           # ManagedPolicy, EffectivePolicy, locked setting metadata
│   │       └── updater.rs                          # UpdateManifest, ArtifactSpec, Channel, RolloutSpec
│   ├── sdk/                                        # Generated & typed backend API client crate
│   │   ├── Cargo.toml
│   │   ├── build.rs                                # Optional codegen/validation from OpenAPI/route specs
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── client.rs                           # SdkClient, host allowlist, request builder
│   │       ├── middleware.rs                       # Auth bearer injection, X-Tenant-Id, X-Correlation-Id, retry, idempotency
│   │       ├── error_mapper.rs                     # HTTP status + problem/error body -> AppError
│   │       ├── pagination.rs                         # Page / cursor / stream helpers
│   │       └── endpoints/
│   │           ├── mod.rs
│   │           ├── identity.rs
│   │           ├── projects.rs
│   │           ├── funnels.rs
│   │           ├── campaigns.rs
│   │           ├── tenants.rs
│   │           ├── usage.rs
│   │           ├── billing.rs
│   │           └── updates.rs
│   ├── core_domain/                                # Pure domain layer (zero GPUI/HTTP/SQL/OS dependencies)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── ids.rs                              # Strongly typed IDs (TenantId, UserId, LeadId, ProjectId, etc.)
│   │       ├── session.rs                          # Session, UserProfile, ActiveRole, AuthState
│   │       ├── funnel.rs                           # Funnel, Lead, Stage rules & transition validation
│   │       ├── project.rs                          # Project, Campaign domain entities & invariants
│   │       ├── outbox.rs                           # OutboxEntry, idempotency & conflict domain rules
│   │       └── events.rs                           # Domain events
│   ├── core_application/                           # Use cases, port traits, policy resolver, realtime & sync orchestration
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── ports/
│   │       │   ├── mod.rs
│   │       │   ├── repositories.rs                 # LeadRepositoryPort, ProjectRepositoryPort, etc.
│   │       │   ├── auth.rs                         # AuthPort, TokenStorePort, BrowserOpenerPort
│   │       │   ├── storage.rs                      # CacheStorePort, OutboxStorePort, LockPort
│   │       │   ├── realtime.rs                     # RealtimePort, RealtimeHandler
│   │       │   ├── policy.rs                       # PolicySourcePort, PolicyResolver
│   │       │   ├── updater.rs                      # UpdaterPort, ManifestVerifierPort
│   │       │   ├── system.rs                       # ClockPort, ClipboardPort, NotificationPort, TelemetryPort
│   │       │   └── test_fakes.rs                   # Deterministic fake/in-memory ports for tests
│   │       ├── use_cases/
│   │       │   ├── mod.rs
│   │       │   ├── auth_login.rs
│   │       │   ├── auth_logout.rs
│   │       │   ├── switch_tenant.rs
│   │       │   ├── list_leads.rs
│   │       │   ├── move_lead_stage.rs
│   │       │   ├── list_projects.rs
│   │       │   ├── sync_outbox.rs
│   │       │   ├── apply_policy.rs
│   │       │   ├── check_update.rs
│   │       │   └── collect_diagnostics.rs
│   │       └── realtime_machine.rs                 # Transport-agnostic SSE/WS/polling state machine
│   ├── services/                                   # Concrete outbound service implementations (SDK, realtime, DB, auth, updater)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── sdk_adapter.rs                      # Implements repository ports using crates/sdk
│   │       ├── auth_oidc.rs                        # OAuth 2.0 PKCE loopback + device code + refresh coordinator
│   │       ├── keyring_store.rs                    # OS keyring adapter + capability/degraded-mode reporting
│   │       ├── sqlite_store.rs                     # SQLite WAL store, schema migrations, cache & outbox persistence
│   │       ├── fs_lock.rs                          # Cross-process advisory/exclusive file locking
│   │       ├── realtime_sse.rs                     # Streaming HTTP SSE client + parser + backoff
│   │       ├── realtime_ws.rs                      # WebSocket client + heartbeat + frame validation
│   │       ├── realtime_poll.rs                    # Fallback polling coordinator
│   │       ├── policy_loader.rs                    # Layered policy reader (managed + env + user + defaults)
│   │       ├── updater_service.rs                  # Ed25519 signature verifier, SHA-256 hash check, staged swap & rollback
│   │       └── telemetry_service.rs                # Redacted tracing subscriber, rotating file logger, opt-in OTLP
│   ├── platform/                                   # OS-specific implementations behind common platform traits
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── traits.rs                           # PlatformPaths, PlatformShell, PlatformNotifications, PlatformTray, etc.
│   │       ├── macos/
│   │       │   ├── mod.rs
│   │       │   ├── paths.rs                        # ~/Library/Application Support, Caches, Logs, Managed Preferences
│   │       │   ├── keyring.rs                      # Keychain integration notes/helpers
│   │       │   ├── notifications.rs                # macOS notifications & deep-link registration
│   │       │   └── policy_plist.rs                 # macOS managed preferences reader
│   │       ├── linux/
│   │       │   ├── mod.rs
│   │       │   ├── paths.rs                        # XDG Base Directory spec + /etc/<app>/policy.json
│   │       │   ├── desktop.rs                      # X11 / Wayland detection, .desktop autostart & MIME deep links
│   │       │   └── notifications.rs                # D-Bus / desktop notifications
│   │       └── windows/
│   │           ├── mod.rs
│   │           ├── paths.rs                        # Known folders (%APPDATA%, %LOCALAPPDATA%, %PROGRAMDATA%)
│   │           ├── registry_policy.rs              # HKLM/HKCU policy reader & ADMX mapping helpers
│   │           ├── process_and_swap.rs             # Staged binary replacement & Windows process helpers
│   │           └── notifications.rs                # AppUserModelID & Windows notifications
│   ├── ui_kit/                                     # Shared GPUI widgets, design tokens, themes, virtualization & a11y helpers
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── tokens.rs                           # Spacing, radii, typography scale, motion & contrast tokens
│   │       ├── theme.rs                            # Light/dark/high-contrast themes + dynamic theme entity
│   │       ├── status_view.rs                      # Shared renderer for Loading/Ready/Empty/Forbidden/Offline/Error/PolicyBlocked
│   │       ├── virtual_list.rs                     # Virtualized scrolling list/table element for large datasets
│   │       ├── modal.rs                            # Dialog/confirmation/error modal primitives
│   │       └── a11y.rs                             # AccessKit role/label/action helpers & reduced-motion utilities
│   ├── gpui_app/                                   # Main GPUI desktop binary crate (`myapp-desktop`)
│   │   ├── Cargo.toml
│   │   ├── build.rs                                # Build metadata, version info, resource embedding/checks
│   │   └── src/
│   │       ├── main.rs                             # Fast CLI flags (--version, --help, --doctor, --disable-gpu), safe-mode boot, GPUI entry
│   │       ├── app_bootstrap.rs                    # Service wiring, tokio runtime bridge, policy & GPU safe-mode evaluation
│   │       ├── actions.rs                          # Typed GPUI actions & keymap registration
│   │       ├── router.rs                           # Route parsing/navigation, shell selection (app/admin/partner), deep links
│   │       ├── window_manager.rs                   # Main & secondary windows, single-instance lock, window bounds persistence
│   │       ├── watchdog.rs                         # Main-thread stall detector & crash-loop safe-mode guard
│   │       ├── viewmodels/
│   │       │   ├── mod.rs
│   │       │   ├── shell_vm.rs
│   │       │   ├── identity_vm.rs
│   │       │   ├── projects_vm.rs
│   │       │   ├── funnels_vm.rs
│   │       │   ├── campaigns_vm.rs
│   │       │   ├── tenants_vm.rs
│   │       │   ├── usage_billing_vm.rs
│   │       │   └── settings_policy_vm.rs
│   │       └── views/
│   │           ├── mod.rs
│   │           ├── app_shell.rs                    # Top bar, sidebar nav, tenant/role switcher, sync/realtime badge, status host
│   │           ├── login_view.rs
│   │           ├── projects_view.rs
│   │           ├── funnels_view.rs
│   │           ├── campaigns_view.rs
│   │           ├── tenants_view.rs
│   │           ├── usage_billing_view.rs
│   │           └── settings_policy_view.rs
│   └── xtask/                                      # Dev/CI automation crate (contract checks, codegen checks, packaging helpers)
│       ├── Cargo.toml
│       └── src/
│           └── main.rs
├── packaging/
│   ├── windows/
│   │   ├── wix/                                    # WiX MSI installer definitions & per-machine/user options
│   │   ├── winget/                                 # WinGet manifest templates
│   │   ├── scoop/                                  # Scoop manifest templates
│   │   └── signing/                                # Authenticode / cloud signing scripts
│   ├── macos/
│   │   ├── Info.plist.template                     # Bundle ID, URL schemes, LSMinimumSystemVersion, metadata
│   │   ├── Entitlements.plist                      # Hardened runtime entitlements (minimal required set)
│   │   ├── dmg/                                    # DMG creation & layout scripts
│   │   ├── pkg/                                    # .pkg installer & MDM deployment scripts
│   │   └── signing/                                # codesign, notarytool & stapler scripts
│   └── linux/
│       ├── deb/                                    # DEBIAN/control, postinst/prerm, desktop entry, icons
│       ├── rpm/                                    # RPM spec file & packaging scripts
│       ├── flatpak/                                # Flatpak manifest & permissions
│       ├── appimage/                               # AppImage packaging & desktop integration
│       └── policy/                                 # Sample /etc/<app>/policy.json
├── scripts/
│   ├── ci-check.sh                                 # Format, clippy, architecture checks, unit & contract tests
│   ├── build-target.sh                             # Target-specific release build & artifact bundling
│   ├── sign-artifacts.sh                           # OS-specific signing & notarization pipeline script
│   ├── make-update-manifest.sh                     # Generates & Ed25519-signs release manifest
│   └── run-e2e.sh                                  # Runs E2E & platform test suites across Linux/macOS/Windows
├── tests/
│   ├── _platform/
│   │   ├── architecture/                           # Crate boundary, forbidden-import & OS-isolation tests
│   │   ├── contracts/                              # Schema validation, route/permission/error contract tests
│   │   ├── realtime/                               # SSE, WebSocket, polling, reconnect, dedup & burst tests
│   │   ├── storage/                                # SQLite migrations, corruption recovery, outbox & file-lock tests
│   │   ├── policy/                                 # Managed policy precedence, locked keys & kill-switch tests
│   │   ├── updater/                                # Ed25519 signature, SHA-256, downgrade & rollback tests
│   │   ├── security/                               # Path traversal, URL/deep-link allowlists, redaction & fuzzing
│   │   └── perf/                                   # Startup, frame/list virtualization, memory soak & burst benchmarks
│   ├── identity/
│   │   └── desktop-gpui/
│   │       ├── unit/
│   │       ├── integration/
│   │       ├── contract/
│   │       └── e2e/
│   ├── funnels/
│   │   └── desktop-gpui/
│   │       ├── unit/
│   │       ├── integration/
│   │       ├── contract/
│   │       └── e2e/
│   ├── projects/
│   │   └── desktop-gpui/
│   │       ├── unit/
│   │       ├── integration/
│   │       ├── contract/
│   │       └── e2e/
│   ├── campaigns/
│   │   └── desktop-gpui/
│   │       ├── unit/
│   │       ├── integration/
│   │       ├── contract/
│   │       └── e2e/
│   ├── tenants/
│   │   └── desktop-gpui/
│   │       ├── unit/
│   │       ├── integration/
│   │       ├── contract/
│   │       └── e2e/
│   ├── usage_billing/
│   │   └── desktop-gpui/
│   │       ├── unit/
│   │       ├── integration/
│   │       ├── contract/
│   │       └── e2e/
│   └── settings_policy/
│       └── desktop-gpui/
│           ├── unit/
│           ├── integration/
│           ├── contract/
│           └── e2e/
├── docs/
│   ├── adr/                                        # ADR-0001 .. ADR-0012+
│   ├── support-matrix.md                           # Active OS/arch/display/packaging support matrix
│   ├── admin-guide.md                              # Enterprise deployment, policies, mirrors, air-gapped setup
│   ├── permissions-register.md                     # Permission catalog & server/UX responsibility matrix
│   └── runbooks/                                   # Rollback, key compromise, GPU crash loop, outage, CVE response
└── .github/
    └── workflows/
        ├── pr-ci.yml                               # Fast checks, lint, unit, integration, contract, architecture
        ├── cross-os-build.yml                      # Linux, macOS, Windows build matrix & packaging
        ├── e2e-and-perf.yml                        # E2E workflows, realtime/storage/updater suites & perf checks
        └── release.yml                             # Signed release artifacts, SBOM, update manifest & staged rollout
```

---

## 7. Contracts, Generated SDK, Services & Backend Integration

### 7.1 Shared Contracts (`contracts/v1/` + `crates/app_contracts`)

Every boundary across the client and backend relies on versioned contracts:

* **Error Taxonomy (`error-taxonomy.json`):** Maps backend error codes and HTTP
  statuses into normalized client error categories (`Unauthenticated`, `Forbidden`,
  `NotFound`, `Conflict`, `Validation`, `RateLimited`, `Network`, `Server`,
  `UpgradeRequired`) along with retryability and UI status mappings.
* **Permissions Catalog (`permissions.json`):** Defines canonical permission
  identifiers (`module.resource.action`). The UI uses them to tailor visible
  controls and explain `Forbidden` states (`required_permission`), while the
  backend performs the actual authorization decision.
* **Routes & Deep Links (`routes.json`):** Defines canonical paths
  (`/{user_type}/{module}/{resource}[/{id}[/{subresource}]]`), allowed
  `user_type` values (`app`, `admin`, `partner`), and deep-link URI rules.
* **Realtime Events (`realtime-events.schema.json`):** Defines versioned
  envelopes (`version`, `event_id`, `topic`, `occurred_at`, `sequence`,
  `payload`) and domain events (`lead.stage_updated`, `project.status_changed`,
  `session.revoked`, `policy.updated`, `resync_required`).
* **Managed Policy (`policy.schema.json`):** Defines allowed keys, types,
  constraints, and default values for enterprise configuration.
* **Update Manifest (`update-manifest.schema.json`):** Defines release version,
  channel, minimum supported client version, rollout cohort/percentage,
  per-target artifact URLs/SHA-256 digests/sizes, and Ed25519 signature.

### 7.2 Generated SDK & Middleware Pipeline (`crates/sdk`)

The `sdk` crate wraps HTTP calls over `reqwest` and `tower` middleware with a
deterministic execution pipeline:

1. **Host & Scheme Guard:** Rejects endpoints outside configured base URLs /
   enterprise allowlists and enforces HTTPS (except explicit local loopback in
   development/test configurations).
2. **Correlation & Client Headers:** Attaches `X-Correlation-Id` per request/
   operation, `X-Request-Id`, and `X-Client: desktop-gpui/<version> (<os>; <arch>)`.
3. **Tenant Context:** Attaches `X-Tenant-Id` when an active tenant is selected,
   and validates tenant consistency on responses.
4. **Authentication & Single-Flight Refresh:** Injects `Authorization: Bearer <token>`
   from the in-memory session state. On `401 Unauthorized`, coordinates a
   single-flight refresh attempt rather than spawning N concurrent refreshes,
   replaying the request once if refresh succeeds or transitioning to
   unauthenticated if refresh fails.
5. **Idempotency:** Attaches `Idempotency-Key` on mutating requests (`POST`,
   `PUT`, `PATCH`, `DELETE` / action endpoints) so retries and outbox replays
   do not duplicate side effects.
6. **Bounded Retries with Jitter:** Retries transient transport errors, `429 Too
   Many Requests` (honoring `Retry-After` headers), and `5xx` responses on
   idempotent operations with exponential backoff + jitter and explicit total
   timeout/cancellation bounds.
7. **Error Normalization:** Converts non-2xx responses and network failures into
   typed `AppError` values, surfacing `UpgradeRequired` when the server/gateway
   indicates the client version is below `min_supported_version`.

### 7.3 Long Operations, Pagination & Offline Outbox

* **Asynchronous `202 Accepted` Jobs:** Track operation IDs in state/storage;
  poll with capped backoff or listen to realtime operation events until a
  terminal state (`succeeded`, `failed`, `cancelled`), allowing the user to
  navigate elsewhere and return.
* **Cursor Pagination:** Use cursor-based paging for large lists, streaming or
  windowing results rather than loading unbounded pages into memory.
* **Local Read Cache + Outbox:** Cache read entities with timestamps/ETags so
  screens can render cached data quickly (`stale-while-revalidate`) when
  offline or on slow links. Queue offline or retryable mutations in an
  `OutboxStore` with `Idempotency-Key`, process them in order per entity when
  connectivity returns, and surface conflicts (`409` / version mismatch)
  explicitly in the ViewModel so the user can resolve or reload.

---

## 8. Navigation, Routes, Deep Links, Multi-Window & Single-Instance Lifecycle

### 8.1 Route Grammar & Experience Shells

Routes follow the shared URL grammar (`/{user_type}/{module}/{resource}/...`):

* `/{user_type}/projects` and `/{user_type}/projects/{project_id}`
* `/{user_type}/funnels` and `/{user_type}/funnels/leads/{lead_id}`
* `/{user_type}/campaigns` and `/{user_type}/campaigns/{campaign_id}`
* `/admin/tenants` and `/admin/tenants/{tenant_id}/users`
* `/admin/usage` and `/admin/billing`
* `/settings` and `/settings/diagnostics`

`user_type` (`app`, `admin`, `partner`) determines navigation chrome, available
routes, and route guards (`RequireAuthenticated`, `RequireUserType`,
`RequirePermissionHint`), while the backend enforces actual authorization.

### 8.2 Deep Links & Single-Instance Enforcement

* **Single Instance:** Enforce a single running instance per user profile/OS
  session via a lock/IPC mechanism. When a second instance launches with CLI
  arguments or a custom protocol URI (e.g., `myapp://app/funnels/leads/123`),
  forward the arguments/URI to the existing instance and exit the duplicate
  process cleanly.
* **Deep-Link Validation:** Treat every incoming deep link as **untrusted external
  input**. Parse with a strict URI parser, verify scheme and host/path allowlists,
  validate ID formats and string lengths, strip unexpected query/control
  characters, and never trigger destructive or state-changing actions
  automatically without an authenticated session and explicit user confirmation
  where required.
* **Multi-Window Discipline:** Prefer a single primary application window with
  routed views and modal/drawer panels for most workflows. Only open secondary
  windows (e.g., detached inspector, settings, or diagnostics window) when
  needed, persist window bounds safely (clamping to active display geometry so
  disconnected monitors never place windows off-screen), and drop/clean up
  windows on close.

---

## 9. Authentication, Session Lifecycle & OS Secret Storage

### 9.1 Authentication Flows

1. **OAuth 2.0 Authorization Code + PKCE (RFC 8252):** Default interactive login
   flow. Generates a cryptographic `code_verifier` and `code_challenge` (S256)
   plus a high-entropy `state` parameter, launches the **system browser** (never
   an embedded webview for third-party identity providers), listens on a local
   loopback port (`127.0.0.1` with short timeout) or handles a registered
   callback URI, validates `state` strictly, exchanges the code for tokens, and
   clears transient auth state.
2. **Device Authorization Grant (RFC 8628):** Supported for environments where
   opening a local browser or receiving a loopback callback is restricted or
   inconvenient (remote desktop sessions, VMs, locked-down workstations).
   Displays the verification URI and user code clearly (with copy action) and
   polls the token endpoint respecting `interval` and `slow_down` responses
   until authorized, denied, or expired.
3. **Service / CI Tokens:** In automated/headless test or CI environments, allow
   scoped non-interactive credentials via environment variables or explicit test
   fixtures—never hardcoded in source or committed files.

### 9.2 Token & Secret Handling Rules

* Keep active access tokens in memory inside the auth/session service and wipe
  them on sign-out, session revocation, or optional idle lock.
* Persist refresh tokens or long-lived secrets **only** in the OS keyring/
  keystore via `SecretStorePort` (`crates/services/src/keyring_store.rs`).
* Never write tokens, authorization codes, PKCE verifiers, or bearer headers
  into `tracing` logs, error messages, crash dumps, or `myapp bug-report`
  archives.
* If the OS keyring service is unavailable or locked on a headless/minimal
  Linux desktop, surface a clear, non-fatal diagnostic in `myapp doctor` and
  guide the user rather than silently writing plaintext tokens to disk.

---

## 10. Realtime Transports (SSE, WebSocket, Polling) & Offline/Outbox Sync

### 10.1 Transport-Agnostic Realtime State Machine

All realtime transports (`SSE`, `WebSocket`, `Polling`) feed a shared state
machine in `core_application`:

```text
  [Disconnected] ──(start / network up)──► [Connecting]
        ▲                                        │
        │                                  (connected)
        │                                        ▼
  [PolicyOff / AuthRequired] ◄──(fatal)── [Streaming] ──(drop / error)──► [Reconnecting (backoff + jitter)]
                                                │                                   │
                                          (sequence gap)                      (retry budget / probe)
                                                ▼                                   ▼
                                          [Resyncing] ────────────────────► [Streaming / Polling Fallback]
```

### 10.2 Key Realtime Engineering Requirements

* **Server-Sent Events (SSE):** Stream over HTTP with `Accept: text/event-stream`,
  `Authorization` header, and `Last-Event-ID` on reconnect. Parse lines/events
  incrementally with `CR`/`LF`/`CRLF` normalization, respect server `retry`
  intervals (within safe bounds), enforce maximum event/line sizes to prevent
  memory exhaustion, and use read timeouts compatible with server heartbeats.
* **WebSocket:** Support authenticated handshake/subprotocol negotiation,
  ping/pong or application heartbeats to detect half-open connections quickly,
  maximum frame size limits, and strict JSON schema validation on incoming
  messages.
* **Deduplication & Gap Recovery:** Track seen `event_id`s (bounded LRU/ring
  buffer) and per-topic sequence numbers. If a gap is detected or the server
  emits `resync_required`, trigger a snapshot/list refresh for affected topics
  rather than silently missing state changes.
* **Frame Coalescing & Backpressure:** High-frequency updates (e.g., live
  metrics or rapid item updates) coalesce per entity/topic on a short cadence
  (e.g., 16–33 ms) before notifying GPUI views, preventing UI thread flooding
  under burst traffic.
* **Graceful Degradation:** Respect `RealtimeMode` (`auto`, `websocket`, `sse`,
  `polling`, `off`) from managed policy and user settings. Polling fallback
  works seamlessly when SSE/WebSocket is blocked by corporate proxies or
  firewalls.

---

## 11. Local Persistence, Migrations, Caching & Multi-Process Locking

### 11.1 SQLite Design (`crates/services/src/sqlite_store.rs`)

* Enable **WAL (Write-Ahead Logging)** mode, foreign keys (`PRAGMA foreign_keys = ON`),
  and sensible busy timeouts so concurrent reads and writes behave predictably.
* Run **versioned, forward-only migrations** at startup inside transactions,
  verifying schema version state and backing up the database before applying
  schema changes.
* Scope or index cached entities by `tenant_id` / `user_id` so switching tenants
  or signing out can cleanly purge tenant-scoped cache rows without cross-tenant
  bleed.
* Handle database corruption gracefully: log a diagnostic event, quarantine/back
  up the corrupt file if possible, recreate a clean database, and trigger a
  fresh server resync so the user is never stuck with a permanently broken app.

### 11.2 Multi-Process Locking & Atomic Writes

* Multiple processes (e.g., main app, CLI/diagnostic subcommand, updater, or
  concurrent test runs) may touch state/cache/config directories. Use file
  locks (`fs4` / `fd-lock`) around critical sections and **atomic write-and-rename**
  (write to a temporary file in the same directory, flush/sync, then rename
  atomically) for configuration and manifest files.

---

## 12. Platform Adapters: macOS, Linux (Wayland/X11) & Windows

All OS-specific logic is isolated in `crates/platform/src/{macos,linux,windows}/`
behind clean Rust traits in `crates/platform/src/traits.rs`.

### 12.1 macOS Adapter (`platform/macos/`)

* **Paths:** Resolve user application support, cache, log, and preferences
  directories cleanly (`~/Library/Application Support/...`, `~/Library/Caches/...`,
  `~/Library/Logs/...`) and read managed preferences where deployed by MDM.
* **Windowing & Rendering:** Integrate with macOS window chrome, Retina scaling,
  text input/IME, and Metal rendering; support `Cmd` keybindings alongside
  logical action bindings.
* **Signing & Notarization Readiness:** Ensure bundle identifiers, `Info.plist`
  keys (`LSMinimumSystemVersion`, URL schemes), and entitlements support
  Developer ID signing, hardened runtime, and Apple notarization.

### 12.2 Linux Adapter (`platform/linux/`)

* **XDG & Paths:** Follow XDG Base Directory conventions (`XDG_CONFIG_HOME`,
  `XDG_DATA_HOME`, `XDG_CACHE_HOME`, `XDG_STATE_HOME`, `XDG_RUNTIME_DIR`) with
  sensible defaults, and read `/etc/<app>/policy.json` for system-managed
  policy.
* **X11 and Wayland:** Detect and test both **X11** and **Wayland** sessions
  explicitly. Account for differences in window decorations, fractional scaling,
  clipboard/primary selection, IME (`ibus`/`fcitx`), global shortcuts, and
  xdg-desktop-portal availability.
* **Desktop Integration:** Provide `.desktop` entry, icon sizes, MIME/URI
  handler registration, and autostart desktop entry management.

### 12.3 Windows Adapter (`platform/windows/`)

* **Paths & Policy:** Resolve `%APPDATA%`, `%LOCALAPPDATA%`, and `%PROGRAMDATA%`
  safely; support `%PROGRAMDATA%\<App>\policy.json` and Windows Registry
  policies (`HKLM\SOFTWARE\Policies\...` / `HKCU\...`).
* **Running Executable Lock:** Windows prevents overwriting an actively running
  `.exe` in place. Stage downloaded updates in a staging directory and perform
  the swap on restart or via an out-of-process updater step, cleaning up old
  staged binaries reliably.
* **Shells, Paths & Encodings:** Handle drive letters, UNC paths, long-path
  conventions where applicable, reserved DOS device names (`CON`, `PRN`, `AUX`,
  `NUL`, `COM1..9`, `LPT1..9`), and argument passing without shell-injection
  hazards.

---


---

> Continues in [`PLAYBOOK_DESKTOP_GPUI_PART3-codex.md`](PLAYBOOK_DESKTOP_GPUI_PART3-codex.md).
