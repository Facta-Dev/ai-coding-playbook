# MEMORY.md - `<app>` premise

Durable, versioned premise for every session. Keep it under ~100 lines: facts
an agent cannot derive quickly from the code, not a copy of the code.

`<app>` is a **web deploy kit**: a tiny static SPA plus the pipeline that
builds, seals, renders, publishes, probes and rolls back a deployable
artifact. It is not the client application - the app layer belongs to the
`frontend/` kit. The SPA exists to exercise three behaviours the deploy
contract depends on (ADR 0003).

**One artifact, many environments.** The build reads no environment variable.
The differences are `dist/config.json` (rendered per environment at deploy
time) and the edge configuration.

## The artifact and its cache classes

`dist/index.html`, `dist/config.json` and `dist/version.json` are the
**revalidated** entrypoints (`no-cache, max-age=0, must-revalidate`).
`dist/assets/*` is **immutable** (content-hashed, `max-age=31536000`).
`dist/_headers` and `dist/_redirects` carry the canonical policy and the
redirects. `dist/checksums.sha256` and `dist/sbom.cdx.json` are written by
the seal. `config.template.json` lives in the repo, **not** in `public/`: a
template in `public/` would be baked into every environment.

`/admin/*`, `/app/*` and `/partner/*` are `no-store` plus `X-Robots-Tag:
noindex`. A release purges **only the entrypoints**: the previous N releases
stay reachable so a tab on an old shell can still load a lazy chunk.

## The version-skew policy

- `src/version.ts` polls `/version.json` on focus and on visibility change.
  The prompt is non-blocking; `minApi` forces a refresh.
- `src/chunk-recovery.ts` reloads **once** on a failed dynamic import,
  guarded by a `sessionStorage` flag, and reports to RUM. A second failure
  surfaces the error instead of looping.
- Backend changes are additive within `/api/v1`; a break gets `/api/v2` plus
  a deprecation window.

## The host-portable contract

Every host must serve `dist/` over HTTPS with compression, return
`index.html` with 200 for an unknown **non-file** path (never for an API
path or a path with an extension), apply the header and cache policy per
path, support atomic versioned releases with instant rollback, provide
previews per pull request, offer managed TLS with a WAF, and export logs
with an OIDC-authenticated deploy.

**No host feature in application code:** `src/` imports no host SDK and
hardcodes no host URL; the recipe lives in `deploy/`. ESLint and the
host-portability test enforce it.

## The runtime config

The fields are `apiBaseUrl`, `realtimeUrl`, `flagsUrl`, `tenantBranding`,
`sentryPublicDsn` and `build.{version,commit}`. The parser in
`src/config.ts` is strict: an unknown key is an error. The shell renderer
and the browser parser enforce the **same** schema; a divergence is a bug.
The config is **public**; `sentryPublicDsn` is a public DSN.

## The three scripts

- `scripts/seal-dist.sh` - writes `version.json`, `checksums.sha256` and
  `sbom.cdx.json`; scans `dist/` for a secret and fails closed.
- `scripts/render-config.sh` - renders `dist/config.json`; fails closed on a
  missing field, a non-absolute URL or a secret-shaped value.
- `scripts/smoke.sh` - probes a deployed URL: the entrypoint, the config, the
  version file, the asset cache header, the security headers,
  `security.txt` and the SPA fallback. Nonzero on the first violation.

Pure bash plus the node standard library: no network, no new dependency.

## The gates

`make ci` (typecheck + lint + test + build) - `pnpm run test` - `pnpm run
evals` - `make verify` (the kit staged, renamed and gated in a temp dir).
The install is **frozen**: `pnpm install --frozen-lockfile --ignore-scripts`.
`pnpm-lock.yaml` is committed; a pnpm v9 lockfile carries no root package
name, so `scripts/rename.sh` cannot invalidate it (ADR 0002).

## The known limits

- The secrets scan is **pattern-based**: a rail, not SAST.
- The SBOM is derived from the lockfile, not from a full tool analysis.
- The AWS recipe is a Terraform **sketch**; no terraform runs in the gate.
- The deploy path needs a real cloud account; only the static workflow runs
  in CI.
- The host placeholders in `deploy/` (`api.example.com`, the digest, the
  account ids) are **not** the three rename tokens, so `rename.sh` will not
  rewrite them.

## Stack and contracts

Node **>= 24** - TypeScript **5.9** - Vite **7.3** - Vitest **5.1** -
ESLint **9.39** + typescript-eslint **8.72** - Prettier **3.10** - pnpm
**11.10** with a committed `pnpm-lock.yaml`. No runtime framework.

The contracts live in `PLAYBOOK_DEVOPS_FRONTEND.md` (the deployment
contract), `PLAYBOOK_FRONTEND.md` (the SPA contract), `PLAYBOOK_TESTS.md`,
`PLAYBOOK_SECURITY.md`, `PLAYBOOK_URLS.md`, `PLAYBOOK_AUDIT.md`,
`PLAYBOOK_CLAUDE_CODE.md`, `AGENTS.md` and `docs/adr/`.
`.claude/learnings.jsonl` (created on the first `/learn`) records pitfalls
and preferences; grep it by `kind` before repeating similar work.
