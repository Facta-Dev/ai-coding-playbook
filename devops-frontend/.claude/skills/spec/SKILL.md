---
name: spec
description: "Files a scoped, redaction-scanned issue for the <app> web deployment - the environment, the artifact, the host, the observable outcome, the acceptance criteria and the non-goals - before any plan or config exists."
division: core
---

# <app> Spec

A reusable workflow for writing the specification of a deployment change in the `<app>` web stack. The spec states the environment the change lands in, the artifact it touches, the host that serves it, the behaviour an operator will observe, and the acceptance criteria that will be tested. It is written before the plan and long before the code, and it is deliberately free of implementation detail: a spec that names files and functions is a plan wearing a spec's clothes.

## When to Activate

- A deployment request arrives with more than one reading, or an unclear boundary.
- A change touches the runtime config, the header policy, the cache policy or a host recipe.
- A new host, a new environment or a new release step is proposed.
- A reviewer asks what exactly is being changed before the plan is written.

Do not activate for a well-specified bug fix with an unambiguous expected behaviour - the failing test is the specification in that case.

## Core Principles

- Behaviour, not implementation. The spec describes what the operator observes and what the contract guarantees, not which file changes.
- The environment is part of the spec. "the cache policy changes" is not a spec; "the assets become immutable in production, behind the CDN, without a full purge" is.
- Acceptance criteria are testable. Each one names an observable outcome that a test or a probe can assert; "works well" is not a criterion.
- Non-goals are mandatory. The list of what this change deliberately does not do is what keeps the diff small and the review short.
- Open questions are surfaced, not guessed. A question the requester must answer is written as a question, and the plan waits for the answer.

## Rules

- Anti-hallucination: every claim about current behaviour cites the file that was read; nothing is asserted about the existing deployment that was not verified.
- Every claim needs a source: cite the local file for a repository behaviour and the playbook or the official documentation for a platform constraint.
- Do not emit the final spec as a fenced code block when raw output is expected - the spec is plain Markdown text.
- Never write a real secret, token, cookie value, host-specific customer data or personal identifier into a spec. Describe the shape, not the value.
- Every acceptance criterion maps to exactly one gate: `unit`, `artifact`, `architecture`, `script` or `smoke`.
- A spec with no non-goals is incomplete; a spec with no open questions must state that there are none.
- No implementation nouns in the acceptance criteria: no file names, no function names, no host account ids.

## Research References

Provenance table - every claim in a finding needs a row.

| claim | source | year | link |
| --- | --- | --- | --- |
| The nine rules and the artifact layout the spec must respect | `PLAYBOOK_DEVOPS_FRONTEND.md` | 2026 | local file |
| The cache policy per path class | `PLAYBOOK_DEVOPS_FRONTEND.md` section 5.1 | 2026 | local file |
| The security header baseline | `PLAYBOOK_SECURITY.md` | 2024 | local file |
| The test tiers and the gate surface | `PLAYBOOK_TESTS.md` | 2024 | local file |
| The host-portability rule and the SPA fallback contract | `PLAYBOOK_URLS.md`, `PLAYBOOK_FRONTEND.md` | 2024 | local file |
| The runtime config contract the spec may extend | `src/config.ts` | 2026 | local file |

## Output Format

The spec document, written to `docs/specs/<slug>.md` (the directory is created on demand). Plain Markdown - not a fenced block:

```
# Spec - <title>

## Status
draft | ready-for-plan | ready-for-implementation

## Context
What exists today, with the file that proves each claim.

## Environment
Where the change lands (preview | staging | production), the host, and
the artifact it modifies.

## Behaviour
The operator-visible outcome, described without naming a file or a function.

## Acceptance criteria
1. <observable outcome>
   Gate: unit | artifact | architecture | script | smoke
2. ...

## Non-goals
- <what this change deliberately does not do>

## Config surface
Whether the runtime config, the header policy, the cache policy or a host
recipe changes, and what a consumer must do to adopt it.

## Open questions
- <question> - needs an answer from: <requester>

## Risks
What could make this spec wrong, and what would reveal it early.
```

Summary line: `spec: <title> - N criteria, N non-goals, N open question(s) - verdict: READY | NEEDS-CLARIFICATION`.
