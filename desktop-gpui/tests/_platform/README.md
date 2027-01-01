# tests/_platform/ — the cross-cutting suites

These are the assertions that do not belong to any one slice. They are
cross-cutting, so they live here rather than under a slice.

## Where each suite actually lives

A Rust workspace compiles a test target from a file inside a package, so
the executable suites are crate-local. This directory is the MAP of them,
not a second copy.

| Area | Lives in | Asserts |
|------|-----------|---------|
| `architecture/` | `crates/contracts/tests/architecture.rs` | the crate wall, the feature gate, the mandatory lockfile pins |
| `contracts/` | `crates/contracts/src/*.rs` (unit) + `evals/tests/contracts.rs` | the schema shapes, the route grammar, the policy layers |
| `realtime/` | the services crate, with the feature crates | the SSE/WebSocket/polling transports, the dedup, the gap recovery |
| `storage/` | the services crate, with the feature crates | the migrations, the corruption recovery, the outbox, the file lock |
| `policy/` | `crates/contracts/src/policy.rs` | the four-layer precedence, the locked keys, the kill switch |
| `updater/` | the services crate, with the feature crates | the Ed25519 signature, the SHA-256, the downgrade refusal, the rollback |
| `security/` | the services crate, with the feature crates | the path traversal, the deep-link allowlist, the redaction |
| `perf/` | `perf/` in this directory | the startup time, the list virtualization, the memory soak, the burst |

The suites marked "with the feature crates" land with the crates that
carry the behaviour they test. A suite that cannot exist yet is not
written as a stub: a stub suite is a suite that passes without asserting
anything.

## The perf suite

`perf/` is the exception, because a performance budget is a script and not
a Rust test: it measures a built binary, and the budget is a wall-clock
number, not a boolean.

```bash
bash tests/_platform/perf/startup.sh --binary ./target/release/<app>
```

The budgets it enforces are the ones in
[docs/01 — Platform support and budgets](../../docs/01-platform-support-and-budgets.md).
