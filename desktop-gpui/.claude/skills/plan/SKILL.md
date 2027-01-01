---
name: plan
description: "Writes the <app> GPUI desktop plan document under docs/plans/ - problem, constraints, design, files, risks, tests and gate commands - as an ordered, verifiable sequence that ends at `make ci`."
division: core
---

# <app> Plan

A reusable workflow for producing the plan document of a change in the `<app>` GPUI desktop app. The plan is a sequence of gate-checked steps, not a wish list: each step names the files it touches, the order it must land in, and the command that proves it. The output is the plan document itself plus the ordered step list.

## When to Activate

- A feature request needs to be broken into ordered steps before any code is written.
- A change touches more than one layer - the contracts, the core, the view-models, the adapters, the platform or the composition root.
- A change adds a screen, a UiStatus state or a shared contract shape, and the ordering matters.
- A change touches the GPUI widgets, and the plan must say whether the slice is verifiable in the default headless gate or needs the `ui` feature.
- A reviewer asks "what is the order here?" before approving the work.

Do not activate for a single-file, single-layer change that one engineer can sequence in their head - the plan for that is the diff.

## Core Principles

- Every step is verifiable. A step without a named gate command is not a step; "test it" is not a command.
- Order is part of the plan. A contract lands before the code that emits it, an adapter lands before the handler that depends on it, the wiring lands last.
- The blast radius is stated up front: which layers are touched, which are deliberately not, and what the contract consequences are.
- The smallest correct change. The plan extends the existing seams - the existing port, the existing use case, the existing contract - instead of introducing a new layer or dependency.
- The plan ends at `make ci`. Lint, test, evals and build are the definition of done; a plan that stops earlier is incomplete.

## Rules

- Anti-hallucination: every file path in the plan must exist or be created by a named step; never cite a path that was not read.
- Every claim needs a source: cite the local file or playbook for a repository rule.
- Do not emit the final plan as a fenced code block when raw output is expected - the document is plain Markdown text.
- Each step names exactly one gate command, so a failure points at the step that caused it.
- A plan never proposes a filesystem, network, keyring or process call outside `crates/services/` and `crates/platform/`, never a gpui import in a portable crate, and never a contract change without the version bump as an earlier step.
- A plan never puts the `ui` feature in the default gate: the default recipes must not pass `--all-features`, because that pulls gpui into the graph and needs the platform dev libraries (ADR-0002).
- A plan that changes a durable record includes the version bump, the migration and the fixture of the previous version as explicit steps.
- Do not schedule work the request does not need: no speculative refactors, no future-proofing, no second abstraction.

## Research References

Provenance table - every claim in a finding needs a row.

| claim | source | year | link |
| --- | --- | --- | --- |
| A desktop process owns a foreground thread that renders; the UI thread never blocks | `PLAYBOOK_DESKTOP_GPUI.md` section 4.2 | 2024 | local file |
| The `ui` feature keeps gpui out of the default dependency graph | `crates/ui_kit/Cargo.toml`, ADR-0002 | 2024 | local file |
| The shared shapes the plan must respect | `crates/contracts/src/` | 2024 | local file |
| The layer walls and the dependency direction | `crates/contracts/tests/architecture.rs`, the workspace `Cargo.toml` | 2024 | local file |
| The gate commands and what each one proves | `Makefile`, `justfile` | 2024 | local file |

## Output Format

The plan document, written to `docs/plans/<slug>.md` (the directory is created on demand), then the ordered step list. Plain Markdown - not a fenced block:

```
# Plan - <title>

## Problem
One paragraph: what is missing today and what changes for the user.

## Constraints
The rules that bound the solution: the layer walls, the foreground-thread rule,
the contract version, the UiStatus set, the gpui feature gate and the gates.

## Design
The chosen approach and the alternatives rejected, with the reason.

## Files
The files created and edited, with one line each.

## Risks
What can go wrong, how it is detected, and what happens if it does.

## Tests
The tests to write, per tier, and the red-first order.

## Steps
1. <file> - <what changes>
   Gate: <command>
2. ...

## Definition of done
make ci green; cargo test --manifest-path evals/Cargo.toml green; docs updated where the public surface
changed.
```

Summary line: `plan: <slug> - N step(s), M risk(s) - verdict: READY | NEEDS-CLARIFICATION`.
