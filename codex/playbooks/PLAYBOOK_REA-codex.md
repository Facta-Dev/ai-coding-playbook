---
id: REA
version: 1.0.0
status: active
last_reviewed: 2026-12-27
review_cadence_days: 60
owner: security
depends_on: []
---

# Reviewing a local integration with Codex

Use this edition for a read-only assessment of software you maintain.
Keep a record of the approved scope, inputs, expected interface behavior
and what the reviewer may share.

## 1. Prepare a reproducible example

Use a local fixture with synthetic data. Record its version, target platform,
build command and expected result. Prefer source, documented interfaces,
existing tests and release notes. Keep private binaries, dumps, credentials
and personal data outside the checkout and its indexes.

## 2. Select the model and tools

Use `codex-ollama` with an approved local model when the material must stay
on the machine. Verify the exact model first. The default cloud tag sends
requests to a remote service. Use `codex-openai` only for data approved
for that provider.

Inspect `/mcp` and `/hooks`. Enable only reviewed capabilities needed for the
task. Provide a minimal reproducer and a specific question about the code
or interoperability contract. Use `$recon` for source relationships.

## 3. Verify behavior

Compare the documented input and expected output with a local regression
test. Record observed values in redacted form. Link each finding to a source
location, public contract or fixture. Mark unconfirmed interpretations clearly.
Use [the evidence checklist](PLAYBOOK_REA_PART2-codex.md) for handoff.
