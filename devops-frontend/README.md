# `<app>` - web deploy kit

A **deploy kit**: a tiny static SPA plus the pipeline that builds, seals,
renders, publishes, probes and rolls back a deployable artifact. It is not
the client application - the app layer belongs to the `frontend/` kit.

It ships three host recipes (Cloudflare Workers static assets, AWS S3 +
CloudFront, an unprivileged Nginx image), the three scripts that make the
artifact real (`seal-dist.sh`, `render-config.sh`, `smoke.sh`), the CI
workflows that build once and promote the same bytes, and a `.claude` plane
with 11 agents, 20 skills and 20 commands.

## Deploying the React app

The application is built by the frontend contract (`PLAYBOOK_FRONTEND.md`,
kit `frontend/`, pack `beautiful-react`), not here. Build it and seal the same
bytes:

```bash
bash scripts/deploy-frontend.sh ../frontend --env=staging
# builds the app, replaces dist/ with its artifact, seals it and renders config
make smoke BASE_URL=https://staging.example.com
```

`deploy-frontend.sh` accepts `--dry-run` to print the commands. The kit never
rebuilds per environment: `config.json` and the edge configuration are the only
differences. Reference pair: `beautiful-react` (app) ->
`beautiful-devops-frontend` (deploy).

## The rule everything else follows

**One artifact, many environments.** The build reads no environment variable.
The environment differences are `dist/config.json` (rendered per environment
at deploy time) and the edge configuration. See
[ADR 0001](docs/adr/0001-build-once-configure-at-runtime.md).

## Layout

```text
<app>/
├── src/                        the tiny SPA: config, version, chunk recovery
├── public/                     copied verbatim into dist/ (_headers, _redirects, robots.txt, security.txt)
├── config.template.json        the runtime config source (never in public/)
├── deploy/                     cloudflare/wrangler.jsonc, aws/main.tf, nginx/
├── scripts/                    seal · render-config · smoke · rename · verify-template
│                               · leak-guard · lint-* · instruction-budget
│                               · install-claude-runtime · hooks/
├── tests/                      unit/{artifact-contract,seal-dist,render-config,smoke}
│                               architecture/{host-portability,no-bundled-secrets}
├── evals/                      node --test contract suite + frozen fixtures
├── .github/workflows/          ci.yml · deploy.yml · rollback.yml
├── docs/                       15 chapters + 3 ADRs
├── .claude/                    agents · skills · commands · schemas · settings
├── PLAYBOOK_*.md               the local contracts, read on demand
├── AGENTS.md                   the agent instructions (CLAUDE.md is a symlink)
├── MEMORY.md                   the durable premise
├── Makefile                    install · ci · build · seal · render-config · smoke · verify
└── package.json · vite.config.ts · vitest.config.ts · tsconfig*.json
```

## What the kit deploys

A static SPA served from a global edge/CDN. The artifact contract is the
`dist/` tree:

```text
dist/
├── index.html       the entrypoint, no-cache
├── assets/          content-hashed JS/CSS, immutable for a year
├── config.json      the runtime config, rendered per environment, no-cache
├── version.json     {version, commit, builtAt, assetsManifest, minApi}, no-cache
├── _headers         the canonical cache and security policy
├── _redirects       canonical redirects (the SPA fallback is the host's job)
├── robots.txt · .well-known/security.txt
└── checksums.sha256 · sbom.cdx.json
```

## The host recipes

| Host                | Recipe                             | Notes                                         |
| ------------------- | ---------------------------------- | --------------------------------------------- |
| Cloudflare Workers  | `deploy/cloudflare/wrangler.jsonc` | SPA mode, preview URLs, gradual deployments   |
| AWS S3 + CloudFront | `deploy/aws/main.tf`               | Private bucket + OAC, two cache policies, WAF |
| Self-hosted Nginx   | `deploy/nginx/`                    | Unprivileged image, hardened server block     |

The AWS recipe is a **Terraform sketch** with placeholder provider versions
and a placeholder CloudFront Function; the Nginx base image digest is a
placeholder. Pin them when you adopt them.

## The gate table

| Command                          | What it proves                                  |
| -------------------------------- | ----------------------------------------------- |
| `make ci`                        | Typecheck, lint, test, build                    |
| `make test`                      | The artifact, script and architecture suites    |
| `make evals`                     | The `.claude` layer and the deploy posture      |
| `make verify`                    | The kit staged, renamed and gated in a temp dir |
| `make seal`                      | The artifact sealed; the secrets scan clean     |
| `make render-config ENV=staging` | The config rendered and validated               |
| `make smoke BASE_URL=...`        | The probes against a deployed URL               |

## How to apply it

```sh
# 1. rename the kit: <app> -> your slug, <scope> -> your org
bash scripts/rename.sh mycompany acme

# 2. install the frozen dependency graph
pnpm install --frozen-lockfile --ignore-scripts

# 3. prove it
make ci
make verify

# 4. build and seal the artifact
pnpm run build
bash scripts/seal-dist.sh --version 1.0.0 --commit "$(git rev-parse --short HEAD)"

# 5. render the config for an environment and publish
# The renderer FAILS CLOSED on a missing input, so the four values the
# runtime config needs are required (they are public, not secrets).
API_BASE_URL=https://api.example.com \
REALTIME_URL=wss://realtime.example.com \
FLAGS_URL=https://api.example.com/flags \
TENANT_BRANDING=default \
bash scripts/render-config.sh staging
```

`scripts/rename.sh` substitutes only the three tokens (`<scope>`, `<APP>`,
`<app>`). The host placeholders in `deploy/` (`api.example.com`, the image
digest, the account ids) are **not** those tokens: they stay, and you
replace them yourself.

## What is deliberately not included

- **Real cloud credentials.** The deploy workflows use OIDC federation, or a
  scoped token in a protected production environment.
- **A real CDN or a real domain.** The recipes carry placeholders.
- **A real monitoring stack.** The observability signals are specified in
  `docs/09-observability.md`, not installed.
- **The client application.** The shipped SPA is plain TypeScript with no
  framework, on purpose: see
  [ADR 0003](docs/adr/0003-minimal-spa-without-a-framework.md).

## The documentation

Start at [`docs/README.md`](docs/README.md). The chapters are indexed there.

## The local contracts

Eleven playbook copies ship next to this file: `PLAYBOOK_DEVOPS_FRONTEND.md`
(the deployment contract this kit implements), `PLAYBOOK_FRONTEND.md` (the
SPA contract), `PLAYBOOK_SECURITY.md`, `PLAYBOOK_TESTS.md`,
`PLAYBOOK_URLS.md`, `PLAYBOOK_AUDIT.md` and `PLAYBOOK_CLAUDE_CODE.md`. They
are byte-identical to the root copies and load **on demand** through
`.claude/rules/playbooks.md`.
