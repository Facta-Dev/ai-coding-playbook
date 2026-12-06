---
name: cache-policy-check
description: "Verifies the <app> cache policy per path class against the contract and the _headers file, catching a cached index.html, a mutable hashed asset, a wildcard purge and a missing no-cache on an entrypoint."
division: core
---

# <app> Cache Policy Check skill

A workflow for verifying the cache policy of an `<app>` deployment. The
policy is a small table with one row per path class, and the check is that
the table, the canonical header file, the host recipes and the purge step all
say the same thing. The two failures that matter are a mutable entrypoint
cached for a long time (users stuck on an old shell) and a hashed asset
served with a mutable policy (users getting a stale chunk that the new shell
never references).

## When to Activate

- A cache policy, a `Cache-Control` header or a purge rule is proposed or changed.
- A host recipe is added, and the cache behaviour must match the canonical policy.
- A user reports stale content, a failed chunk load or an old bundle still running.
- A release changes the purge step.

Do not activate for a header that is not about caching; the rest of the
header policy is reviewed by `review`.

## Core Principles

- One table, one source of truth. The path classes and their policies are stated once and expressed per host.
- Hashed means immutable. A content-hashed asset is served with a long TTL and `immutable`, because its name changes when its content changes.
- Mutable means revalidated. `index.html`, `config.json` and `version.json` are revalidated on every navigation, because they are the pointers to the rest.
- Purging is targeted. A release invalidates the entrypoints, never a wildcard.
- Retention is part of the policy. The previous releases stay reachable for the retention window, so an old shell can still load a lazy chunk.

## Rules

- Anti-hallucination: a cache header is "missing" only when the file that should carry it was read in this session.
- Every claim needs a source: cite the file and line that carries the header, or the row of the policy table it violates.
- Do not emit the final report as a fenced code block when raw output is expected - the output is raw structured prose.
- A long-lived cache on `index.html`, `config.json` or `version.json` is a BLOCK.
- A hashed asset without `immutable` is a BLOCK.
- A wildcard purge is a BLOCK: name the three entrypoints instead.
- A host recipe that expresses a different policy than the canonical file is a BLOCK until reconciled.
- The check states the retention window and whether the previous release is still reachable.

## Research References

Provenance table, every claim in a finding needs a row.

| claim | source | year | link |
| --- | --- | --- | --- |
| The cache policy per path class | `PLAYBOOK_DEVOPS_FRONTEND.md` section 5.1 | 2026 | local file |
| The purge rule (entrypoints only) | `PLAYBOOK_DEVOPS_FRONTEND.md` section 5.3 | 2026 | local file |
| The retention and skew rule | `PLAYBOOK_DEVOPS_FRONTEND.md` section 5.2 | 2026 | local file |
| The canonical policy in this kit | `public/_headers` | 2026 | local file |
| The Nginx expression of the same policy | `deploy/nginx/nginx.conf` | 2026 | local file |
| The CloudFront cache policies | `deploy/aws/main.tf` | 2026 | local file |

## Output Format

Raw structured prose - not a code fence:

```
### <app> cache policy check

Path classes:
  /assets/*        immutable 1y
  /index.html      no-cache
  /config.json     no-cache
  /version.json    no-cache

Findings:
- [BLOCK] cached-entrypoint @ public/_headers:12 - index.html carries
  max-age=31536000 | fix: no-cache, max-age=0, must-revalidate
- [BLOCK] mutable-hashed-asset @ deploy/nginx/nginx.conf:24 - the assets
  location sets no-store | fix: public, max-age=31536000, immutable
- [WARN] wildcard-purge @ .github/workflows/deploy.yml:88 - the release
  purges /* | fix: purge /index.html, /config.json and /version.json

Retention: previous release still reachable (yes | no) - the answer and how
it was determined.

Verdict: BLOCK
```
