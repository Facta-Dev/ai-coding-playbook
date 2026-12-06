---
name: release-prep
description: "Prepares the <app> web release - the green gate evidence, the version and commit, the checksums, the SBOM, the approvals and the rollout log - as an evidence bundle, without publishing, deploying or committing on its own."
division: core
---

# <app> Release Prep

A reusable workflow for preparing a release of the `<app>` web deployment. The skill assembles the evidence a reviewer needs - the gate output, the artifact identity, the checksums, the SBOM, the approvals and the rollout plan - and drafts the pull request body. It never publishes, never pushes, never merges and never deploys: those are human actions on a repository the agent does not own, and a production deploy from a laptop is an anti-pattern in its own right.

## When to Activate

- The user asks to ship, release or open a pull request for the web deployment.
- A change set is complete and every gate is green, and the release preparation is the remaining work.
- A release needs the evidence bundle assembled for an approval.

Do not activate for an ordinary commit in the middle of a change, and do not activate to bypass a red gate - a failing gate stops the release, it does not annotate it.

## Core Principles

- The gate output is the evidence. The release notes quote the actual `make ci` and `pnpm run evals` results from this session, not a recollection of an earlier run.
- The artifact identity is stated. The version and the commit come from `dist/version.json`, which the seal produced from the real build.
- The artifact is the same one. The release promotes a single sealed artifact across environments; it never rebuilds for production.
- The deploy surface is declared. The host, the environment, the cache and header policy and the credential model are called out, because a reviewer must see them without opening the diff.
- The agent prepares; the human publishes. No tag is pushed, no release is published and no production deploy is performed by this workflow.

## Rules

- No fabricated data: the gate results, the commit hashes and the version come from commands actually run in this session, or the release stops with a named missing step.
- Every claim needs a source: cite the command whose output supports each statement in the pull request body.
- Do not emit the final pull request body as a fenced code block when raw output is expected - it is plain Markdown to be pasted.
- Never commit a lockfile drift: `pnpm-lock.yaml` is committed and the release includes it unchanged.
- Never force-push and never push to a shared branch without the user's explicit instruction.
- If a gate is red, stop and report which gate failed and its output; do not ship a known-red build.
- The changelog entry describes the operator-visible change only; internal refactors are listed as housekeeping, not as features.
- Do not include secrets, tokens, customer identifiers or environment values in the pull request body.

## Research References

Provenance table - every claim in a finding needs a row.

| claim | source | year | link |
| --- | --- | --- | --- |
| The release evidence a web release must carry | `PLAYBOOK_DEVOPS_FRONTEND.md` section 14 | 2026 | local file |
| The release flow and the rollout order | `PLAYBOOK_DEVOPS_FRONTEND.md` section 8.1 | 2026 | local file |
| The gates that must be green before a release | `Makefile`, `package.json` | 2026 | local file |
| The template verifies itself by staging a renamed copy and running every gate on it | `scripts/verify-template.sh` | 2026 | local file |
| The seal output that identifies the artifact | `scripts/seal-dist.sh` | 2026 | local file |
| The rollback runbook the release must reference | `PLAYBOOK_DEVOPS_FRONTEND.md` Appendix H | 2026 | local file |

## Output Format

Raw structured prose plus a paste-ready pull request body. Not a fenced block:

```
### <app> release prep

Gate evidence (run in this session):
  make ci            -> <actual result>
  pnpm run evals     -> <actual result>
  seal-dist.sh       -> <actual result>

Artifact identity:
  version:   <from dist/version.json>
  commit:    <from dist/version.json>
  checksums: <from dist/checksums.sha256>
  sbom:      <from dist/sbom.cdx.json>

Deploy surface:
  host:          <host>
  environments:  preview -> staging -> production
  cache policy:  <path classes>
  credential:    <OIDC / protected environment>
  rollback:      <previous artifact, the switch, the purge>

CHECKLIST
  [ ] every gate green in this session
  [ ] the artifact was built once and is promoted, not rebuilt
  [ ] the checksums and the SBOM match the published bytes
  [ ] the production environment requires a reviewer
  [ ] the changelog entry written (operator-visible change only)
  [ ] pull request body reviewed by a human before publishing

--- pull request body ---

Title: <type>: <summary>

Body:
  What changed and why, in two or three sentences.
  The gates that were run and their result.
  The deploy surface: host, environments, cache and header policy.
  The operator-visible change, or "none".
  The risks and the rollback.

--- end pull request body ---

Next (human): review, merge, tag, approve the production environment and
deploy the sealed artifact.
```

Summary line: `release-prep: <version> - gates: N passed, N failed - verdict: READY | BLOCKED`.
