---
id: REA_PART2
version: 1.0.0
status: active
last_reviewed: 2026-12-27
review_cadence_days: 60
owner: security
depends_on: [REA]
---

# Evidence and handoff for integration reviews

[Scope and setup](PLAYBOOK_REA-codex.md)

## Evidence checklist

| Evidence | What to record |
| --- | --- |
| Scope | Approved project, build and platform |
| Expected behavior | Documented contract or acceptance criterion |
| Observation | Synthetic input, command, actual result and exit status |
| Verification | Reproducible test, environment and controls |
| Follow-up | Owner and an observable condition for closing the finding |

Keep unrelated data out of the result. Separate observed facts from inferred
behavior. Attach a minimal regression test for every accepted fix. Have an
independent reviewer reproduce it from the documented steps. Re-run the
project suite and record a final verdict with `$spec-verify`.

## Tool maintenance

Use `/plugins` and `/mcp` to identify installed versions and enabled servers.
Review sources and permissions after an upgrade. Retire unsupported entries
through their owning package manager with the operator's approval. The
Codex bootstrap leaves specialized analysis tools outside the default kit.
