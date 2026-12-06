---
name: csp-review
description: "Diffs a <app> CSP change against the resources the application actually loads, flags unnecessary sources and missing hashes, and reports the blast radius on every browser."
division: security
---

# <app> CSP Review skill

A workflow for reviewing a Content-Security-Policy change. The question is
never "is this policy strict enough" - it is "does this policy allow exactly
the resources the application loads, and nothing else". A source that the app
does not need is a permission granted to an attacker; a source the app needs
and the policy omits is a broken page in production.

## When to Activate

- A CSP change is proposed in `public/_headers`, in a host recipe or in a workflow.
- A third-party script, an analytics endpoint, a realtime origin or a CDN asset is added.
- A CSP violation report arrives and the policy needs adjusting.

Do not activate for a header that is not the CSP; the rest of the header
policy is reviewed by `review`.

## Core Principles

- The policy is derived from the resources, not from a template. Every source in `connect-src`, `script-src`, `img-src` and `font-src` must map to a resource the application actually loads.
- Nothing loads inline. `unsafe-inline` and `unsafe-eval` are crutches; the fix is the inline script or the eval, not the policy.
- One policy, many hosts. The canonical CSP lives in `public/_headers`; each host recipe expresses it natively, and the review checks the expressions agree.
- The blast radius is stated: the CSP applies to every document the host serves, on every navigation, for every user.
- A violation report is evidence. The report endpoint and its review cadence are part of the policy, not an afterthought.

## Rules

- Anti-hallucination: a resource is "used" only when a file in the repository or a documented request in the code proves it; an assumed origin is flagged as unverified.
- Every claim needs a source: cite the file that loads the resource, or the documentation for a host-injected resource.
- Do not emit the final review as a fenced code block when raw output is expected - the output is raw structured prose.
- An `unsafe-inline`, an `unsafe-eval` or a `*` in a source list is a BLOCK.
- A source the app does not load is a WARN with a one-line removal fix; a missing source is a BLOCK.
- The review names the exact directive and value to change, not "tighten the CSP".
- A change to the CSP needs a security review; the review states so explicitly in the output.

## Research References

Provenance table, every claim in a finding needs a row.

| claim | source | year | link |
| --- | --- | --- | --- |
| The CSP baseline and its directives | `PLAYBOOK_DEVOPS_FRONTEND.md` section 6 | 2026 | local file |
| The canonical policy in this kit | `public/_headers` | 2026 | local file |
| The origins the runtime config carries | `config.template.json`, `src/config.ts` | 2026 | local file |
| The Nginx expression of the same policy | `deploy/nginx/nginx.conf` | 2026 | local file |
| The third-party script rules | `PLAYBOOK_SECURITY.md`, `PLAYBOOK_AUDIT.md` | 2024 | local file |

## Output Format

Raw structured prose - not a code fence:

```
### <app> CSP review

Policy: public/_headers (canonical)

Findings:
- [BLOCK] unsafe-inline @ public/_headers:12 - script-src carries
  unsafe-inline; no inline script exists in the shipped shell
  | fix: remove unsafe-inline from script-src
- [WARN] unnecessary-source @ public/_headers:12 - img-src lists
  https://cdn.example.com, which no file in the repository loads
  | fix: drop the origin from img-src
- [BLOCK] missing-origin @ public/_headers:12 - connect-src omits
  wss://realtime.example.com, which src/config.ts loads
  | fix: add the realtime origin to connect-src

Blast radius: the policy applies to every document the host serves, on
every navigation, for every user. Security review required before landing.

Verdict: BLOCK
```
