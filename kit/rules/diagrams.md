---
paths:
  - "docs/architecture/**"
  - "src/**"
  - "app/**"
  - "crates/**"
  - "internal/**"
  - "cmd/**"
  - "packages/**"
---

# Architecture diagrams: Archify

Architecture, workflow, sequence, data-flow, lifecycle, ERD, class and tree
diagrams are generated with the **Archify** skill, never hand-drawn:

```bash
npx -y skills add tt-a1i/archify --skill archify --agent claude-code --global --copy --yes
```

- Output lives in `docs/architecture/<name>.<type>.html` plus its typed
  `<name>.<type>.json` source. Keep both and regenerate after a structural
  change (new slice, route, outbox path, deployment boundary, schema).
- Standard set for a product: `c4-containers` (system boundary),
  `services-slices` (modules and lint walls), `auth-sequence` and
  `auth-algorithm`, `outbox-sequence` and `outbox-algorithm`,
  `database-dataflow`, `runtime-lifecycle`.
- Source-backed only: cite file:line evidence; do not invent components. Update
  `docs/architecture/README.md` when the set changes.
- Diagrams are documentation: nothing under `docs/` is imported by the app and
  no build step depends on them.

# Optional: Terrain

Terrain (`sopaco/terrain`) is an optional engineering-environment tool: C4 docs,
an agent context pack, and `terrain env apply` for tooling. It is not part of
the default install. Evaluate it on one repository before adopting it (see
`PLAYBOOK_INSTALL.md` section 4.3); keep its generated `.terrain/` assets out of
the build and out of CI until the team adopts it.
