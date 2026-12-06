---
name: plan
description: "Writes the <app> deployment plan under docs/plans/ - the environment, the artifact, the host, the cache and header impact, the compatibility order, the rollback, the files, the risks, the tests and the gate commands."
division: core
---

# <app> Plan

A reusable workflow for producing the plan document of a deployment change in the `<app>` web stack. The plan is a sequence of gate-checked steps, not a wish list: each step names the files it touches, the order it must land in, and the command that proves it. The output is the plan document itself plus the ordered step list.

## When to Activate

- A deployment request needs to be broken into ordered steps before any change is written.
- A change touches more than one surface - the runtime config, the header policy, the cache policy, a host recipe or the pipeline.
- A change adds an environment, a host or a release step, and the ordering matters.
- A reviewer asks "what is the order here?" before approving the work.

Do not activate for a single-file, single-surface change that one engineer can sequence in their head - the plan for that is the diff.

## Core Principles

- Every step is verifiable. A step without a named gate command is not a step; "test it" is not a command.
- Order is part of the plan. The canonical policy changes first (`public/_headers`), then the host expressions, then the pipeline, then the documentation; the reverse order leaves the hosts briefly serving a different policy.
- The blast radius is stated up front: which surfaces are touched, which are deliberately not, and what a consumer must do to adopt the change.
- The rollback is part of the plan. Every deployment change names what a rollback looks like and how long it takes.
- The smallest correct change. The plan extends the existing seams - the existing template, the existing header file, the existing host recipe - instead of introducing a new mechanism.
- The plan ends at `make ci`. Typecheck, lint, test and build are the definition of done; a plan that stops earlier is incomplete.

## Rules

- Anti-hallucination: every file path in the plan must exist or be created by a named step; never cite a path that was not read.
- Every claim needs a source: cite the local file or playbook for a repository rule; cite the official documentation for a platform behaviour.
- Do not emit the final plan as a fenced code block when raw output is expected - the document is plain Markdown text.
- Each step names exactly one gate command, so a failure points at the step that caused it.
- A plan never proposes a per-environment rebuild, never a host SDK import in `src/`, and never a secret in the runtime config.
- A plan that changes the cache policy names the exact path class and what gets purged.
- A plan that changes the API surface states the compatibility order against the backend.
- Do not schedule work the request does not need: no speculative refactors, no future-proofing, no second abstraction.

## Research References

Provenance table - every claim in a finding needs a row.

| claim | source | year | link |
| --- | --- | --- | --- |
| The nine rules, the artifact layout and the anti-patterns | `PLAYBOOK_DEVOPS_FRONTEND.md` | 2026 | local file |
| The cache policy per path class and the purge rule | `PLAYBOOK_DEVOPS_FRONTEND.md` sections 5.1 and 5.3 | 2026 | local file |
| The build emits one artifact for every environment | `vite.config.ts`, `package.json` | 2026 | local file |
| The gate commands and what each one proves | `Makefile`, `package.json` | 2026 | local file |
| The enforced host-portability wall | `eslint.config.mjs` | 2026 | local file |
| The compatibility ordering with the backend | `PLAYBOOK_DEVOPS_FRONTEND.md` section 8.4 | 2026 | local file |

## Output Format

The plan document, written to `docs/plans/<slug>.md` (the directory is created on demand), then the ordered step list. Plain Markdown - not a fenced block:

```
# Plan - <title>

## Problem
One paragraph: what is broken or missing today and what changes for the user
or the operator.

## Environment
The environment, the host, the artifact and the blast radius.

## Constraints
The rules that bound the solution: build once, the cache classes, the
header policy, the credential model, the gates.

## Design
The chosen approach and the alternatives rejected, with the reason.

## Files
The files created and edited, with one line each.

## Cache and header impact
The path classes affected, what gets purged, and the compatibility order
against the backend.

## Rollback
The previous artifact, the switch back, what is purged and what is verified.

## Risks
What can go wrong, how it is detected, and what happens if it does.

## Tests
The tests to write, per tier, and the red-first order.

## Steps
1. <file> - <what changes>
   Gate: <command>
2. ...

## Definition of done
make ci green; pnpm run evals green; the evidence bundle assembled;
docs updated where the public surface changed.
```

Summary line: `plan: <slug> - N step(s), M risk(s) - verdict: READY | NEEDS-CLARIFICATION`.
