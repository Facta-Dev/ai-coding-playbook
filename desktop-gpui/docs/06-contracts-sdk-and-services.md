# 06 — Contracts, SDK and services

The shared shapes, the SDK client, and the outbound adapters.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §7.

## The contracts

`contracts/v1/` holds the wire schemas, and `crates/contracts` holds the
Rust types derived from them.

| File | Holds |
|------|-------|
| `error-taxonomy.json` | the canonical error codes and their retry/UX classifications |
| `permissions.json` | the permission catalog (`module.resource.action`) |
| `routes.json` | the route grammar, the userTypes, the deep-link templates |
| `realtime-events.schema.json` | the SSE/WebSocket envelope and the domain events |
| `policy.schema.json` | the enterprise managed-policy schema |
| `update-manifest.schema.json` | the signed update manifest schema |

### The rules

- **A shape change is a version change.** The version bumps, the fixture of
  the previous version stays, and the migration is pure.
- **The schema decides.** When a schema and a Rust type disagree, the
  schema is the contract and the Rust type is the bug.
- **The client never hand-guesses.** The types are generated from, or
  validated against, the schemas.

### The error taxonomy

Every error carries a stable code, a retry classification and a UX
classification:

```text
code            the stable identifier the server and the client share
retryable       whether a retry can succeed
ux              how the surface renders it (a state, a toast, a dialog)
correlation_id  the id that ties the client report to the server log
```

The `ux` classification is what maps an error onto a `UiStatus`: a
forbidden error becomes `Forbidden`, an offline condition becomes
`Offline`, and everything else becomes `Error`. The mapping lives in one
place — the error mapper — not at each call site.

## The SDK client

The SDK client is an outbound adapter in `crates/services`. It owns:

- the **host allowlist** — a request to an unlisted host never leaves the
  process,
- the **request builder** — the path, the query, the headers,
- the **middleware pipeline**:
  - the bearer token injection,
  - the `X-Tenant-Id` header,
  - the `X-Correlation-Id` header,
  - the retry, bounded and idempotency-aware,
  - the idempotency key,
- the **error mapper** — the HTTP status and the problem body into an
  `AppError`,
- the **pagination helpers** — the page, the cursor, the stream.

**The token is attached in exactly one place.** It never reaches a view,
a view-model, a log line or a crash report. This is what makes the
redaction rule enforceable: there is one place where a secret exists.

## The services

| Service | Owns |
|---------|------|
| `sdk_adapter` | implements the repository ports over the SDK client |
| `auth_oidc` | the OAuth 2.0 PKCE loopback and the device-code flows, the refresh coordinator |
| `keyring_store` | the OS keyring adapter, and the capability/degraded-mode report |
| `sqlite_store` | the SQLite WAL store, the schema migrations, the cache and the outbox persistence |
| `fs_lock` | the cross-process advisory/exclusive file locking |
| `realtime_sse` / `realtime_ws` / `realtime_poll` | the transports, the parser, the backoff, the heartbeat |
| `policy_loader` | the layered policy reader: managed, then environment, then user, then defaults |
| `updater_service` | the Ed25519 verifier, the SHA-256 check, the staged swap, the rollback |
| `telemetry_service` | the redacted tracing subscriber, the rotating file logger, the opt-in OTLP |

## The keyring and the degraded mode

The secret lives in the OS keyring: the macOS Keychain, the Linux Secret
Service, the Windows Credential Manager.

When no keyring daemon is available, the store reports its **capability**
rather than silently falling back to a file. A degraded mode is visible to
the user and to the diagnostics bundle; a token written to a plaintext file
"just this once" is a credential leak with a friendly name.

## The policy loader

The precedence is strongest first:

```text
managed policy (locks keys) > environment > user > defaults
```

The loader returns the effective settings with their provenance and the
`locked_by_policy` flag, so the app can say "your administrator set this"
rather than "this is disabled".

## The updater

The updater verifies in this order, and stops at the first failure:

1. the **signature** over the manifest's canonical bytes,
2. the **hash** (SHA-256) over the downloaded artifact,
3. the **monotonicity** of the version against the running one.

Then it stages the new artifact, swaps on the next launch (a running
Windows `.exe` cannot be replaced in place), and keeps the previous
version until the new one has proven itself.
