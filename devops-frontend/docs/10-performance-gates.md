# 10 - Performance Gates

| Gate                                  | Target (starting point)                                                                    |
| ------------------------------------- | ------------------------------------------------------------------------------------------ |
| App-shell JavaScript per route (gzip) | 200 KB or less; the `{userType}` chunks lazy                                               |
| **LCP / INP / CLS (p75)**             | 2.5 s / 200 ms / 0.1                                                                       |
| Lighthouse CI (on the preview)        | Performance, accessibility and best-practices budgets; a regression fails the pull request |
| Third-party scripts                   | Allowlisted, async or deferred, measured                                                   |
| Images and fonts                      | Responsive formats (AVIF, WebP), `font-display`, preloads, no layout shift                 |
| Cold-cache and warm-cache budgets     | Both measured; the slow-4G profile included                                                |

These are the thresholds from `PLAYBOOK_DEVOPS_FRONTEND.md` section 10.
They follow Google's published Web Vitals guidance. **Calibrate them**: a
budget nobody believes is a budget nobody enforces.

## The bundle budget

A budget that only exists in a document fails the first time someone adds a
dependency, and the failure arrives in production. So the budget belongs in
the pipeline - as a step that fails the pull request.

**This kit ships the threshold, not the checker.** It ships no bundle-size
step and no Lighthouse configuration; the consumer adds both to its own
pipeline. What the kit does ship is the artifact the measurement is taken
from (`dist/`), so the number is reproducible.

The shipped SPA is deliberately tiny (see
[ADR 0003](adr/0003-minimal-spa-without-a-framework.md)), so it meets the
budget trivially. **That is not evidence that a real application meets it.**
The budget is a starting point for the consumer's application.

## The Lighthouse CI run

The Lighthouse run belongs on the **preview**, per pull request. It covers
performance, accessibility and best practices, and it fails the pull request
on a regression against the baseline.

Running it only on production is too late: the change is already live.

This kit ships the contract (the budgets, the preview rules in
[Environments and Previews](07-environments-and-previews.md) and the
`/visual-review` skill) but no Lighthouse run: the baseline belongs to the
consumer's application, not to a template.

## Cold cache and warm cache

Both are measured. A user on a cold cache and a user on a warm cache have
different experiences, and the gap between them is where a caching mistake
shows up.

The slow-network profile (slow 4G) is part of the measurement. A budget
measured on a fast connection is not a budget.

## The measurements a cache policy needs

| Measurement                    | What it catches                                          |
| ------------------------------ | -------------------------------------------------------- |
| Cache hit ratio per path class | A policy that never hits, or one that never misses right |
| Time to first byte             | A slow origin or a bad cache rule                        |
| LCP split (TTFB vs render)     | Whether the delay is the server or the application       |
| Chunk-load failure rate        | A deleted asset or a wrong purge                         |

## See also

- [Caching & Version Skew](05-caching-and-version-skew.md)
- [Observability](09-observability.md)
