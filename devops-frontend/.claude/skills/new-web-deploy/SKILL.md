---
name: new-web-deploy
description: "Scaffolds a new <app> web deployment: picks the host from the selection matrix, emits the matching recipe, the header rules, the preview wiring and the CI workflows, and states what stays out of scope."
division: core
---

# <app> New Web Deploy skill

A reusable workflow for setting up a new web deployment for `<app>`: pick the
host, emit the recipe that host needs, wire the headers, the preview and the
pipeline, and state plainly what is deliberately not included. The skill
follows `PLAYBOOK_DEVOPS_FRONTEND.md` section 4: one portable contract, one
per-host expression, and the same artifact promoted everywhere.

## When to Activate

- A new web deployment is being set up for `<app>` on a host that has no recipe yet.
- The user asks "how do I host this" or "add a deploy for <host>".
- The portable contract must be expressed for a host the kit does not cover yet.

Do not activate when the host already has a recipe in `deploy/` and the only
work is changing a value in it; edit the recipe directly.

## Core Principles

- The portable contract comes first. Every host must satisfy the seven requirements of section 4.1: HTTPS with compression, an SPA fallback that never hides a real 404, the header and cache policy per path, atomic versioned releases with instant rollback, previews per pull request, managed TLS with WAF available, and exportable logs with an OIDC-authenticated deployment.
- One artifact, many environments. The build runs once; the environment differences are `config.json` and the edge configuration.
- The host recipe is an expression, not a policy. The canonical policy lives in `public/_headers`; the recipe restates it natively.
- The credential model is decided before the first deploy: OIDC federation where the host supports it, a protected production environment, and scoped tokens everywhere.
- Real credentials are never part of the scaffold. The recipe ships with placeholders and the setup steps to replace them.

## Rules

- Anti-hallucination: every host capability claimed must be cited to the official documentation, with the version it was true for; an unverified capability is marked as such.
- Every claim needs a source: cite the local file for a repository behaviour and the official documentation for a platform constraint.
- Do not emit the final recipe set as a fenced code block when raw output is expected - the files are written to disk and the summary is plain Markdown.
- The recipe never carries a real account id, digest, API token or domain; placeholders only, and a comment saying what to replace.
- Never propose a per-environment rebuild; the deploy job uploads one artifact and promotes it.
- The preview wiring must include a TTL and must never point at a production API.
- The workflow actions are pinned to commit SHAs, never to tags.
- The scaffold states what it does not include: real cloud credentials, a real CDN, a real domain and a real monitoring stack.

## Research References

Provenance table, every claim in a finding needs a row.

| claim | source | year | link |
| --- | --- | --- | --- |
| The host selection matrix | `PLAYBOOK_DEVOPS_FRONTEND.md` section 4.2 | 2026 | local file |
| The portable contract every host must satisfy | `PLAYBOOK_DEVOPS_FRONTEND.md` section 4.1 | 2026 | local file |
| The Cloudflare recipe and its keys | `PLAYBOOK_DEVOPS_FRONTEND.md` Appendix A | 2026 | local file |
| The AWS recipe and its caveats | `PLAYBOOK_DEVOPS_FRONTEND.md` Appendix C | 2026 | local file |
| The self-hosted Nginx recipe | `PLAYBOOK_DEVOPS_FRONTEND.md` Appendix E | 2026 | local file |
| The generic deploy workflow | `PLAYBOOK_DEVOPS_FRONTEND.md` Appendix F | 2026 | local file |
| The existing recipes in this kit | `deploy/` | 2026 | local file |

## Output Format

The list of files written, then the setup steps a human must complete. Plain
Markdown - not a fenced block:

```
### <app> new web deploy

Host: Cloudflare Workers static assets (chosen because: no existing
      constraint, edge default, gradual deployments supported)

Files written:
  deploy/cloudflare/wrangler.jsonc  assets.directory, SPA not_found_handling,
                                    preview_urls, observability
  public/_headers                   the canonical cache and header policy
  .github/workflows/deploy.yml       build once, upload version, smoke, promote

Policy expressed natively: /assets/* immutable 1y; index.html, config.json,
version.json no-cache; HSTS, nosniff, Referrer-Policy, Permissions-Policy,
CSP with the connect-src origins; /admin, /app, /partner noindex.

Human setup required:
  [ ] create the Worker and set the custom domain
  [ ] replace the api.example.com origin in the CSP and in config.template.json
  [ ] configure OIDC or a scoped API token in the protected production environment
  [ ] verify the provider keys against your Wrangler version

Deliberately NOT included:
  - real cloud credentials, a real CDN account or a real domain
  - a monitoring stack (the observability block is enabled, not configured)
```

Summary line: `new-web-deploy: <host> - N file(s) written - verdict: SCAFFOLDED | NEEDS-SETUP`.
