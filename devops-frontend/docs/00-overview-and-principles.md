# 00 - Overview and Principles

The handbook of the `<app>` deploy kit: a **static SPA plus the pipeline
that ships it**. It describes the kit as it is - the artifact contract, the
runtime config, the cache and header policy, the host recipes, the release
model and the gates.

> 15 chapters - 3 ADRs.

## The one rule

**One artifact, many environments.** The build produces the same bytes
everywhere; the environment differences are `dist/config.json` and the edge
configuration. See [Build once, configure at runtime](03-runtime-config.md)
and [ADR 0001](adr/0001-build-once-configure-at-runtime.md).

```mermaid
graph LR
  SRC["src/ (plain TypeScript)"] --> BUILD["vite build"]
  BUILD --> DIST["dist/ (one artifact)"]
  TPL["config.template.json"] --> RENDER["render-config.sh"]
  RENDER --> DIST
  DIST --> SEAL["seal-dist.sh"]
  SEAL --> HOST["host (Cloudflare / AWS / Nginx)"]
  DIST --> PROMOTE["promote the same bytes"]
```

## The nine rules

These carry the whole kit. They come from `PLAYBOOK_DEVOPS_FRONTEND.md` and
every one of them is either enforced by a gate in this repository or
specified in one of the chapters below.

| #   | Rule                      | What it means                                                    | Where it lives                                                                 |
| --- | ------------------------- | ---------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| 1   | Build once                | One artifact for every environment; configure at runtime         | `scripts/render-config.sh` (gate)                                              |
| 2   | Immutable assets          | Hashed assets cached for a year; the entrypoints are revalidated | `public/_headers`, `tests/unit/artifact-contract.test.ts` (gate)               |
| 3   | Atomic release            | A release is a versioned set of files; going live is a switch    | `deploy/`, `docs/08-release-and-rollout.md`                                    |
| 4   | Untrusted browser         | No secrets in the bundle; the backend authorizes everything      | `scripts/seal-dist.sh`, `tests/architecture/no-bundled-secrets.test.ts` (gate) |
| 5   | Independent deploy        | Backend expand first, frontend second, backend contract last     | `docs/08-release-and-rollout.md`                                               |
| 6   | Preview per pull request  | A preview URL with synthetic data and a TTL                      | `docs/07-environments-and-previews.md`                                         |
| 7   | Measure real users        | RUM and synthetics gate the rollout                              | `docs/09-observability.md`                                                     |
| 8   | No long-lived credentials | OIDC federation; a protected production environment              | `.github/workflows/deploy.yml`                                                 |
| 9   | Portable by design        | No host feature in application code                              | `eslint.config.mjs`, `tests/architecture/host-portability.test.ts` (gate)      |

## Start here

New to the kit? Read this chapter, then
[01 - Artifact Layout](01-artifact-layout.md). Setting up a deployment? Jump
to [04 - Hosting Targets](04-hosting-targets.md) and
[08 - Release & Rollout](08-release-and-rollout.md). Reviewing a change? Read
[06 - Security Headers](06-security-headers.md) and
[12 - Testing & CI](12-testing-and-ci.md).

## The chapters

| #   | Chapter                                                    | What it covers                                           |
| --- | ---------------------------------------------------------- | -------------------------------------------------------- |
| 00  | [Overview & Principles](00-overview-and-principles.md)     | The nine rules, the chapter map                          |
| 01  | [Artifact Layout](01-artifact-layout.md)                   | The `dist/` tree, hashed, revalidated, baked, generated  |
| 02  | [Build & Seal](02-build-and-seal.md)                       | Frozen installs, budgets, source maps, the seal pipeline |
| 03  | [Runtime Config](03-runtime-config.md)                     | The template, the render, the schema, the fail-fast boot |
| 04  | [Hosting Targets](04-hosting-targets.md)                   | The host matrix, the portable contract, the recipes      |
| 05  | [Caching & Version Skew](05-caching-and-version-skew.md)   | The cache policy, retention, the poller, chunk recovery  |
| 06  | [Security Headers](06-security-headers.md)                 | CSP, HSTS, the rest, the indexing rules                  |
| 07  | [Environments & Previews](07-environments-and-previews.md) | Preview, staging, production, the preview rules          |
| 08  | [Release & Rollout](08-release-and-rollout.md)             | The flow, the strategies, the health gates, the rollback |
| 09  | [Observability](09-observability.md)                       | RUM, errors, synthetics, the release markers             |
| 10  | [Performance Gates](10-performance-gates.md)               | The budgets and the thresholds                           |
| 11  | [Deploy Automation](11-deploy-automation.md)               | The pipeline contract, OIDC, provenance, evidence        |
| 12  | [Testing & CI](12-testing-and-ci.md)                       | The tiers, the layout, the commands, what each proves    |
| 13  | [Playbooks](13-playbooks.md)                               | The recipes you will use most                            |
| 14  | [Glossary](14-glossary.md)                                 | Every term used in this set                              |

## What this kit is not

| It is not              | Why                                                                                                       |
| ---------------------- | --------------------------------------------------------------------------------------------------------- |
| The client application | The app layer belongs to the `frontend/` kit; see [ADR 0003](adr/0003-minimal-spa-without-a-framework.md) |
| A cloud account        | The recipes are sketches with placeholders; you supply the account                                        |
| A monitoring stack     | The observability signals are specified, not installed                                                    |
| A security audit       | The rails are here; the coverage limits are stated in [02 - Build & Seal](02-build-and-seal.md)           |
