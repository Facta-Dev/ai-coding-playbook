---
id: DESKTOP_GPUI_PART3
version: 1.0.0
status: active
last_reviewed: 2026-12-05
review_cadence_days: 30
owner: desktop + security
depends_on: [DESKTOP_GPUI]
---

# PLAYBOOK_DESKTOP_GPUI_PART3-codex.md — PLAYBOOK_DESKTOP_GPUI-codex.md — Cross-platform GPU-accelerated Rust desktop application playbook using GPUI (Windows · Linux · macOS) (part 3)

<!-- Generated from PLAYBOOK_DESKTOP_GPUI_PART3.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_DESKTOP_GPUI_PART3.md)
>
> Use `codex-ollama` or `codex-openai`. Route `crates/**`, `platform/**`, `contracts/**`, `tests/**` through `$recon` and record the applicable checks in `$spec-verify`.

> Part 3 of 4. Main entry: [`PLAYBOOK_DESKTOP_GPUI-codex.md`](PLAYBOOK_DESKTOP_GPUI-codex.md). Covers: 13. Security, Threat Model, Memory Safety & Supply Chain … 22. Definition of Done & Acceptance Checklists.

## 13. Security, Threat Model, Memory Safety & Supply Chain

### 13.1 Desktop Threat Model & Mitigations

| Threat | Attack Scenario | Mandatory Mitigations |
|---|---|---|
| **Malicious Deep Link / URL** | External link opens app with crafted URI or redirect | Strict URI allowlist & parser validation; reject untrusted schemes/hosts; require confirmation for actions |
| **Path Traversal / Arbitrary File Access** | Crafted filename or export/import path escapes target folder | Canonicalize paths (`dunce` / `std::fs::canonicalize`) and verify root containment before file I/O |
| **Command / Shell Injection** | External input passed into shell string | Avoid shell invocation when spawning processes; pass explicit argument arrays (`Command::args`) and validate inputs |
| **Token / Secret Exposure** | Secrets leaked in logs, temp files, or crash dumps | Store tokens in OS keyring/memory; run redaction filters on logs and diagnostics; never log headers/tokens |
| **Supply-Chain Compromise** | Malicious or vulnerable crate, build script, or GitHub Action | Commit `Cargo.lock`, build with `--locked`, audit with `cargo-deny`, pin action SHAs/versions, generate SBOMs |
| **Update Hijacking or Downgrade** | Attacker serves modified binary or old vulnerable build | Verify Ed25519 manifest signature, SHA-256 artifact digest, target match, and monotonic version (`version >= current` unless explicit rollback) |
| **Server-Side Authorization Bypass** | User tampers with local role/permission state | Treat client permission checks strictly as UX hints; enforce auth, tenant, RBAC, and ownership on the backend |
| **Denial of Service via Unbounded Data** | Huge SSE event, huge JSON payload, or 100k unvirtualized rows | Enforce payload/line size caps, bounded channels/caches, and virtualized UI rendering |

### 13.2 Rust Memory Safety & Hygiene

* Prefer safe Rust (`#![deny(unsafe_code)]` in `core_domain`, `core_application`,
  `app_contracts`, `sdk`, `ui_kit`, and `gpui_app` wherever possible). Where
  `unsafe` is required in `platform/` or FFI boundaries, keep it minimal,
  encapsulated behind safe abstractions, documented with explicit `// SAFETY:`
  invariants, and reviewed by security/platform owners.
* Avoid `.unwrap()` and `.expect()` in production code paths (`main`,
  services, adapters, views, async tasks); propagate typed errors with `Result`
  and `thiserror`.
* Enforce strict timeouts on all network requests, external process calls,
  and lock acquisitions to prevent hangs.

---

## 14. Enterprise Governance: Managed Policy, Kill Switch, Diagnostics & Audit

### 14.1 Policy Precedence & Locking

Effective configuration is computed deterministically by `PolicyResolver`:

1. **Managed Enterprise Policy** (OS-level policy file / Registry / MDM profile) — **highest precedence; locks governed keys**
2. **CLI / Environment Overrides** (where permitted by policy)
3. **User Configuration** (user settings file in config directory)
4. **Built-in Safe Defaults** — **lowest precedence**

When a setting is controlled by managed policy, the UI marks it as **Managed by
organization**, disables conflicting user edits, and displays the active policy
source in Settings and `myapp doctor`.

### 14.2 Enterprise Policy Keys

* `api_base_url` / `allowed_api_hosts`: Endpoint and host allowlist.
* `oidc_issuer` / `oidc_client_id`: Enterprise SSO identity provider settings.
* `realtime_mode`: `auto | websocket | sse | polling | off`.
* `updates_enabled`, `update_channel` (`stable | beta | canary`),
  `pinned_version`, `update_mirror_url`, `update_check_interval_minutes`.
* `kill_switch` & `disabled_features`: Emergency feature disablement or
  read-only enforcement.
* `telemetry_level` (`off | errors | standard`) & `crash_reporting_enabled`.
* `hardware_acceleration`: `auto | software_only`.
* `data_retention_days` & `session_idle_lock_minutes`.
* `support_contact_url` / `support_email`.

### 14.3 Diagnostics Bundle (`myapp doctor` & `bug-report`)

Provide a structured diagnostics command (`myapp doctor [--json]`) and an
in-app/CLI diagnostics exporter (`myapp bug-report`) that collects:

* App version, Git SHA, Rust/GPUI build metadata, OS/kernel/desktop session
  (X11/Wayland/macOS/Windows), and display/GPU mode.
* Active policy source summary and effective non-secret configuration.
* Auth session status (authenticated/expired/tenant—never tokens), cache/outbox
  counts, SQLite schema/integrity status, and realtime connection state.
* Redacted recent log tail and correlation IDs.

Every exported bundle runs through a **secret & PII redactor** and requires
explicit user action/confirmation before sharing.

---

## 15. Observability, Structured Logging, Crash Recovery & GPU Safe Mode

### 15.1 Structured Logging & Tracing

* Instrument services, use cases, and adapters with `tracing` spans and fields,
  propagating `correlation_id` across UI actions, SDK requests, realtime
  events, and storage operations.
* Write rotating log files (`tracing-appender`) under the platform log
  directory with file-count and size caps so logs cannot fill the user's disk.
* Keep telemetry **opt-in** and governed by `telemetry_level`. Never send raw
  user prompts, document bodies, tokens, or sensitive paths in telemetry.

### 15.2 Crash Recovery & GPU Safe Mode

GPU-accelerated desktop applications face driver bugs, Wayland/X11 compositor
quirks, and graphics resets in the wild. Implement a **GPU Safe Mode** guard:

1. **Startup Sentinel & Crash Counter:** Record a lightweight startup/health
   state marker (atomic write). If the application crashes during startup or
   experiences repeated graphics/renderer/process failures within a short window,
   automatically switch the next launch to **software/compatibility mode**
   (`hardware_acceleration = software_only` / safe render flags) and notify
   the user with a clear banner and option to re-test GPU acceleration.
2. **Explicit Override Flags:** Support `--disable-gpu` / `--software-rendering`
   and `--safe-mode` CLI flags plus a toggle in Settings/Policy so IT support
   can diagnose graphics issues immediately.
3. **Graceful Panic & Error Boundaries:** Install a controlled panic hook that
   logs panic metadata (without leaking secrets), writes a diagnostic crash
   record, and exits cleanly rather than hanging or corrupting state files.

---

## 16. Packaging, Code Signing, Notarization & Signed Self-Updates

### 16.1 Per-OS Packaging & Signing Requirements

| OS | Artifacts | Code Signing & Verification | Update & Fleet Delivery |
|---|---|---|---|
| **Windows** | `.msi` (WiX), signed `.zip`, optional Winget/Scoop/Chocolatey manifests | Sign `.exe`, `.dll` (if any), and `.msi` with **Authenticode** (enterprise/cloud HSM key + RFC 3161 timestamp); verify signature in CI | Enterprise MSI via Intune/GPO/SCCM; user/channel updates via signed manifest + staged binary swap |
| **macOS** | `.app` bundle, `.dmg`, `.pkg`, signed `.zip`, optional Homebrew cask | Sign with **Apple Developer ID**, enable **Hardened Runtime** with minimal entitlements, **notarize** via Apple notary service, and **staple** ticket onto `.dmg`/`.pkg` | MDM `.pkg` deployment or signed manifest + atomic `.app` update with rollback |
| **Linux** | `.deb`, `.rpm`, `.AppImage`, `.flatpak`, `.tar.gz` | Sign `.deb`/`.rpm` packages/repos (GPG), sign checksums/release bundles (`cosign` / `minisign` / GPG), generate SBOMs | `apt` / `dnf` repositories, Flatpak remotes, or signed manifest + atomic binary replacement |

### 16.2 Signed Self-Update Protocol

1. Fetch update metadata from the configured channel URL or enterprise
   `update_mirror_url`.
2. Parse and validate against `update-manifest.schema.json`.
3. Verify the **Ed25519 signature** over the canonical manifest payload using a
   trusted public key compiled/pinned into the binary.
4. Check `version` against current version and `min_supported_version`:
   **reject downgrades** unless an explicit administrative rollback operation
   is invoked.
5. Download the target OS/architecture artifact to a temporary staging
   directory and verify its **SHA-256 digest** and byte size before applying.
6. Keep a backup of the previous binary/version so `rollback` can restore it if
   post-update health checks fail.

---

## 17. Comprehensive Testing Strategy: Unit, Integration, Contract, E2E, Perf & Security

An enterprise GPUI application requires a multi-layered test suite across both
shared platform suites (`tests/_platform/`) and every vertical slice
(`tests/<slice>/desktop-gpui/`).

### 17.1 Test Layers

1. **Unit Tests (`unit/`):**
   * Pure domain entities, state transitions, validation rules, and outbox
     logic in `core_domain`.
   * Use cases in `core_application` tested with deterministic fakes from
     `ports::test_fakes` (fake clock, fake auth/token store, fake repo, fake
     realtime, fake policy).
   * ViewModel state transitions and `UiStatus` mappings (`loading`, `ready`,
     `empty`, `forbidden`, `not-found`, `offline`, `error`, `policy-blocked`).
2. **Integration Tests (`integration/`):**
   * `crates/sdk` tested against `wiremock` HTTP servers (auth header injection,
     `X-Tenant-Id`, `X-Correlation-Id`, single-flight 401 refresh & replay,
     `Idempotency-Key`, `Retry-After` on 429, 5xx retry/backoff, `UpgradeRequired`
     mapping).
   * `crates/services` tested with real temporary SQLite databases (forward
     migrations, corruption recovery, cache eviction, outbox replay +
     conflict handling), SSE/WebSocket mock streams, file locks, and policy
     loaders.
3. **Contract & Schema Tests (`contract/`):**
   * Validate `contracts/v1/*.json` schemas and fixtures (`tests/_platform/contracts/`).
   * Verify route builders, permission identifiers, error taxonomy mappings,
     and realtime event envelopes match shared fixtures.
4. **End-to-End Tests (`e2e/`):**
   * Test complete user and system workflows across slices (authentication
     PKCE/device-code flows, workspace/project/funnel/campaign/admin flows,
     deep-link handling, offline-to-online outbox sync, realtime event
     updates, policy lock/kill-switch behavior, and GPU safe-mode fallback).
   * Run both deterministic headless/controller E2E harnesses and OS-native
     GUI/integration E2E checks on Linux (X11 and Wayland, e.g., `xvfb-run` /
     headless compositor where available), macOS, and Windows.
5. **Performance & Soak Tests (`perf/`):**
   * Startup latency benchmarks, virtualized list/table frame/layout cost
     checks, realtime burst throughput/coalescing tests, and long-running
     memory/handle soak tests.
6. **Security & Property/Fuzz Tests (`security/`):**
   * Path containment and symlink/traversal tests, deep-link/URL scheme/host
     rejection tests, log/diagnostics secret-redaction assertions, Ed25519
     manifest tamper/downgrade rejection tests, and `proptest` / `cargo-fuzz`
     targets for parsers (SSE, deep links, routes, manifests, policy JSON).

---

## 18. CI/CD Pipelines, Release Engineering & Regulatory Compliance (CRA)

### 18.1 CI/CD Stages & Gates

* **PR Gate (`pr-ci.yml`):** `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, architecture & contract checks, unit & integration tests.
* **Cross-OS Build Matrix (`cross-os-build.yml`):** Builds release artifacts across Linux (`x86_64`, `aarch64`), macOS (`aarch64`, `x86_64`), and Windows (`x86_64`, `aarch64`) with `--locked`.
* **E2E & Perf Gate (`e2e-and-perf.yml`):** Executes slice E2E suites, realtime/storage/policy/updater suites, security tests, and performance checks, publishing artifacts/reports.
* **Release Gate (`release.yml`):** Runs on tagged/approved releases; signs binaries/packages per OS, notarizes/staples macOS artifacts, generates SBOMs (CycloneDX/SPDX) and checksums, builds and signs the Ed25519 update manifest, and supports staged rollout (`canary` → `beta` → `stable`) with rollback runbooks.

### 18.2 Vulnerability Handling & EU Cyber Resilience Act (CRA) Alignment

Because a commercial/enterprise desktop application is distributed software with
digital elements (verify legal applicability with counsel for your specific
jurisdictions and product terms):

* Maintain a clear security advisory & coordinated vulnerability disclosure
  process.
* Generate and retain a **Software Bill of Materials (SBOM)** covering Rust
  crates, native/system dependencies, and UI/graphics dependencies.
* Deliver timely security patches and maintain a documented security support
  lifecycle, including rapid response paths for critical vulnerabilities in
  dependencies or network/crypto layers.

---

## 19. Working with AI Coding Agents on a GPUI Codebase

When using AI coding agents (such as Codex CLI) to implement features or
refactors in this repository:

* **Enforce Architecture & Layer Rules:** Require agents to place domain logic
  in `core_domain`, orchestration/ports in `core_application`, external I/O in
  `services` or `platform`, and GPUI views/actions in `gpui_app` / `ui_kit`.
* **Respect GPUI Threading & Borrow Rules:** Instruct agents not to hold entity
  borrows across `.await`, not to block the UI thread with synchronous I/O, and
  to clean up subscriptions/cancellation tokens.
* **Require Tests & Contract Parity:** Every feature or bug fix must include
  corresponding unit/integration/contract/E2E tests and keep `contracts/v1/`
  and `docs/` synchronized.
* **Keep Credentials & Signing Material Out of Prompts/Logs:** Never paste real
  tokens, private signing keys, or production customer data into prompts,
  fixtures, or test logs.

---

## 20. Enterprise Patterns Catalog

1. **Headless Core + Thin GPUI Shell:** Keep business logic and use cases
   executable without opening a real GPU window so use cases and state machines
   can be tested rapidly and deterministically.
2. **Typed Action Bus + Centralized Keymap:** Route keyboard shortcuts, menu
   items, and command palette actions through typed GPUI `Action` structs
   handled cleanly by views/controllers.
3. **Explicit `UiStatus` Machine on Every ViewModel:** Model `loading`, `ready`,
   `empty`, `forbidden`, `not-found`, `offline`, `error`, and `policy-blocked`
   explicitly so views never render ambiguous blank screens or raw panics.
4. **Single-Flight Auth Refresh + Idempotent Outbox:** Prevent thundering-herd
   token refreshes on `401` and attach `Idempotency-Key`s to mutations so
   retries and offline sync never double-apply changes.
5. **Realtime Coalescing + Gap Resync:** Coalesce high-rate SSE/WebSocket
   events before UI updates and fall back to polling or explicit resync on
   sequence gaps or disconnects.
6. **Atomic File Writes + Advisory File Locks:** Write config, state, and
   manifest files via temp-file + rename under file locks so concurrent
   processes never observe partial writes.
7. **Workspace/Path Containment & URI Allowlists:** Canonicalize and verify
   paths against allowed roots; validate all external URLs and deep links
   against strict scheme/host/route rules.
8. **GPU Safe Mode + Automatic Fallback:** Detect startup/graphics crash loops
   and provide `--disable-gpu` / policy controls so users on problematic GPUs
   or drivers can still operate the app.
9. **Staged Self-Update with Ed25519 Manifests & Rollback:** Verify signatures,
   hashes, and monotonic versions before applying updates, and keep a rollback
   path ready.
10. **Redacted Diagnostics Bundle (`doctor` + `bug-report`):** Bundle version,
    environment, policy, health, and recent log info with automatic secret
    redaction for rapid enterprise support.

---

## 21. Anti-Patterns Catalog (Reject in Code Review)

1. **Business Logic or HTTP/SQL Inside GPUI `render()`:** Calling network APIs,
   reading files, or running heavy loops inside `impl Render` causes frame
   drops, stutters, and untestable UI code.
2. **Double-Borrow / Re-Entrant Entity Mutation:** Mutating the same entity
   re-entrantly or holding references across `.await` points triggers runtime
   panics or stale state.
3. **Leaked Subscriptions or Unbounded Background Tasks:** Spawning tasks or
   attaching observers without storing `Subscription`s or `CancellationToken`s
   causes memory growth and updates to closed views.
4. **Unvirtualized Huge Lists:** Rendering tens of thousands of rows or log
   lines without virtualization degrades layout and GPU frame times.
5. **Client-Side Permission Bypass Thinking:** Hiding a button in GPUI is UX,
   not security—never trust client UI state as authorization, and always
   handle `403 Forbidden` (`required_permission`) cleanly.
6. **Secrets in Config, CLI Args, or Logs:** Writing tokens, client secrets,
   or private keys to JSON/TOML files, command-line arguments, or `tracing`
   logs is a critical security defect.
7. **Raw String Interpolation into Shell Commands:** Building shell command
   strings with untrusted input invites command injection; use argument arrays
   and safe APIs.
8. **Unvalidated Deep Links or Path Traversal:** Accepting arbitrary file paths
   or deep-link targets without canonicalization and allowlists enables local
   file/navigation abuse.
9. **Unsigned or Non-Monotonic Updates:** Applying update archives without
   Ed25519 manifest verification, SHA-256 checks, or downgrade protection
   exposes users to supply-chain attacks.
10. **Linux Wayland/X11 or Windows Executable-Lock Blindness:** Assuming macOS
    behavior everywhere—ignoring Linux Wayland vs. X11 differences or trying
    to overwrite a locked `.exe` on Windows—breaks production rollouts.
11. **Swallowing Errors with `.unwrap()` in Production Paths:** Panicking on
    unexpected network, file, or parse errors crashes the desktop app instead
    of surfacing a recoverable `UiStatus::Error`.
12. **Unpinned or Drifting Framework/Crate Versions:** Leaving `gpui` or critical
    security/network crates unpinned leads to broken builds or unpatched CVEs.

---

## 22. Definition of Done & Acceptance Checklists

### 22.1 Feature / Slice Definition of Done

* [ ] Feature lives in its vertical slice (`core_domain`, `core_application`,
  `services`, `viewmodels`, `views`) with zero layer-boundary violations.
* [ ] All `UiStatus` states (`loading`, `ready`, `empty`, `forbidden`,
  `not-found`, `offline`, `error`, `policy-blocked`) are handled cleanly.
* [ ] Uses `crates/sdk` and `crates/app_contracts` with `X-Correlation-Id`,
  `X-Tenant-Id`, and `Idempotency-Key` (for mutations) where applicable.
* [ ] Works properly when realtime is active, degraded to polling, or offline
  (with outbox/resync behavior verified).
* [ ] Honors managed enterprise policy locks and kill-switch/feature-flag rules.
* [ ] Has unit, integration, contract (as needed), and E2E tests passing in CI.
* [ ] Logs include `correlation_id` and redact sensitive data.

### 22.2 Release Readiness Checklist

* [ ] `Cargo.lock` committed and `cargo build --locked --release` succeeds on
  Linux, macOS, and Windows targets.
* [ ] `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo deny check`, unit, integration, contract, E2E, and perf tests pass.
* [ ] Platform artifacts are signed (Authenticode / Apple Developer ID +
  notarization & stapling / Linux package & release signatures) and verified.
* [ ] SBOM, checksums, and Ed25519-signed update manifest are generated and
  verified.
* [ ] Rollback procedure, runbooks, and `docs/support-matrix.md` are up to
  date for the release.

---


---

> Continues in [`PLAYBOOK_DESKTOP_GPUI_PART4-codex.md`](PLAYBOOK_DESKTOP_GPUI_PART4-codex.md).
