---
name: rum-regression-analysis
description: "Compares the current release against the candidate using read-only RUM - LCP, INP, CLS, the error rate and the chunk-load failure rate per version - and reports whether the candidate regresses."
division: testing
---

# <app> RUM Regression Analysis skill

A read-only workflow that compares the running release against a candidate
using real-user metrics. An agent invokes this skill when a candidate is
waiting for a health gate; the skill supplies the comparison, the agent
supplies the metric query. It never changes a flag, never enables a feature
and never writes back to the monitoring system.

## When to Activate

- A candidate release is at a canary step and the health gate needs a verdict.
- A rollout halted and the reason must be established.
- A performance or error regression is suspected.

Do not activate when the metrics do not exist yet (a first release with no
baseline): there is nothing to compare against, and the baseline has to be
established first.

## Core Principles

- Read only. The skill queries and reports; it never flips a flag, promotes a release or writes back.
- Compare against the same population. A p75 over a different device mix or a different traffic slice is not a comparison.
- The chunk-load failure rate is the metric that catches a broken cache policy, and it is checked every time.
- A missing metric is a halt, not a pass. Stale or absent data cannot prove a candidate healthy.
- The verdict is per metric with a threshold, not an overall impression.

## Rules

- Anti-hallucination: every number comes from a metric query run in this session, with the query, the window and the sample size; a number from memory is not reported.
- Every claim needs a source: cite the query, the dashboard or the report.
- Do not emit the final report as a fenced code block when raw output is expected - the output is raw structured prose.
- A missing or stale metric is a BLOCK, never an implicit pass.
- A regression beyond the threshold is a BLOCK with the delta and the threshold named.
- The comparison always names the baseline release and the candidate release.
- The report states the sample size and the window, so the reader can judge the confidence.
- Never claim a metric was collected when the query could not run; report the failure.

## Research References

Provenance table, every claim in a finding needs a row.

| claim | source | year | link |
| --- | --- | --- | --- |
| The RUM signals and their dimensions | `PLAYBOOK_DEVOPS_FRONTEND.md` section 9 | 2026 | local file |
| The health gates and the bake times | `PLAYBOOK_DEVOPS_FRONTEND.md` section 8.3 | 2026 | local file |
| The Web Vitals thresholds | `PLAYBOOK_DEVOPS_FRONTEND.md` section 10 | 2026 | local file |
| The chunk-load failure recovery that skews this metric | `PLAYBOOK_DEVOPS_FRONTEND.md` section 5.2 | 2026 | local file |
| The version marker the metrics are sliced by | `scripts/seal-dist.sh` (`version.json`) | 2026 | local file |

## Output Format

Raw structured prose - not a code fence:

```
### <app> RUM regression analysis

Baseline: 1.9.0+abc1234    Candidate: 1.9.1+def5678
Window: 30 min, p75, all devices (sample: 18400 sessions)

| metric | baseline | candidate | threshold | verdict |
| --- | --- | --- | --- | --- |
| LCP | 1.9 s | 2.0 s | 2.5 s | ok |
| INP | 140 ms | 165 ms | 200 ms | ok |
| CLS | 0.05 | 0.06 | 0.1 | ok |
| JS error rate | 0.2% | 0.3% | 0.5% | ok |
| chunk-load failures | 0.1% | 0.2% | 0.5% | ok |

Missing metrics: none
Regression detected: none

Verdict: HEALTHY | REGRESSION
```
