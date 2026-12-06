---
name: release-readiness-web
description: "Compiles the <app> web release evidence bundle - checksums, SBOM, provenance, the a11y and performance reports, the approvals and the rollout log - and returns a READY or BLOCKED verdict."
division: core
---

# <app> Release Readiness Web skill

A reusable workflow that assembles the evidence a web release needs and
returns a verdict. An agent invokes this skill before a production deploy is
approved; the skill supplies the checklist and the verdict rule, the agent
supplies the evidence it actually has. The output is a table of evidence
items with their status and a single verdict.

## When to Activate

- A web release is about to be promoted to production.
- An approval is requested and the evidence bundle must be assembled.
- A release was blocked and the missing evidence must be named.

Do not activate for a preview deploy; a preview is protected, synthetic and
expiring, and carries a lighter bar.

## Core Principles

- The evidence is what the artifact carries, not what someone remembers. The checksums, the SBOM and the provenance are read from the sealed artifact.
- One artifact, promoted. The release checks that the candidate is the same bytes that passed the gates, not a rebuild.
- Every item is verified, missing or explicitly waived. Nothing is "assumed fine".
- A stale metric halts the release. Missing RUM or missing smoke output is a BLOCK, not a pass.
- The verdict is a function of the table, not of the mood.

## Rules

- No fabricated data: every evidence row cites the command or the file it came from; a missing item is reported as missing.
- Every claim needs a source: cite the file, the gate output or the report.
- Do not emit the final verdict as a fenced code block when raw output is expected - the output is raw structured prose.
- A missing SBOM, missing checksums, missing provenance verification or a missing smoke run is a BLOCK.
- An unapproved production environment, or a deploy path without OIDC, is a BLOCK.
- A red a11y or performance budget, or a regression against the baseline, is a BLOCK.
- A waiver is recorded with its name, its reason and its expiry; a silent waiver is a BLOCK.
- The skill never performs the deploy; it produces the verdict a human acts on.

## Research References

Provenance table, every claim in a finding needs a row.

| claim | source | year | link |
| --- | --- | --- | --- |
| The release evidence a web release must carry | `PLAYBOOK_DEVOPS_FRONTEND.md` section 14 | 2026 | local file |
| The release flow and the health gates | `PLAYBOOK_DEVOPS_FRONTEND.md` sections 8.1 and 8.3 | 2026 | local file |
| The seal output the evidence bundle carries | `scripts/seal-dist.sh` | 2026 | local file |
| The smoke probes that must pass | `scripts/smoke.sh` | 2026 | local file |
| The performance and a11y budgets | `PLAYBOOK_DEVOPS_FRONTEND.md` section 10 | 2026 | local file |
| The credential model and the protected production environment | `PLAYBOOK_DEVOPS_FRONTEND.md` sections 4 and 11 | 2026 | local file |

## Output Format

Raw structured prose - not a code fence:

```
### <app> web release readiness

Candidate: <version>+<commit> (artifact built once, promoted)

| evidence | status | source |
| --- | --- | --- |
| gate (make ci) | verified | <output> |
| evals | verified | <output> |
| checksums.sha256 | verified | dist/checksums.sha256 |
| sbom.cdx.json | verified | dist/sbom.cdx.json |
| provenance | verified | <attestation> |
| smoke (staging) | verified | <output> |
| a11y report | missing | no report attached |
| perf budget | verified | <report> |
| production approval | missing | environment has no required reviewers |

Blocking items:
  - a11y report is missing
  - the production environment has no required reviewers

Waivers:
  - none

Verdict: BLOCKED
```
