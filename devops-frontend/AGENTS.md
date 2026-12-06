# `<app>` - agent instructions

Operating instructions for any coding agent working in this repository
(Claude Code, Codex, Cursor, Aider, Gemini ...). `<app>` is a **web deploy
kit**: a tiny static SPA plus the pipeline that builds, seals, renders,
publishes, probes and rolls back a deployable artifact. It is not the client
application - that belongs to the `frontend/` kit.

`CLAUDE.md` is a symlink to this file. Keep one source of truth.

## Hard rules

- **English only** in code, comments, UI copy, docs, test names and tool
  descriptions.
- **`make ci` green before you declare a change complete.** Plausibility is
  not correctness: read the output.
- **Never fabricate** paths, API names, env vars, test results or commit
  hashes. Read the file or run the command.
- **Touch only what the request needs.** No drive-by refactors.
- **Never use an em dash.** ASCII hyphens only, everywhere.

## Never

- **No per-environment rebuild.** One artifact serves every environment; the
  differences are `dist/config.json` and the edge configuration. A build
  step that reads an environment variable is a BLOCK.
- **No host feature in application code.** `src/` never imports a host SDK
  (no `wrangler`, no `next`, no `firebase`, no `@aws-sdk/*`) and never
  hardcodes a host URL. Host features live in `deploy/`.
- **No secrets.** The bundle and `config.json` are public: they are fetched
  by every browser. `scripts/seal-dist.sh` scans `dist/` and fails closed.
- **No `unsafe-inline`, no `unsafe-eval`.** The shell has no inline
  script. A CSP crutch is a BLOCK.
- **No remote code.** No `eval`, no `new Function`, no script fetched from a
  URL.
- **No stored long-lived deploy credential.** OIDC federation, or a scoped
  token in a protected environment.
- **Never delete the previous release's assets.** A tab left open on an old
  shell still asks for them. Purge only the entrypoints.

## Layout

```
<app>/
├── src/                        # the tiny SPA: config, version, chunk recovery
│   ├── config.ts               #   the strict runtime-config schema and loader
│   ├── version.ts              #   the version comparison and the watcher
│   ├── chunk-recovery.ts       #   the one-shot reload guard
│   ├── main.ts                 #   the boot sequence
│   └── styles.css
├── public/                     # copied verbatim into dist/
│   ├── _headers                #   the CANONICAL cache and security policy
│   ├── _redirects              #   canonical redirects (NOT the SPA fallback)
│   ├── robots.txt
│   └── .well-known/security.txt
├── config.template.json        # the runtime config source (never in public/)
├── deploy/                     # the host recipes
│   ├── cloudflare/wrangler.jsonc
│   ├── aws/main.tf
│   └── nginx/{Dockerfile,nginx.conf}
├── scripts/                    # seal · render-config · smoke · rename
│   │                           # · verify-template · leak-guard · lint-*
│   │                           # · instruction-budget · install-claude-runtime
│   │                           # · hooks/guard-bash.sh
├── tests/
│   ├── unit/                   # the artifact, seal, render and smoke contracts
│   └── architecture/           # the host-portability and no-secrets walls
├── evals/                      # native contract tests (node --test) + fixtures
├── .github/workflows/          # ci · deploy · rollback
├── docs/                       # 15 chapters + 3 ADRs
├── .claude/                    # agents · skills · commands · schemas · settings
├── PLAYBOOK_*.md               # the local contracts - read on demand
├── AGENTS.md                   # agent instructions; CLAUDE.md is a symlink to it
├── MEMORY.md                   # durable premise: the artifact, the rules, the gates
├── Makefile                    # install · ci · build · seal · render-config · smoke
│                               # · typecheck · lint · test · evals · verify
└── package.json · vite.config.ts · vitest.config.ts · tsconfig*.json
```

## The rules that carry the file

| #   | Rule                      | Where it lives                                                          |
| --- | ------------------------- | ----------------------------------------------------------------------- |
| 1   | Build once                | `scripts/render-config.sh` fails closed                                 |
| 2   | Immutable assets          | `public/_headers`, `tests/unit/artifact-contract.test.ts`               |
| 3   | Atomic release            | `.github/workflows/deploy.yml`, `rollback.yml`                          |
| 4   | Untrusted browser         | `scripts/seal-dist.sh`, `tests/architecture/no-bundled-secrets.test.ts` |
| 5   | Independent deploy        | The ordering in `docs/08-release-and-rollout.md`                        |
| 6   | Preview per pull request  | The rules in `docs/07-environments-and-previews.md`                     |
| 7   | Measure real users        | The health gates in `docs/08-release-and-rollout.md`                    |
| 8   | No long-lived credentials | The OIDC setup in `deploy.yml`                                          |
| 9   | Portable by design        | `eslint.config.mjs`, `tests/architecture/host-portability.test.ts`      |

## Gates

```sh
make ci                  # pnpm typecheck + lint + test + build
pnpm run typecheck       # tsc -p tsconfig.json + tsconfig.test.json, no emit
pnpm run lint            # eslint . (type-aware rules + the host-portability wall)
pnpm run test            # vitest run (artifact, script and architecture suites)
pnpm run build           # vite build -> dist/
pnpm run evals           # node --test evals/contracts.test.mjs (native, zero deps)
pnpm run format          # prettier --write .   (pnpm run format:check to verify)
bash scripts/seal-dist.sh        # version.json, checksums, SBOM, the secrets scan
bash scripts/render-config.sh staging   # render and validate dist/config.json
                                       # (needs API_BASE_URL, REALTIME_URL,
                                       # FLAGS_URL, TENANT_BRANDING; it fails
                                       # closed without them)
bash scripts/smoke.sh --base-url https://example.com    # probe a deployed URL
bash scripts/verify-template.sh  # stages a renamed copy and runs every gate on it
```

The install is **frozen**: `pnpm install --frozen-lockfile --ignore-scripts`.
`pnpm-lock.yaml` is committed in this kit, and a pnpm v9 lockfile carries no
root package name, so `scripts/rename.sh` cannot invalidate it (ADR 0002).

## The TDD loop

Spec -> plan -> red -> green -> refactor:

1. `/spec` writes `docs/specs/<slug>.md`; `/plan` writes
   `docs/plans/<slug>.md`. Both name the environment, the artifact and the
   host.
2. Write the failing test first (`/tdd`, `tdd-guide`): a shell script that
   exits nonzero, a sealed artifact whose layout is wrong, a rendered config
   that fails validation. Watch it fail for the right reason.
3. Implement the minimum that makes it pass, then refactor with the suite as
   the safety net.
4. `/review` for the pre-landing checklist; `make ci` before declaring done.

The RED in this kit is usually not a TypeScript assertion: it is
`scripts/seal-dist.sh` exiting nonzero, `scripts/render-config.sh` failing
closed, or a smoke probe reporting a missing header.

## Who edits what

| Area                                                                                                        | Owner                                                             |
| ----------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| `docs/plans/`, `docs/specs/`, `docs/adr/`                                                                   | `planner`, `architect`                                            |
| `tests/**`                                                                                                  | `test-author`                                                     |
| `src/**`                                                                                                    | implementers (`build-resolver`, `tdd-guide`)                      |
| `scripts/**`                                                                                                | `build-resolver`, `tdd-guide`                                     |
| `deploy/**`                                                                                                 | `architect`, `build-resolver`                                     |
| `public/**`, `config.template.json`                                                                         | `architect`, `runtime-config-reviewer`                            |
| `.github/workflows/**`                                                                                      | `supply-chain-reviewer`, `architect`                              |
| `.claude/settings.json`, `.claude/manifest.json`, `.claude/schemas/**`, `scripts/install-claude-runtime.sh` | human only; an agent writes a proposal under `.claude/proposals/` |

## Multi-session rules

- One worktree per (feature, spec); name sessions `<feature>:<spec-id>`.
- Do not edit a feature claimed by another session - message its owner
  instead.
- Changing a shared shape (the config schema, the artifact layout, the
  header policy)? Message the dependents and tell the integrator.
- Never force-push a shared branch.

## Native `.claude` layer

`.claude/agents/` ships the roster across four divisions (`core`, `client`,
`security`, `testing`). `.claude/skills/` + `.claude/commands/` ship
reusable workflows; every command is a thin shim delegating 1:1 to the skill
of the same slug. New slugs are discovered by walking the tree - no registry
edit. `scripts/lint-agents.sh`, `lint-skills.sh` and `lint-commands.sh`
validate the tree against `.claude/schemas/`.

Skills: **`/spec`** (file the spec), **`/plan`** (write the plan),
**`/review`** (the pre-landing checklist), **`/release-prep`** (the evidence
bundle), **`/learn`** (append a lesson), **`/tdd`** (the red-green loop),
**`/verified-status`** (what was verified), **`/claim-check`** (evidence for
every claim), **`/new-web-deploy`** (a new host recipe), **`/csp-review`**,
**`/cache-policy-check`**, **`/release-readiness-web`**,
**`/rum-regression-analysis`**, **`/clean-room-rebuild`**,
**`/corpus-retrieval`**, **`/diagnosing-bugs`**, **`/domain-modeling`**,
**`/grilling`**, **`/research`**, **`/visual-review`**.

## Playbooks

Eleven local contracts ship next to this file: `PLAYBOOK_DEVOPS_FRONTEND.md`
(the deployment contract this kit implements), `PLAYBOOK_FRONTEND.md` (the
SPA contract the deployed app must still obey), `PLAYBOOK_TESTS.md`,
`PLAYBOOK_SECURITY.md`, `PLAYBOOK_URLS.md`, `PLAYBOOK_AUDIT.md` and
`PLAYBOOK_CLAUDE_CODE.md`.

They are **restrictions, not suggestions**: a change that contradicts one is
wrong until the playbook changes in the same pull request. They load **on
demand only**: `.claude/rules/playbooks.md` points at them by path, and they
are never `@`-imported, because the always-on set (this file plus the
path-less rules) must stay inside the harness budget.
`scripts/instruction-budget.sh` fails the build when it does not.

## Learnings

`.claude/learnings.jsonl` is an append-only, project-local log of pitfalls,
patterns and preferences discovered while working on `<app>` (created on the
first `/learn`). Grep it by `kind` before repeating work that resembles a
logged pitfall.

## Conventions

- The artifact contract is written once in `public/_headers` and expressed
  natively per host. When the two diverge, the canonical file is the
  contract.
- The runtime config is public. A field that could hold a secret does not
  belong in it.
- The shell renderer and the browser parser enforce the **same** schema. A
  divergence between them is a bug.
- The shipped SPA is plain TypeScript with **no React**: the app layer
  belongs to the `frontend/` kit (ADR 0003).
- This project was instantiated from a template: the three substitution
  tokens documented in `scripts/rename.sh` were replaced at instantiation
  time. If one survives verbatim outside the frozen fixtures, it is a bug,
  not a template artifact.
