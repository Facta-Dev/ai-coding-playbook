# Deploy Kit Documentation

The handbook of the `<app>` deploy kit: a **static SPA plus the pipeline
that ships it**. It describes the kit as it is - the artifact contract, the
runtime config, the cache and header policy, the host recipes, the release
model and the gates.

> 15 chapters - 3 ADRs.

## The one rule

**One artifact, many environments.** The build produces the same bytes
everywhere; the environment differences are `dist/config.json` and the edge
configuration. See [Runtime Config](03-runtime-config.md) and
[ADR 0001](adr/0001-build-once-configure-at-runtime.md).

```mermaid
graph LR
  SRC["src/ (plain TypeScript)"] --> BUILD["vite build"]
  BUILD --> DIST["dist/ (one artifact)"]
  TPL["config.template.json"] --> RENDER["render-config.sh"]
  RENDER --> DIST
  DIST --> SEAL["seal-dist.sh"]
  SEAL --> HOST["host (Cloudflare / AWS / Nginx)"]
```

## Start here

New to the kit? Read [00 - Overview & Principles](00-overview-and-principles.md),
then [01 - Artifact Layout](01-artifact-layout.md). Setting up a deployment?
Jump to [04 - Hosting Targets](04-hosting-targets.md) and
[08 - Release & Rollout](08-release-and-rollout.md). Reviewing a change? Read
[06 - Security Headers](06-security-headers.md) and
[12 - Testing & CI](12-testing-and-ci.md).

## Chapters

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

## Reference

| Document                                                                                   | What it covers                                                    |
| ------------------------------------------------------------------------------------------ | ----------------------------------------------------------------- |
| [ADR 0001 - Build once, configure at runtime](adr/0001-build-once-configure-at-runtime.md) | Why one artifact serves every environment                         |
| [ADR 0002 - pnpm and the committed lockfile](adr/0002-pnpm-and-the-committed-lockfile.md)  | Why the lockfile is committed and why rename cannot invalidate it |
| [ADR 0003 - Minimal SPA without a framework](adr/0003-minimal-spa-without-a-framework.md)  | Why there is no React here                                        |

## The gates

| Command       | What it proves                                             |
| ------------- | ---------------------------------------------------------- |
| `make ci`     | Typecheck, lint, tests, build                              |
| `make test`   | The artifact, script and architecture suites               |
| `make evals`  | The `.claude` layer: agents, skills, commands, the posture |
| `make verify` | The kit itself, renamed in a temp dir, gate by gate        |
| `make seal`   | The artifact sealed; the secrets scan clean                |
| `make smoke`  | The probes against a deployed URL                          |

## Known gaps of the kit

| Gap                                                    | Where it is documented                                                                                   |
| ------------------------------------------------------ | -------------------------------------------------------------------------------------------------------- |
| The deploy path needs a real cloud account             | [Deploy Automation](11-deploy-automation.md)                                                             |
| The AWS recipe is a Terraform sketch                   | [Hosting Targets](04-hosting-targets.md)                                                                 |
| The secrets scan is pattern-based, not SAST            | [Build & Seal](02-build-and-seal.md)                                                                     |
| The SBOM is derived from the lockfile, not from a tool | [Build & Seal](02-build-and-seal.md)                                                                     |
| No preview job, no a11y runner, no Lighthouse run      | [Environments & Previews](07-environments-and-previews.md), [Performance Gates](10-performance-gates.md) |
| There is no application, only the three behaviours     | [ADR 0003](adr/0003-minimal-spa-without-a-framework.md)                                                  |

## Where the code is

| Topic                   | File                                                                      |
| ----------------------- | ------------------------------------------------------------------------- |
| The artifact contract   | [`public/_headers`](../public/_headers)                                   |
| The canonical redirects | [`public/_redirects`](../public/_redirects)                               |
| The config source       | [`config.template.json`](../config.template.json)                         |
| The config schema       | [`src/config.ts`](../src/config.ts)                                       |
| The version poller      | [`src/version.ts`](../src/version.ts)                                     |
| The chunk recovery      | [`src/chunk-recovery.ts`](../src/chunk-recovery.ts)                       |
| The boot sequence       | [`src/main.ts`](../src/main.ts)                                           |
| The seal                | [`scripts/seal-dist.sh`](../scripts/seal-dist.sh)                         |
| The config renderer     | [`scripts/render-config.sh`](../scripts/render-config.sh)                 |
| The smoke probes        | [`scripts/smoke.sh`](../scripts/smoke.sh)                                 |
| The Cloudflare recipe   | [`deploy/cloudflare/wrangler.jsonc`](../deploy/cloudflare/wrangler.jsonc) |
| The AWS recipe          | [`deploy/aws/main.tf`](../deploy/aws/main.tf)                             |
| The Nginx recipe        | [`deploy/nginx/nginx.conf`](../deploy/nginx/nginx.conf)                   |
| The agent guide         | [`AGENTS.md`](../AGENTS.md)                                               |
