---
name: review
description: "Runs the <app> GPUI desktop pre-landing checklist - layer boundaries, foreground-thread discipline, contract coverage, UiStatus coverage and test adequacy - producing a severity-ranked verdict against `make ci`."
division: core
---

# <app> Review

A reusable pre-landing review checklist for the `<app>` GPUI desktop app. An agent invokes this skill; the agent supplies the contextual judgement, the skill supplies the deterministic procedure. Five fixed categories are walked in the same order every time: layer boundaries, foreground-thread discipline, contract coverage, UiStatus coverage, and test adequacy. The output is raw structured prose with a verdict, never a fenced block.

## When to Activate

- Before landing any change under `crates/`, `contracts/`, `packaging/` or `evals/`.
- Whenever a request asks for a "review", a "gate check" or a "pre-landing pass".
- A change touches a view-model, a view, an adapter, a contract, a platform adapter or the composition root.
- A follow-up review after fixes from a prior `/review` pass.

Do not activate for documentation-only changes with no source edits. This skill COMPLEMENTS the `code-reviewer` core agent rather than replacing it: the agent reasons freely about intent and tradeoffs, while this skill walks the same five categories in the same order every time.

## Core Principles

- **Checklist, not judgement.** Five fixed categories, always in this order: layer boundaries, foreground-thread discipline, contract coverage, UiStatus coverage, test adequacy.
- **The filesystem, the network, the keyring and the process belong to `crates/services/` and `crates/platform/`.** Any use of them inside `crates/core/` or `crates/viewmodels/` is a BLOCK; the crate wall and the architecture test enforce it, and the review states which rule caught it.
- **gpui stays out of the portable crates.** A gpui import inside `crates/contracts/`, `crates/core/` or `crates/viewmodels/` is a BLOCK: it would pull the GPU dependency into the default gate (ADR-0002).
- **The UI thread never blocks.** A render that performs I/O, awaits, or sorts an unbounded collection is a BLOCK; the foreground thread is the scarce resource.
- **Contracts are versioned.** A changed shared shape without a version bump and a fixture of the previous version is a BLOCK.
- **Every state is rendered.** A surface that handles only `Ready` and `Error` is a WARN; a missing `Empty`, `Forbidden` or `PolicyBlocked` is a BLOCK, because the user sees a blank screen.
- **Tests accompany the change.** A new view-model without a headless UiStatus test is a WARN; a changed boundary without an architecture test is a BLOCK.

## Rules

- No fabricated data: do not invent file paths or line numbers. If a file was not read this session, list it under "not reviewed" instead of guessing.
- Every claim needs a source: a finding cites the file and line actually read, or it is tagged "unverified".
- No code-fenced final output where raw output is expected: the verdict is raw structured prose.
- Read each touched file before reporting on it; unread files are listed separately.
- BLOCK only on a real finding: a layer violation, a gpui import in a portable crate, a blocking call on the UI thread, a changed contract without a version bump and fixture, a missing UiStatus state, or a changed boundary without an architecture test.
- WARN on style-grade issues: a thin but present justification, a duplicated constant that belongs in the contracts, a test that could assert more precisely.
- APPROVE only when all five categories show no BLOCK-level finding.

## Research References

Provenance table - every claim in a finding needs a row.

| claim | source | year | link |
| --- | --- | --- | --- |
| The filesystem, the network, the keyring and the process are restricted outside `crates/services/**` and `crates/platform/**` | `crates/contracts/tests/architecture.rs` | 2024 | local file |
| The architecture rules the static test asserts | `crates/contracts/tests/architecture.rs` | 2024 | local file |
| The shared shapes and the UiStatus contract | `crates/contracts/src/`, `crates/ui_kit/src/ui_status.rs` | 2024 | local file |
| The foreground-thread rule and the gpui execution model | `PLAYBOOK_DESKTOP_GPUI.md` section 4.2 | 2024 | local file |
| The test tiers and the gates | `PLAYBOOK_TESTS.md` | 2024 | local file |
| The deep-link and update trust boundaries | `PLAYBOOK_DESKTOP_GPUI.md` sections 8.2 and 16.2 | 2024 | local file |

## Output Format

Raw structured prose - not a code fence:

```
### <app> review - pre-landing checklist

Gate: make ci (lint + test + evals + build)

Findings:
- [BLOCK|WARN] layer-boundary @ <file>:<line> - <what> | fix: <suggestion>
- [BLOCK|WARN] foreground-thread @ <file>:<line> - <what> | fix: <suggestion>
- [BLOCK|WARN] contract-coverage @ <file>:<line> - <what> | fix: <suggestion>
- [BLOCK|WARN] ui-status @ <file>:<line> - <what> | fix: <suggestion>
- [BLOCK|WARN] test-adequacy @ <file>:<line> - <what> | fix: <suggestion>

Not reviewed (not read):
- <file>

Verdict: APPROVE | WARN | BLOCK
```
