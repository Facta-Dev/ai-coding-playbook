# Changelog

All notable changes to the playbook set. The format follows Keep a Changelog;
the set uses semantic versioning per playbook and a dated entry per change.

## 2026-12-27 — 1.13.0

### Added

- A per-project Codex CLI installer for the shared SDD/TDD workflow, recon,
  advisor and code-scout. It bundles the SDD templates, preserves project
  guidance and checks for conflicts before installing.
- CI exercises preview, install, verification, repeat installs and collisions
  in disposable projects.
- Codex CLI usage examples cover CodeGraph MCP, Graphify queries, index
  creation and refresh, and discovering and invoking installed plugin skills.
- The five UI/UX plays join the root catalog and `manifest-codex.json`:
  [`PLAYBOOK_UI_UX.md`](PLAYBOOK_UI_UX.md) (shared UI, interaction and
  accessibility contracts), [`PLAYBOOK_AUTH_UI_UX.md`](PLAYBOOK_AUTH_UI_UX.md)
  (authentication screens and flows),
  [`PLAYBOOK_USER_AUTH_UI_UX.md`](PLAYBOOK_USER_AUTH_UI_UX.md) (the
  authenticated user workspace), [`PLAYBOOK_ADMIN_UI_UX.md`](PLAYBOOK_ADMIN_UI_UX.md)
  (the administrator console) and
  [`PLAYBOOK_LANDINGS_UI_UX.md`](PLAYBOOK_LANDINGS_UI_UX.md) (public landing
  pages and conversion) — the first four split into `_PART<n>` companions
  (`UI_UX` also carries a `_DESKTOP` cross-platform companion).
- The Codex user kit ships as the Codex twin of the claude kit:
  [`kit/codex/`](kit/codex/) carries the sources — the provider launchers
  [`bin/ollama-codex.sh`](kit/codex/bin/ollama-codex.sh) and
  [`bin/openai-codex.sh`](kit/codex/bin/openai-codex.sh), installed as
  `codex-ollama` (Ollama workhorse, per-run `CODEX_OLLAMA_MODEL`) and
  `codex-openai` (the OpenAI login) — plus `agents/`, `skills/`,
  `templates/` and `AGENTS-codex.md`;
  [`scripts/codex-kit/`](scripts/codex-kit/) installs that kit
  (`bootstrap-codex.sh`, `install-codex.py`, `install-ai-tools-codex.py`,
  `configure-repo-codex.sh`, `generate-playbooks-codex.py`) and
  `test_install-codex.py` guards it with 19 disposable-home regression tests.

### Fixed

- The 1.12.2 copy drift: the SDD-cadence rule 5 (branch-and-worktree cadence
  → `MASTER_PART2` §4.12) had landed only in the root
  [`PLAYBOOK_CLAUDE_CODE.md`](PLAYBOOK_CLAUDE_CODE.md) while all 16 kit copies
  lacked it — silently synced this wave; all sixteen stacks carry the rule
  again.

## 2026-12-18 — 1.12.2

### Added
- The SDD branch and worktree cadence (MASTER_PART2 §4.12 — new heading,
  observability/cost/security renumbered to 4.13/4.14/4.15; CC rule 5
  points at it): features run planning → executing → checking → done as
  TDD slices on a branch living in a `.claude/worktrees/<feature>/`
  worktree; every SDD step ends committed and pushed to the feature
  branch; consolidation into `dev` happens through a PR at *done*
  (spec-verified, gates green), and `main` receives tested states only
  through a second PR — no direct pushes to `main`, ever.

## 2026-12-14 — 1.12.1

### Added
- The changelog convention: `CLAUDE.md` states it (every change ships a dated
  entry here in the same change, once the work is finished) and `README.md`
  indexes it (`### Changelog` with a one-line synthesis of the latest change).
- Final numbers of the pack eval campaign: the nine `claude plugin eval`
  cases run on the Ollama workhorse (`--model sonnet`, staged workspaces)
  score a positive skill delta on all nine cases (Δ +0.20 … +0.87, mean
  +0.54 after the grader polish round). The
  campaign diagnosed the harness along the way: `--trust-plugin` is required
  outside a TTY, `--scaffold` stages the workspace (without it every grader
  fails structurally), `--model` must be pinned (the harness default resolved
  the escalation tier), `focus: trace` is the only grader enum CLI 2.1.x
  accepts, and the turn/timeout limits live in both `case.yaml` and
  `prompt.md` (the prompt wins).

### Changed
- The changelog convention is now stated in `kit/CLAUDE.md` too, so every
  newly configured repository adopts it with the kit. All twenty-one
  Beautiful packs carry the convention this round (their own commits).
- **ei2 agent fragmentation.** Every Beautiful pack carries one net-new
  methodology agent customized by Facta-Dev from the ei2 library
  (https://facta.dev/products/ei2, MIT): robustness reviewers for the five
  backend packs and the infrastructure pack (aap-robustness +
  gar-component-spine), a design-critique reviewer for the eight UI packs
  (specialist-design), a tool-surface reviewer for the MCP pack
  (gar-tool-using), a CLI ergonomics reviewer for the two CLI packs
  (specialist-engineering), channel-listing optimizers for the three
  delivery packs and a deployed-site AEO auditor for the frontend delivery
  pack (gtm archetypes). Each agent keeps the source methodology, re-anchors
  every example to the pack's own play sections, cites its provenance line,
  and credits the source package in the pack's CREDITS.md; each pack's README
  carries the attribution sentence.
- **Platform review agents for the devops series** (Facta-Dev authored from
  the plays, not ei2 — no platform methodology exists there):
  `terraform-reviewer`, `kubernetes-reviewer` and `github-actions-reviewer`
  in `beautiful-devops` (INFRA §3-§4/§5/§12 + Appendices A-D: OIDC trust for
  CI on AWS with the GCP/Azure equivalents named), `cloud-deploy-reviewer` in
  `beautiful-devops-frontend` (the §4 recipes for Cloudflare Workers, AWS
  S3+CloudFront, GCP/Azure and self-hosted), and `container-image-reviewer`
  in `beautiful-devops-cli` (Docker channel §5.5-§5.6, signed-image posture).
  Each is the judgment layer above the packs' existing machine rules —
  `devops-mobile` and `devops-extension` deliberately carry none: their
  delivery surfaces are store-native with no cloud-infrastructure scope.
- The series registry sweep: all eighteen older Beautiful siblings were
  updated to the twenty-one-companion registry (the three delivery packs
  added) and pushed to `Facta-Dev`; each repo records its own dated
  changelog entry.
- `kit/VERSION` 1.12.1.
- **DigitalOcean is a first-class deploy target.** `PLAYBOOK_DEVOPS_FRONTEND.md`
  gains §4.8 (App Platform static or Spaces + CDN) inside §4's recipes, the
  §4.2 selection matrix carries the row, `PLAYBOOK_DEVOPS_INFRA.md` D1/D3
  name DO as a primary-cloud/substrate option (DOKS, App Platform) and
  Appendix D states the honest CI-trust difference (scoped deploy tokens — no
  workload-identity federation equivalent, verified 2026-12-14).
  `cloud-deploy-reviewer` in `beautiful-devops-frontend` audits both DO
  shapes; the kit copy and the pack mirror ship the same recipe.
- **`PLAYBOOK_FRONTEND.md` split to clear the set's last lint warning.** Split by
  concern into `PLAYBOOK_FRONTEND_PART2.md` (per-page internationalization,
  design system, delivery pipeline and the acceptance checklist), with a Parts
  index, one manifest entry per part, rewritten `§` references, and the byte
 mirrors updated across the ten kits and the two pack mirrors that carry
  the play. `playbook-lint` now passes with **0 warnings** at 57 playbooks.

- **The blueprint flow is provider-neutral.** The the-architect fork's
  `blueprint-writer`/`blueprint-validator` subagents switched `model: opus`
  → `model: inherit` (the design-quality choice stays with the running
  session — Ollama and subscription alike) and the README prerequisites
  stopped assuming a Claude subscription; registered in
  `PLAYBOOK_BLUEPRINT.md`'s companion table. Both changes went upstream as
  PRs from the fork (comment-sync + provider-neutral agents).

- **Installer fixes from a clean-server bootstrap** (2026-12-15/18):
  `install-ai-tools.sh --dry-run` no longer installs for real — the rtk linux
  download path is preview-gated, the hooks/rules `mkdir` moved after the
  gate, and every release-tarball temp dir is removed in every path;
  `codebase-memory-mcp` on Linux now installs the **-portable (static)
  build pinned to v0.13.0** (its rolling linux asset began requiring glibc
  2.43 — Ubuntu 24.04 ships 2.39, and the discarded-stderr version echo hid
  the dead binary behind a green bootstrap) and the step fails loudly unless
  the installed binary answers `--version`.

- **The routing policy changed: every class runs on the open-source Ollama
  workhorse.** `kit/model-router.json` routes `debugging`/review to
  `sonnet`/`high` alongside `implementation` (`sonnet`/`medium`) — the
  escalation tier (`opus`/`deepseek-v4-pro`) is out of the routing entirely
  (owner rule 2026-12-15; antecedent: the 429 of 2026-12-09 and the first
  eval round's 5x burn). Runbook §5.1 rewritten, the §6 per-repo blocks and
  the kit/root `CLAUDE.md` bullets now teach the workhorse rule, and the OCR
  spec-verification tier example moved to `glm-5.3-flash:cloud`.

- **The series shipped its releases.** All twenty-one packs carried a patch
  version bump with compare-link refs (plugin.json,
  `.claude-plugin/plugin.json` and `marketplace.json` kept in lockstep — the
  pack checker enforces it): the ei2-customized agents, the platform
  reviewers, the changelog convention and the registry refresh are now
  installable through the marketplaces. One real checker bug surfaced and was
  fixed in the pack's own harness: `_mentions_version` rejected the canonical
  trailing `compare/vA...vB` ref (the dot-lookbehind blocked the tag's own
  dot) — the lookbehind now blocks digits only, so `0.1.20` and `-rc1` still
  never count for `0.1.2`.
- **The machine kit was brought to zero/zero.** `kit_check.py` full over
  `~/.claude`: 52 pre-existing errors and 87 warnings → 0/0. Fixed: empty
  stub skill dirs removed, a stale project-specific duplicate agent archived
  to the kit backups, 24 vendored agents renamed to kebab-case front matter,
  3 scientific skills with name≠dir fixed, six business-prompt strays moved
  out of `agents/`, the vendored-corpora 500-line cap now warns instead of
  erroring, plugin-managed front-matter keys accepted, router-generated
  agents exempt from the least-privilege notice (the router owns them), and
  body-size checks scoped to the authored kit. Two plaintext API keys found
  in the settings env moved to `~/.zshrc` exports (settings.json cleaned with
  a backup; the keys never printed). The user kit was re-installed at
  **1.12.1** (`--provider=both`: both overlays and both launchers, neutral
  settings) and verified: kit_check 0/0, installer self-test 42/42,
  marketplace self-test green, the five devops pack plugins installed/updated
  from GitHub with `deploy-intake` present in the installed hub.- **The standard deploy shape is now a named contract.** `PLAYBOOK_DEVOPS_INFRA.md`
  §1 D16: the base production shape is **Cloudflare Tunnel → docker-compose
  (Nginx edge → backend and/or frontend)** on one host, **GitHub Actions as
  the deploy vehicle** (build → registry → `compose pull && up -d`, digests
  pinned), with managed Kubernetes (T1+) and Terraform-managed landing zones
  as add-ons scaled into by ADR. §2.1 states the shape, its vehicle,
  secrets/backup posture and its honest single-failure-domain limits;
  Appendix G is the testable sketch (compose + nginx + cloudflared +
  workflow). `beautiful-devops` is now the **hub of the devops sub-series
  (1:n)**: it routes to the four delivery packs and carries the
  provider-general deploy configuration (self-hosted, DO/AWS/GCP/Azure
  substrate + CI-trust table) with a `deploy-intake` agent asking the
  owner's three questions (what: backend/frontend/both · where: provider ·
  form: the standard shape or a named add-on) before routing.
- **The blueprint lineage is registered.** The kit's `blueprint` skill is
  adapted from **the-architect** (MIT, Enrique Rocha) — its upstream moved to
  `soyenriquerocha/the-architect` (was `Hainrixz`), so the CREDITS source
  line was updated. The upstream is now a **reference clone**
  (`install/repos.txt`, **maintained fork** `Facta-Dev/the-architect` — the
  local clone wires `upstream` to the author and `origin` to the fork, so
  upstream evolution flows in with `fetch upstream` + fast-forward merge +
  push, and bugs are fixed in the fork and PR'd upstream (the companion
  table in `PLAYBOOK_BLUEPRINT.md` and the README §4.1 row registered): its
  plugin/clone mode carries the full v2 knowledge corpora (14 shapes, 5
  runtime tracks, 18 capabilities) and its own three subagents for
  standalone use — the kit skill stays normative inside this set. Registered
  in the pack-installer self-test's UNPACKED list alongside `archify`
  (reference clones installed on demand, not machine defaults).

## 2026-12-13 — 1.12.0

### Added
- **DEVOPS delivery series completed.** `PLAYBOOK_DEVOPS_CLI.md` (npm, GitHub
  Releases, Homebrew, WinGet, Scoop, apt/rpm, Docker, update channels),
  `PLAYBOOK_DEVOPS_MOBILE.md` (signing, store releases, staged rollout, OTA)
  and `PLAYBOOK_DEVOPS_CHROME_EXTENSION.md` (Chrome Web Store, Edge, Firefox,
  enterprise channels) join the set. Registered in `manifest.json`
  (`depends_on` now points at the existing `DEVOPS_INFRA` id),
  `install/repos.txt` and the `install-skill-packs.sh` PACKS table; the README
  set, series and sibling tables count twenty-one Beautiful-series companions.
- Three companion pack repos built from the `beautiful-devops` template:
  `beautiful-devops-cli`, `beautiful-devops-mobile` and
  `beautiful-devops-extension`, each with the three-skill shape distilled from
  its play. They are local git repos in the working set, pending the push to
  `Facta-Dev` before a remote bootstrap or pack install.

### Fixed
- Duplicate `beautiful-desktop-gpui` row in `install/repos.txt`.
- The `services-slices` diagram still read "base fragment · ollama fragment"
  after the provider-overlay move.

## 2026-12-10 — 1.11.0

### Added
- **Dual-provider launchers.** A machine with both a Claude subscription and
  an Ollama plan runs `install-user-kit.sh --provider=both`: the user settings
  stay provider-neutral, both overlays land in `~/.claude/providers/`
  (`ollama.json`, `anthropic.json`), and the `claude-ollama` /
  `claude-anthropic` wrappers land in `~/.claude/bin/` with symlinks in
  `~/.local/bin` (`--bin-dir` overrides). Both share one config directory —
  kit, agents, memory, history, plugins and `/login` — and each runs
  `claude --settings <overlay>`; `claude-ollama` keeps the three Ollama tiers,
  `claude-anthropic` neutralizes the Ollama model pins for the subscription.
  `bootstrap.sh` and `configure-repo.sh` accept `both`; a repo gets the
  `<!-- model-routing:both -->` block (routing runbook §6).
- `install-user-kit.sh --self-test`: 42 assertions over the install matrix
  (fresh dual install, legacy migration, gateway passthrough, Ollama default,
  `--no-settings`, `--dry-run`, idempotent re-run, bootstrap/configure
  wiring), run in a temporary directory; wired into CI.

### Changed
- `--provider=anthropic|both` now removes the provider env keys whose value
  still equals the shipped Ollama overlay from `settings.json`, after a
  backup. This migrates an existing `--provider=ollama` install without
  touching a user-modified endpoint or token.
- `kit/settings.ollama.json` moved to `kit/providers/ollama.json`;
  `kit/providers/anthropic.json` is new. The installer references, the README
  file table and the install guide follow the new paths.
- `kit/CLAUDE.md` and `CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md` document the
  overlay/launcher pair; `ollama launch claude` is marked superseded by
  `claude-ollama` (it still works but flattens the tiers).

## 2026-12-09 — 1.10.2

### Fixed
- `kit/model-router.json`: `implementation` now targets `sonnet`/`medium`
  instead of the built-in `opus`/`medium`. Routine feature work on the
  escalation tier exhausted the Ollama weekly quota, and the first 429 killed
  a running implementation loop. `debugging`, `architecture` and `extreme`
  stay on `opus`; the router's session table is rendered from these targets,
  so the advertised tier follows the config.
  `CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md` §5.1 documents the target.
- Installed machines: a persisted `"model": "opus"` in
  `~/.claude/settings.json` (the documented autoswitch side effect) made every
  bare `claude` start on the escalation model. Reset it to `sonnet`; the kit
  installer already warns on the drift.
- `scripts/claude-kit/install-ai-tools.sh`: the graphify SQL-grammar check now
  reads the shim's shebang and repairs through the owning installer (pipx or
  `uv tool`). A `uv tool`-managed graphify previously got a pipx-only warning
  and kept indexing `.sql` files as empty.
- `kit/rules/memory-ops.md`: the cross-session cost view uses
  `cccost models --repo <name> --last 7`; the `--last` window now skips old
  transcripts before parsing.

## 2026-12-08 — 1.10.1

### Added
- README: an 8-second looping WebP demo at the top, linking to the full
  60-second film on YouTube.

## 2026-12-08 — 1.10.0

### Added
- `install-user-kit.sh` is versioned: `kit/VERSION` plus a per-file hash
  record in `<dest>/kit-state.txt`. Re-running updates unedited files, keeps
  edited ones with a warning, and backs up every overwrite. A pre-1.10.0
  install updates kit-owned files automatically and keeps `CLAUDE.md` and
  `model-router.json` unless `--force` is given.

## 2026-12-08 — 1.9.9

### Added
- `install-ai-tools.sh --only=cost-sync`: installs the user-scope Stop hook
  and merges it into `settings.json` (idempotent, backed up), matching
  `knowledge-sync`.
- `kit/model-router.json`: the model-router v2 template (review and OCR
  prompts extend `debugging` -> `opus`/`high`), installed by
  `install-user-kit.sh` and documented in the routing runbook section 5.1.

### Fixed
- `.claude/.costs.json.*` is ignored in the playbook, every kit and every
  Beautiful repo; `configure-repo.sh` writes the entry for new repos.
- The canonical `scripts/hooks/cost-sync.sh` serializes its read-merge-write;
  all eighteen Beautiful repos carry byte-identical hook copies.

## 2026-12-08 — 1.9.8

### Added
- Open Code Review (`ocr`, `Facta-Dev` fork): `install-ai-tools.sh --only=ocr`
  builds the clone and installs the CLI; `tdd-cycle` runs the LLM-free
  `ocr delegate preview|rule` gate per slice, and `spec-verify` runs a native
  `ocr review` with a tier different from the implementer.
- `CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md` section 5.1 documents
  `~/.claude/model-router.json`: review and OCR prompts extend the `debugging`
  class (`opus`/`high`), with the OCR tier table (delegate = no model).
- `README.md` section 4.4 and `PLAYBOOK_INSTALL.md` section 4.2 list the tool;
  `install/repos.txt` registers it under `tools`.

### Changed
- The eighteen Beautiful review skills (repo-local and distributable) carry the
  same Open Code Review pre-pass; each pack's README toolchain table and
  CHANGELOG record it.
- All eighteen Beautiful repositories were scanned with Open Code Review over
  `scripts/` and `tests/`: 371 findings, 162 fixed, 212 skipped with a reason,
  every suite green.

## 2026-12-07 — 1.9.7

### Added
- `kit/rules/diagrams.md`: architecture diagrams are generated with the
  Archify skill into `docs/architecture/` (HTML plus the typed JSON source),
  with the standard C4/slices/auth/outbox/dataflow/lifecycle set.
- `PLAYBOOK_INSTALL.md` section 4.3: Archify installation and use, plus Terrain
  as an optional evaluation (desktop/CLI commands, freshness and scope rules).
- Every Beautiful pack ships the same Archify diagram rule.

## 2026-12-06 — 1.9.6

### Changed
- `PLAYBOOK_FRONTEND.md` translated to English end to end (frontmatter, structure,
  code, tables and diagram geometry preserved); the nine kit copies and the two
  Beautiful playbook copies were re-synced.
- The frontend/app and frontend/deploy contracts are linked:
  `PLAYBOOK_DEVOPS_FRONTEND.md` section 3.3 defines the handoff from the
  application build, `PLAYBOOK_FRONTEND.md` section 9.1 points at the deploy
  contract, and `devops-frontend/scripts/deploy-frontend.sh` (plus
  `make deploy-frontend`) builds the app, replaces `dist/`, seals it and renders
  the runtime config in one command.
- `beautiful-react` 0.3.3 and `beautiful-devops-frontend` 0.1.1 cross-reference
  the deploy pair and carry the handoff rule.

## 2026-12-06 — 1.9.5

### Changed
- `PLAYBOOK_FRONTEND.md` §7.3 now shows the declarative D3 pattern (React
  renders the SVG, d3 supplies math only, `ChartEmpty`/`ChartDataTable`) and
  §7.4 documents the focus-trap/reduced-motion requirement; every kit copy was
  re-synced.
- `frontend/scripts/landing/landings-optimize.py`: an idempotent pre-deploy
  recompression step (bands q35 under the scrim, cards q65, heroes untouched)
  with a `make landings-optimize` target; mirrored in the beautiful-react
  pipeline.

## 2026-12-06 — 1.9.4

### Added
- `frontend/.claude`: path-scoped `frontend`, `landings`, `urls` and `security`
  rules, the `landing-reviewer` and `react-performance-reviewer` agents, and the
  `premium-landing` skill + command, adapted from facta_frontend's rules and
  roles to this kit's React 19 / Vite 7 / CSS-var / per-page-i18n / declarative
  D3 / ProductSheet implementation. Plugin-component skills were not copied.

## 2026-12-06 — 1.9.3

### Added
- `frontend/`: a bottom-center `ProductSheet` (max 40rem, full-bleed native
  10:4 banner through SmartImage, hook/value/proof copy, Close / View more /
  Buy, focus trap + Escape + reduced-motion) driven by the landing manifest and
  per-card `modal.*` copy. Landing cards are buttons that open it.
- `frontend/`: premium landing sections (eyebrow, scrimmed photo band,
  modal-triggered feature cards, closing CTA) and the matching tokens.
- `beautiful-react` 0.3.0: product-sheet and premium-landing rules, review
  findings, a `product-sheet` example, the modal-hero asset row and contract
  tests (rel=noopener, 10:4 banner, card/copy parity).

## 2026-12-06 — 1.9.2

### Changed
- `frontend/` kit modernized to `PLAYBOOK_FRONTEND.md` v2: brand manifest and
  semantic tokens, per-page `{page}_{lang}.json` i18n, the four experience
  domains (`landings`, `auth`, `user`, `admin`), D3 charts, Motion modal,
  SmartImage, pagination with URL state and an accessible dialog. The
  lead-detail demo is replaced by the paginated leads list.
- The kit ships the brand-driven landing-asset pipeline (backgrounds, cards,
  icons, OG images, AVIF, manifest) under `scripts/landing/`, with offline
  tests and ADRs.
- Charts follow the deino pattern: React renders the SVG and d3 is math only
  (no d3-selection/axis/transition), with empty/tooltip states, a visually
  hidden data table and theme-bound colors. Pagination gains windowed page
  chips, `aria-current`, real fetch-disabled state and URL sync; the SDK
  validates responses instead of casting; the leads view gains Empty /
  ErrorState / Skeleton; the landing gains a baked scrim, card text and hero
  details; auth gains a split layout with `aria-describedby` error linkage;
  the token set gains radius, motion, elevation, focus-ring and typography.
- `beautiful-react` pack v0.2.0 carries the deino-derived rules, examples and
  lints (declarative charts, SDK validation, explicit RBAC matrix, state
  trichotomy).

## 2026-12-06 — 1.9.1

### Added
- `PLAYBOOK_DESKTOP_GPUI.md` (normalized from the stray draft, split into four
  parts), registered in `manifest.json`, README and MASTER.
- `desktop-gpui/`: a runnable Rust GPUI desktop template. The default gate is
  headless (portable crates + view-models, 170 tests + 19 evals, pinned
  lockfile, cargo-deny, 15-stage verify); the `ui` feature gate is opt-in and
  requires the GPUI platform dependencies.
- `beautiful-desktop-gpui` pack, published as a Facta-Dev repository and
  registered in `install/repos.txt`, install-skill-packs, generate-playbook-rules,
  blueprint-lint and the series registry (18 implementations, 16 kits).

### Changed
- `check-playbook-copies` (16 kits), README kit/copy tables, MASTER §12.3,
  MEMORY and the CI instruction-budget loop include `desktop-gpui`.

## 2026-12-05 — 1.9.0

### Changed
- `configure-repo.sh` no longer installs a stack kit's `.claude` plane into an
  existing repository. The kits are runnable template skeletons whose
  `<app>`/`<APP>`/`<scope>` placeholders and template-specific architecture
  paths would replace the target repo's own architecture, and the install
  collided with existing agent names. `--kit` now fails with the two correct
  flows: a new app is `cp -R <kit> <repo>` plus the template's
  `scripts/rename.sh <slug> <scope>`; an existing repo gets the generic
  wiring plus its Beautiful skill pack.
- `bootstrap.sh` stops mapping cloned Beautiful repos to stack kits and
  documents the template-vs-install split in its next-steps output.
- `PLAYBOOK_INSTALL.md` §4 (1.1.0), `PLAYBOOK_CLAUDE_CODE_PART3.md` §20-21
  (1.1.0), the root README and the install-tree diagram document the split.

## 2026-12-05 — 1.8.2

### Added
- `PLAYBOOK_CLI_RUST.md` (split into three parts) and
  `PLAYBOOK_DEVOPS_FRONTEND.md`, registered in `manifest.json` and the README /
  MASTER catalogs; dangling dependencies and prose references cleaned.
- `cli-rust/`: a runnable Rust CLI/TUI template (3-crate workspace, clap mode
  router, layered config, exit-code/JSON contracts, terminal sanitizer,
  `.claude` layer, contract evals, three-OS CI, staged verify gate).
- `devops-frontend/`: a static-frontend deployment kit (artifact contract,
  Cloudflare/AWS/Nginx recipes, seal-dist with SBOM/checksums/secrets scan,
  fail-closed runtime config, smoke probes, tests and the same gate surface).
- `beautiful-cli-rust` and `beautiful-devops-frontend` packs, published as
  Facta-Dev repositories and registered in `install/repos.txt`,
  install-skill-packs, generate-playbook-rules, blueprint-lint, README §3.4
  and MASTER §12.3.

### Changed
- `check-playbook-copies` (15 kits), the README kit table and the CI
  instruction-budget loop now include both kits; per 1.9.0 they are template
  skeletons consumed by `cp -R` + `scripts/rename.sh`, never `--kit` installs.

## 2026-12-01 — 1.8.1

### Fixed
- `blueprint-lint.py` M5 no longer flags inline object shapes written in prose (an error
  envelope listing its fields) as template placeholders; the self-test gains the
  object-shape and real-placeholder cases (27 cases).

## 2026-12-01 — 1.8.0

### Added
- `beautiful-devops`: the fifteenth Beautiful implementation — a three-skill
  pack (`devops-best-practices`, `devops-review`, `devops-port`) for
  `PLAYBOOK_DEVOPS_INFRA.md`, plus a stdlib policy pack of ten proven rules
  (mutable tags, registry allowlist, resources, pod security, host access,
  default-deny NetworkPolicy, wildcard IAM, pinned IaC, inline secrets,
  signed-image admission), each with failing and passing fixtures and a
  documented Conftest/Kyverno portability path.
- The pack registry, README §3/§3.4/§4.1, MASTER_PART3 §12.3, install/repos.txt
  and MEMORY now carry fifteen implementations (the kit count stays thirteen).

## 2026-12-01 — 1.7.0

### Added
- `PLAYBOOK_DEVOPS_INFRA.md` (DEVOPS_INFRA): the platform contract — landing
  zone and identity, infrastructure as code, the Kubernetes baseline, data
  services, networking and edge, observability, reliability and DR, isolated
  pools for untrusted workloads, FinOps. Registered in the manifest, README
  §3, MASTER §1.1 and the PART3 §7 routing matrix; front matter and internal
  references repaired to existing playbooks.
- `V-INFRA-1` in the verify register for the dated Kubernetes/Gateway API
  claims.

## 2026-12-01 — 1.6.0

### Added
- `PLAYBOOK_MCP_CODE_MODE_RUST.md` (MCP_CODE_MODE_RUST), split into a
  `_PART2` companion: the Rust MCP + Code Mode contract — tools as inbound
  adapters, meta-tools for progressive discovery, sandboxed script execution
  with no ambient authority, plan-bound approvals, journaled/idempotent calls,
  layered authorization and the release gates. Front matter repaired
  (`CLAUDE` → `CLAUDE_CODE`), internal name contradictions unified
  (`mcp-contracts`, `effect_class`) and part-crossing refs rewritten.
- `beautiful-mcp`: the fourteenth Beautiful implementation — a three-skill pack
  (`mcp-best-practices`, `mcp-review`, `mcp-port`) that teaches and enforces
  the MCP contract, plus a drop-in clippy config.
- `V-MCP-1` and `V-MCP-2` in the verify register for the dated protocol claims.

### Changed
- The series is fourteen implementations; the kit count stays thirteen —
  `beautiful-mcp` implements the MCP platform contract and has no kit of its
  own.

## 2026-12-01 — 1.5.0

### Added
- `PLAYBOOK_BLUEPRINT.md` §4.1: the Facta tooling map — which working-set
  repository serves each design phase (discovery, brownfield map, diagrams,
  version research, generation, build loops, cost).
- §4.2: model tiers for the design session, pointing at the routing runbook
  instead of restating the aliases.
- Blueprint `Series fit` (lint M10): §2 of every emitted blueprint names the
  kit and its Beautiful repository as a pair, or an `EXCEPTION` with a reason;
  the fail list gains rows 17–18 and the validator a ninth category.
- Brownfield rules: pins come from the repository's lockfile, and an artifact
  target with no source tree is mapped with REA.
- Handoff pointers to `package_builder`, `ei2` and the cost tracker, each with
  a manual fallback — pointers, not dependencies.
- CI runs `blueprint-lint.py --self-test`; the self-test asserts the hardcoded
  kit→Beautiful pairs match the `KITS` generator map.

### Changed
- Every kit's generated `.claude/rules/playbooks.md` links the pre-code design
  contract.
- `blueprint-lint.py` covers M1–M10 (26 self-test cases).

## 2026-11-30 — 1.4.0

### Added
- `PLAYBOOK_BLUEPRINT.md` (BLUEPRINT): the pre-repo design contract — six
  modes (full, quick, brownfield, audit, refresh, next), the discovery →
  deep-dive → architecture → generate state machine, both confirmation gates,
  the per-step `Do` / `Done when` (EARS) / `Verify` / `Checkpoint` contract,
  the `tasks.json` DAG and resume protocol, role-based stack-compatibility
  traps, and a single fail list tagged `machine` (lint M1–M9) or `judgment`
  (validator). It sits before the SDD flow and hands off to it.
- `kit/skills/blueprint/` — the six-mode design skill plus `CREDITS.md`
  (adapted from the-architect, MIT, with the notice preserved).
- `kit/agents/blueprint-validator.md` (judgment audit) and
  `kit/agents/stack-researcher.md` (live pin resolution).
- `kit/templates/blueprint/` — the 20-section blueprint skeleton and the
  `tasks.json` schema.
- `scripts/claude-kit/blueprint-lint.py` — structural checks for an emitted
  blueprint or bundle (checks M1–M9, exit 0/1/2, `--self-test`).

### Changed
- `install-user-kit.sh` ships every `kit/templates/<dir>/*.md` (not only
  `sdd/`) and each adapted skill's `CREDITS.md` beside it, and installs
  `blueprint-lint.py` to `~/.claude/scripts/` beside `kit_check.py`.
- README, MASTER §1.1, PART3 §7, `kit/README.md` and `verify-register.md`
  register the new playbook and surface.

## 2026-11-23 — 1.3.7

### Changed
- Provider selection is explicit, never detected: `bootstrap.sh`,
  `install-user-kit.sh` and `configure-repo.sh` now require
  `--provider=ollama|anthropic`; `--provider=auto` is rejected and no local
  endpoint is probed. The two paths write different settings env and routing
  blocks, so the machine (or the operator) must say which one it is.
- `kit/rules/memory-ops.md` now also documents the PreToolUse gate (the first
  Read of an indexed file or grep for an indexed symbol is denied once with the
  exact CodeGraph call) and travels to every configured repo with the rest of
  the rule.

## 2026-11-22 — 1.3.6

### Added
- `install-ai-tools.sh` now installs six tools by default: the previous four
  plus `claudectx` (`npm install -g claudectx`, context audit; the script never
  runs `optimize --apply`) and `codebase-memory` (the
  `DeusData/codebase-memory-mcp` prebuilt release installed to
  `~/.local/bin`, plus one `mcpServers` entry in `~/.claude.json`). The plugin
  route is not used: the marketplace clone of the vendor's ~380 MB repo times
  out, and the vendor's `install` also writes hooks and instructions.
  `--only=` still selects a subset.
- `configure-repo.sh` seeds `MEMORY.md` when absent: the memory-ops protocol
  plus Decisions/Constraints/Pointers headings. User-owned after creation —
  never overwritten, so a hand-written premise stays intact; `--check` reports
  it as drift until seeded.
- `install/repos.txt` lists `horilla/claudectx` and
  `DeusData/codebase-memory-mcp` under `tools`, so the working set clones both.
- `PLAYBOOK_INSTALL.md` §4.2 documents the six-tool default.
- `install-ai-tools.sh --only=codebase-memory` now sets the deadlines that the
  vendor's 331 MB self-hash needs: `CBM_STARTUP_TIMEOUT_MS=90000` in the
  server's `env` and `env.MCP_TIMEOUT=180000` in `~/.claude/settings.json`
  (only when absent, idempotent, backed up). Without them the default 30 s MCP
  connect deadline loses the race against an 8–25 s startup hash.
- `scripts/hooks/cost-sync.sh`: Stop hook that bills the session transcript
  with the claude-code-cli-cost-tracker package and persists this repo's
  per-model sums (turns, input/output/cache and total tokens with USD
  alongside — token count is the performance signal; advisor, subagent and
  Workflow turns included) to `.claude/costs.json`. `configure-repo.sh` ships
  it, wires it on `Stop` beside `knowledge-sync.sh` (both indexes refresh at
  the end of every response), and ignores the file in `.gitignore`.
- `configure-repo.sh` now also seeds `MEMORY.md` and ships the Stop hooks;
  the docs' per-repo list matches the actual writes.
- The tracker's live meter now globs `subagents/**/*.jsonl` recursively, so
  Workflow agent transcripts bill into the status line too (both the
  `~/.claude` install and the `work/` clone are patched).

## 2026-11-22 — 1.3.5

### Changed
- `kit/agents/code-scout.md`: the digest contract is now line-counted — at most
  7 lines total, one bullet per line, no headings, no bold summary, no
  preamble. The earlier "<=300 tokens" cap was not enforceable by the model and
  produced 9-11 bullets plus section headers.

## 2026-11-22 — 1.3.4

### Fixed
- `install-ai-tools.sh` installs an `rg` shim at `~/.local/bin/rg` when
  ripgrep resolves only as a Claude Code shell function: `rtk rg` spawns a
  process and died with `No such file or directory` on every rewritten grep.
  Skipped when a real `rg` binary is on PATH; idempotent; `--dry-run` aware.

## 2026-11-22 — 1.3.3

### Added
- `kit/hooks/codegraph_gate.py`: a PreToolUse `Read|Bash` gate. The first Read
  of an indexed file is denied once per session with the exact
  `codegraph node -p <root> -f <rel>` call; the first `rg|grep|ag` for an
  indexed symbol with `codegraph explore`. Deny-once marker per session, a
  60-denies cap, fail-open without an index, `CODEGRAPH_GATE=off` kill switch.
- `kit/agents/code-scout.md` and `kit/skills/recon/SKILL.md`: reconnaissance
  agent returning a <=300-token digest from CodeGraph + Graphify, plus the
  skill that delegates to it.
- `install-ai-tools.sh` copies the gate into `~/.claude/hooks/` and merges the
  hook entry into `settings.json` only where codegraph is installed;
  `install-user-kit.sh` copies `kit/hooks/*` with the rest of the kit.

## 2026-11-22 — 1.3.2

### Fixed
- Skill frontmatter `name` is now the kebab-case directory slug
  (`name: add-handler`), not the `<app> Add Handler` display title. Claude Code
  refuses a name holding `<`, `>`, hidden or blank-like characters or over 256
  chars, so a copy installed before `rename.sh` ran loaded as a refused name;
  the display title stays in the `# ` heading and the description.
- `scripts/lint-skills.sh` (all 13 kits) errors when `name` differs from the
  skill directory; `skills.schema.md` documents the mode.
- Mirror repos under `work/beautiful*` carry the same fix.

## 2026-11-22 — 1.3.1

### Added
- `scripts/claude-kit/install-cost-tracker.sh`: installs the cost tracker and
  merges its status line and per-event hooks into `settings.json`, appending
  hook entries instead of replacing existing ones (`rtk` stays) and keeping a
  status line that points elsewhere. Idempotent, backed up; `--settings-only`,
  `--no-settings` and `--dry-run`.
- `bootstrap.sh` runs it as the last install step, so a fresh machine wires
  the cost tracker with no manual settings edit.
- `scripts/claude-kit/install-prereqs.sh`: verifies `git`, `curl`, `python3`,
  Node.js/npm and Claude Code, installing what is missing with `apt-get`
  (passwordless sudo) or Homebrew; runs first in `bootstrap.sh`. `--dry-run`.
- `install-ai-tools.sh` installs npm when RTK needs it and npm is absent.
- `scripts/claude-kit/install-plugins.sh`: registers and installs the README §2
  baseline plugins (`ecc`, `ponytail`, `rust-analyzer-lsp`,
  `claude-model-router-hook`) at user scope, which writes the
  `enabledPlugins` entry; idempotent, with `--only=` and `--dry-run`.
  `nanobanana@creding-plugins` has no public source and stays per-user.
- `bootstrap.sh` runs it after the kit check.
- `scripts/claude-kit/install-ai-tools.sh`: installs and wires the
  code-intelligence and token tools — `rtk` (hook + `RTK.md`), `graphify`
  (skill), `understand-anything` (plugin) and `codegraph` (MCP server) —
  idempotently, with `--only=` and `--dry-run`. Runs Graphify before CodeGraph
  because `graphify install` rewrites `CLAUDE.md`.
- `bootstrap.sh` runs it after the cost tracker.
- `bootstrap.sh` configures the playbook checkout itself with
  `configure-repo.sh` (routing block, `.claude/README.md`, project deny list,
  `.gitignore` entries), so the checkout a user installs from is wired too.

### Changed
- The base settings fragment sets `"tui": "fullscreen"`, so the fullscreen
  renderer (and its right-side `/diff` panel) is the default on a new install.
- `install-user-kit.sh` locks `settings.json` to mode 600 after the merge.
- `kit_check.py`: an oversized vendor skill (`graphify`, installed by
  `install-ai-tools.sh`) warns instead of erroring, so the validator no longer
  blocks the bootstrap on a skill this kit does not author.

## 2026-11-22 — 1.3.0

### Added
- `PLAYBOOK_DESKTOP_ELECTRON.md` and its `_PART` companions: the Electron
  (TypeScript) playbook, from the two-process trust model and the typed IPC
  envelope to Forge packaging, fuses, signing and the per-platform test matrix.
- The `desktop-electron` kit: a runnable Electron 45 + Vite + TypeScript
  template mirroring the `desktop` kit (main/core/preload/renderer, hexagonal
  slices, contracts, evals, `.claude` plane, verify pipeline).
- The `beautiful-electron` Beautiful-series implementation: skills
  (`electron-best-practices`, `electron-review`, `electron-port`), the drop-in
  ESLint lint unit with the `lints/check/` violation harness, examples, tests
  and the five Beautiful gates.
- `verify-register.md`: V-ELECTRON-1/2/3 (Electron 45 stack, support cadence,
  `net.WebSocket`/startup snapshot/ASAR integrity and fuses), owner
  `client-platform`, due 2027-03-31.

### Changed
- The Beautiful-series registry counts thirteen implementations (was twelve).

## 2026-11-19 — 1.2.3

### Added
- `NEW_UPDATE_PLAYBOOK.md`: the delta-first runbook for adding a playbook,
  a kit or a Beautiful repository, and for refreshing the series when
  Anthropic changes Claude Code, the model line, the API or the Agent Skills
  standard. Includes the impact matrix, the token-budget context pack and the
  change-record template.

## 2026-11-19 — 1.2.0

### Changed
- The set is MIT-licensed: `LICENSE` now grants the standard MIT permissions
  instead of the previous proprietary terms.
- `PLAYBOOK_MASTER.md` §12 defines the 1:n relationship with the twelve
  Beautiful-series implementations. The rule is bidirectional: the playbook
  governs the implementations, and implementation gaps are reported back into
  the playbook. The registry lists all twelve.

## 2026-11-17 — 1.1.0

### Changed
- Split the eleven oversized reference playbooks into `PLAYBOOK_<NAME>_PART<n>.md`
  companions. Each main entry opens with a Parts index, keeps the original
  section numbers, and the manifest has one entry per part. `playbook-lint`
  is now warning-free; `check-playbook-copies.sh` includes the parts.

## 2026-11-17 — 1.0.0

### Added
- `PLAYBOOK_MASTER.md` promoted from draft: catalog, precedence, invariants,
  Claude Code operating model, maintenance loop and maturity ladder.
- `manifest.json`: machine-readable catalog with routing paths and keywords.
- `verify-register.md`: dated claims with owner and re-check date.
- `scripts/playbook-lint.py`: deterministic front-matter, cross-reference,
  manifest and size checks.
- `scripts/claude-kit/check-playbook-copies.sh`: fails when a kit copy drifts
  from the root playbook.
- `scripts/claude-kit/generate-playbook-rules.py`: generates the path-scoped
  `.claude/rules/playbooks.md` in every kit.
- `docs/adr/0001-playbook-copies-are-mirrors.md`: the copy policy.

### Changed
- Every kit now ships byte-identical copies of the shared contracts plus its
  stack playbook; backend kit copies are no longer hand-specialized.
- The canonical error envelope is nested `{error:{code,message,
  requiredPermission?,correlationId?}}`; Go, Node.js, Python, Rust, Java and
  the frontend SDK agree.
- The root frontend playbook uses framework-free ViewModels; React bindings
  live in the view layer.
- The extension playbook describes the shipped message-protocol SDK and the
  worker-side HTTP adapter.
- Tenant isolation is scoped to the multi-tenant profile; the outbox section
  separates the at-least-once target from weaker shipped baselines.
- Deny lists include `Bash(rm -rf *)` and the user credential paths.

### Fixed
- `install-user-kit.sh` no longer crashes on a fresh install (`$FRAGMENTS`).
- `make evals` is a real target in Go, Node.js, Extension and Rust.
- `make gen-check` in Go and Node.js no longer expands `<app>` into a shell
  redirection.
- The Java kit no longer ships Go-specialized playbooks.
