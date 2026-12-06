# tests/ — the multi-layer test tree

```text
tests/
  _platform/
    architecture/   the crate-boundary, forbidden-import and OS-isolation
                    assertions — the layer wall, asserted rather than
                    promised
    contracts/      the schema validation, the route, the permission and
                    the error-contract tests
    realtime/       SSE, WebSocket, polling, reconnect, dedup and burst
    storage/        the SQLite migrations, the corruption recovery, the
                    outbox and the file-lock tests
    policy/         the managed-policy precedence, the locked keys and the
                    kill-switch tests
    updater/        the Ed25519 signature, the SHA-256, the downgrade and
                    the rollback tests
    security/       the path traversal, the URL/deep-link allowlist, the
                    redaction and the fuzzing tests
    perf/           the startup, the frame and list virtualization, the
                    memory soak and the burst benchmarks
  <slice>/desktop-gpui/
    unit/           the pure rules of the slice
    integration/    the slice against its real adapters and fakes
    contract/       the slice against the shared schemas
    e2e/            the slice end to end, on a real session
```

The `_platform` tree is where the boundary and contract assertions live:
they are cross-cutting, they do not belong to any one slice, and they are
where the core invariants are enforced mechanically.

The per-slice tree mirrors the vertical slicing of the app — one directory
per slice, with the four tiers inside it. A test lives next to the tier it
belongs to, not next to the file it happens to exercise.
