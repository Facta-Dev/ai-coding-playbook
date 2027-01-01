# Docs — the `<app>` GPUI desktop handbook

The handbook is the on-disk counterpart of
[`PLAYBOOK_DESKTOP_GPUI.md`](../PLAYBOOK_DESKTOP_GPUI.md). The playbook is
the **contract**; this directory is the **working reference** the team
keeps next to the code.

## The chapters

| Chapter | Covers | Playbook |
|---------|--------|----------|
| [00 — Overview and principles](00-overview-and-principles.md) | The scope, the nine core invariants, the GPUI reality check | §1-§2 |
| [01 — Platform support and budgets](01-platform-support-and-budgets.md) | The OS/arch matrix, the hardware profiles, the performance budgets | §3 |
| [02 — The GPUI execution model](02-gpui-execution-model.md) | Entities, views, elements, actions, the foreground thread | §4 |
| [03 — Hexagonal layers and MVVM](03-hexagonal-layers-and-mvvm.md) | The layer rules, the crate graph, the ViewModel contract | §5.1-§5.3 |
| [04 — Vertical slicing](04-vertical-slicing.md) | How one feature is sliced end to end | §5.4 |
| [05 — Workspace structure](05-workspace-structure.md) | The crate and directory layout | PART2 §6 |
| [06 — Contracts, SDK and services](06-contracts-sdk-and-services.md) | The shared shapes, the SDK, the services | §7 |
| [07 — Routing, deep links and windows](07-routing-deep-links-and-windows.md) | The route grammar, the deep-link allowlist, the window lifecycle | §8 |
| [08 — Auth and secret storage](08-auth-and-secret-storage.md) | The OIDC flows, the OS keyring, the redaction rules | §9 |
| [09 — Realtime and offline sync](09-realtime-and-offline-sync.md) | SSE, WebSocket, polling, the outbox | §10 |
| [10 — Storage, migrations and locking](10-storage-migrations-and-locking.md) | SQLite, the migrations, the multi-process lock | §11 |
| [11 — Platform adapters](11-platform-adapters.md) | The per-OS adapters and the `cfg` confinement | §12 |
| [12 — Security and supply chain](12-security-and-supply-chain.md) | The threat model, the memory-safety rules, the dependency policy | §13 |
| [13 — Enterprise policy and diagnostics](13-enterprise-policy-and-diagnostics.md) | The policy precedence, the kill switch, the diagnostics bundle | §14 |
| [14 — Observability and GPU safe mode](14-observability-and-gpu-safe-mode.md) | The structured logs, the crash recovery, the safe-mode boot | §15 |
| [15 — Packaging, signing and updates](15-packaging-signing-and-updates.md) | The per-OS installers, the signing, the signed update | §16 |
| [16 — Testing and CI](16-testing-and-ci.md) | The test tiers, the two-tier gate, the CI stages | §17-§18 |
| [17 — Playbooks and patterns](17-playbooks-and-patterns.md) | The enterprise patterns and the anti-patterns | §19-§21 |
| [18 — Glossary](18-glossary.md) | The vocabulary of the stack | — |

## Reference documents

- [Support matrix](support-matrix.md) — the per-release OS/arch support table
- [Admin guide](admin-guide.md) — the enterprise deployment and the policy
  installation
- [Permissions register](permissions-register.md) — the permission catalog and
  the server-vs-UX responsibility matrix
- [Data flows](data-flows.md) — the read path and the SDK/HTTP path, hop by
  hop

## Architecture decision records

- [ADR-0001 — Pin gpui to `=0.2.2` and commit `Cargo.lock`](adr/0001-gpui-pinned-version-and-lockfile.md)
- [ADR-0002 — Two-tier gate: the default is portable, the UI feature is optional](adr/0002-two-tier-gate-portable-default-ui-optional.md)
- [ADR-0003 — UI tests use the headless gpui harness, not real windows](adr/0003-headless-ui-tests-over-real-windows.md)

## How to read this handbook

The playbooks are the contract and are **consulted on demand**, never
`@`-imported. The routing rule is
[`.claude/rules/playbooks.md`](../.claude/rules/playbooks.md): it points at
the right playbook for the path you are editing.

A chapter here is a **working reference**: it records what the team decided
and why, in the shape the code uses. When a chapter and the playbook
disagree, the playbook is the contract — fix the chapter in the same change.
