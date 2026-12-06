# contracts/ — the versioned cross-client schemas

These are the wire shapes. They are the shared source of truth for the
desktop client, any sibling client, and the server that implements them.

```text
contracts/
  v1/
    error-taxonomy.json          the canonical error codes and their
                                 retry/UX classifications
    permissions.json             the permission catalog (module.resource.action)
    routes.json                  the route grammar, the userTypes and the
                                 deep-link templates
    realtime-events.schema.json  the SSE/WebSocket envelope and the domain
                                 event schemas
    policy.schema.json           the enterprise managed-policy schema
    update-manifest.schema.json  the signed update manifest schema
  fixtures/                     the shared JSON fixtures for the contract
                                and the parity tests
```

## The rules

- **A version bump is a breaking change.** The shape changes; the version
  changes with it; the fixture of the previous version stays.
- **The client never hand-guesses a shape.** The Rust types in
  `crates/contracts` are derived from or validated against these schemas —
  they are not written independently and hoped to agree.
- **The schemas are the contract.** When a schema and a Rust type disagree,
  the schema decides which one is wrong.
- **The deep-link grammar is an allowlist.** `routes.json` names the schemes
  and the hosts; the parser in `crates/contracts/src/routes.rs` enforces it.
  A deep link is a remote command from another process — see the
  platform-boundary review.
