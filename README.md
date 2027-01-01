# AI Coding Playbook — how we work

This repo is the operating contract: **which plugins to run, which playbook
governs each kind of implementation, and which repositories make up the
working set.** Product-facing conventions (identity, launches, copy) stay in
their own repos; this one is about how the work gets done.

The playbooks are language-agnostic — every project adopts them by adapting
the stack profiles, not the rules.

<p align="center">
  <a href="https://www.youtube.com/watch?v=PpSNjBaPWl0">
    <img src="docs/media/ai-coding-playbook-en-loop.webp"
         alt="AI Coding Playbook — 60-second demo (looping)" width="960">
  </a>
</p>

<p align="center">
  <a href="https://www.youtube.com/watch?v=PpSNjBaPWl0">View full version</a>
</p>

### Changelog

[Version 1.13.0](CHANGELOG.md) adds a Codex CLI installation alongside
Claude Code. It includes two provider commands, the shared workflows,
stack-specific skills and agents, index hooks, plugin checks and a
[Codex edition of every playbook](codex/README-codex.md).

---

## 0. Start here — the install decision tree

| CLI | Ollama | Hosted provider | Setup |
| --- | --- | --- | --- |
| Codex | `codex-ollama` | `codex-openai` | [INSTALL-codex.md](INSTALL-codex.md) |
| Claude Code | `claude-ollama` | `claude-anthropic` | [PLAYBOOK_INSTALL.md](PLAYBOOK_INSTALL.md) |

### Codex CLI

From this checkout, with Codex CLI, Git, Bash and Python 3.11+ on PATH,
install the user kit and start with the provider you want.

```bash
export PATH="$HOME/.local/bin:$PATH"
bash scripts/codex-kit/bootstrap-codex.sh --dry-run
bash scripts/codex-kit/bootstrap-codex.sh
bash scripts/codex-kit/bootstrap-codex.sh --check
codex-ollama -C /path/to/project
# Or open an OpenAI session
codex-openai -C /path/to/project
```

For the commands alone, use `--only launchers`. `codex-ollama` defaults to
`glm-5.3-flash:cloud`. Set `CODEX_OLLAMA_MODEL` for a local model.
`codex-openai` uses your OpenAI login and the configured model, with
`CODEX_OPENAI_MODEL` as an optional override. Neither command changes bare
`codex`. See [model selection and checks](CLAUDE_CODE_ROUTING_MODELS_OLLAMA-codex.md).

The default install works offline. It renders ten skills, seven TOML roles,
local templates, rules and hooks. Review new and changed commands in `/hooks`.
If you already converted Claude files manually, see the
[migration and backup procedure](INSTALL-codex.md#2-install-the-shared-user-kit).

#### Workflows and stack templates

Use `$blueprint` for design and `$recon` for a multi-file question. For
delivery, follow `$spec-new` → `$spec-clarify` → `$spec-plan` → `$spec-tasks` →
`$tdd-cycle` → `$spec-verify`. Use `$retro` and `$kit-audit` for maintenance.

Add the matching stack to an existing project. Replace `golang` with one of
the [sixteen stack names](#32-per-stack-kits). Use `--stack-only` with
the shared user kit. Omit that flag to include the shared workflows in a
standalone project installation. Existing `AGENTS.md` and Claude files stay
in place.

```bash
python3 scripts/codex-kit/install-codex.py /path/to/project --stack golang --stack-only
python3 scripts/codex-kit/install-codex.py /path/to/project --stack golang --stack-only --check
```

Open `/skills` to inspect the workflows. `$playbooks` routes the selected stack
to the [Codex catalog](codex/README-codex.md) and
[manifest](manifest-codex.json). See also the [Codex operating guide](codex/playbooks/PLAYBOOK_CLAUDE_CODE-codex.md).

#### Graphs, tools and plugins

```bash
bash scripts/codex-kit/bootstrap-codex.sh --full --dry-run
bash scripts/codex-kit/bootstrap-codex.sh --full
python3 scripts/codex-kit/install-ai-tools-codex.py --index /path/to/project
bash scripts/codex-kit/bootstrap-codex.sh --full --check
python3 scripts/codex-kit/verify-codex.py --hooks /path/to/project
```

The full setup registers missing MCP servers, installs dependencies and uses
Codex marketplaces for the plugin inventory. Use `--local --dir ../work` for
existing skill-pack clones. Check `/plugins` and `/mcp`, then invoke enabled
skills by their published name, for example `$beautiful-python:python-review`.

Use CodeGraph for callers and impact, and Graphify for relationships across
modules. After approval, edit and stop hooks refresh existing indexes. The
usage hook records provider-reported tokens by model in
`.codex/costs-codex.json`. A successful install checks registration. Review
hook trust and test the specific plugin capabilities you use.

```bash
codegraph explore plugin_index enabled_plugin_roots -p .
graphify query "plugin_index" --budget 300
```

See the [script reference](scripts/codex-kit/README-codex.md),
[Codex skills](https://learn.chatgpt.com/docs/build-skills),
[subagents](https://learn.chatgpt.com/docs/agent-configuration/subagents) and
[hook protocol](https://developers.openai.com/codex/hooks/).

### Claude Code CLI

One command reads the machine and walks the tree (shell only, zero model
tokens; `--dry-run` previews the plan without touching anything):

```bash
bash ~/ai-coding-playbook/scripts/claude-kit/bootstrap.sh --dry-run   # preview
bash ~/ai-coding-playbook/scripts/claude-kit/bootstrap.sh             # install
```

```text
              PRECONDITIONS: git · python3 ≥ 3.9 · claude ≥ 2.1.251
                       │
                  OS?
             ├─ Linux / macOS / WSL2 ──────► continue
             └─ native Windows ─► use WSL2 first, re-run inside it
                       │
              PROVIDER?   (explicit flag, never a probe)
             ├─ --provider=ollama ─────► OLLAMA path
             │    settings env = tier aliases (opus/sonnet/haiku → Ollama
             │    cloud models) + endpoint + literal token `ollama` + cheap
             │    subagent routing.  Verify: §9 probes of the routing runbook.
             ├─ --provider=anthropic ──► ANTHROPIC / BOTH path
             │    settings env = none (no endpoint pinning); `model: sonnet`
             │    still applies; native --advisor available (runbook §7)
             └─ --provider=both ───────► subscription + Ollama on one machine
                  same neutral settings env + both overlays and the
                  claude-anthropic / claude-ollama launchers (runbook §3.1)
                       │
              SCOPE — the same shell steps on both paths
             ├─ user kit      install-user-kit.sh [--provider=ollama|anthropic|both]
             ├─ kit check     kit_check.py            (0 errors required)
             ├─ working set   clone-repos.sh --group=selected --dir ~/work
             ├─ skill packs   install-skill-packs.sh --dir ~/work
             ├─ cost tracker  ~/work/claude-code-cli-cost-tracker/install.sh
             └─ each repo     configure-repo.sh <repo> --provider=<ollama|anthropic|both>

VERIFY: kit_check.py · deny probe (PLAYBOOK_INSTALL §5) · routing probes (§9)
        · /context · /doctor
```

[![Install decision tree: preflight → OS? → provider? → scope → verify](docs/architecture/install-decision-tree.workflow.svg)](docs/architecture/install-decision-tree.workflow.html)

The image above is the same tree rendered with [Archify](https://github.com/tt-a1i/archify); click it for the interactive version. Source: [`install-decision-tree.workflow.json`](docs/architecture/install-decision-tree.workflow.json).

The provider branch changes which settings env lands in
`~/.claude/settings.json` and therefore what a bare `claude` uses; every mode
installs both provider overlays (`~/.claude/providers/`) and the
`claude-anthropic` / `claude-ollama` launchers, so a machine with both a
subscription and an Ollama plan runs `--provider=both`. Everything downstream
is identical shell work.
[`bootstrap.sh`](scripts/claude-kit/bootstrap.sh) runs the four chain steps and prints the two judgment-call
steps it does not automate (per-repo wiring and the tracker's own installer).

Stack kits are **templates, not installs**: a new app is `cp -R <kit> <repo>`
followed by the template's `scripts/rename.sh <slug> <scope>`; an existing
repo gets the generic wiring plus its Beautiful skill pack, and
`configure-repo.sh --kit` is rejected.

Flags, groups, verification and rollback: [PLAYBOOK_INSTALL.md](PLAYBOOK_INSTALL.md).
[`install-skill-packs.sh`](scripts/claude-kit/install-skill-packs.sh) registers the marketplaces from GitHub by default
(`--local` resolves them from the clones instead).

## Architecture diagrams

The diagrams below describe the Claude Code installation. The
[Codex operating guide](codex/playbooks/PLAYBOOK_CLAUDE_CODE-codex.md)
maps each responsibility to the Codex commands, directories and hooks.

The repository ships its own diagram set under [`docs/architecture/`](docs/architecture/),
rendered with [Archify](https://github.com/tt-a1i/archify). Nine entries: each is a standalone
explorable HTML page, paired with its source JSON and an SVG export. Full source and
JSON links: [`docs/architecture/README.md`](docs/architecture/README.md).

| Diagram | Type | What it shows | SVG |
|---|---|---|---|
| [c4-containers](docs/architecture/c4-containers.html) | architecture | The operating contract as a system boundary: the playbook contracts, the `kit/` user-scope layer, the `scripts/claude-kit/` install layer and the sync hooks inside, with the Claude Code agent, the working-set repos and `~/.claude` as the actors they wire | [svg](docs/architecture/c4-containers.svg) |
| [services-slices](docs/architecture/services-slices.architecture.html) | architecture | Kit module topology: the `PLAYBOOK_*.md` contracts and their per-kit copies, the `kit/` user scope (agents, skills, rules, hooks, settings fragments), the `scripts/claude-kit/` install layer and `scripts/hooks/`, with `install/repos.txt` and the machine gates framing the edges | [svg](docs/architecture/services-slices.architecture.svg) |
| [install-decision-tree](docs/architecture/install-decision-tree.workflow.html) | workflow | The bootstrap path: preflight, the OS branch, the provider choice, the scope steps and the verify gates | [svg](docs/architecture/install-decision-tree.workflow.svg) |
| [install-workflow](docs/architecture/install-workflow.workflow.html) | workflow | The concrete install chain from `bootstrap.sh`, grouped into steps - prereqs, user kit + kit check, plugins · clones · packs, tracker · ai-tools, per-repo configure and verify - each step citing its `bootstrap.sh` lines | [svg](docs/architecture/install-workflow.workflow.svg) |
| [sync-workflow](docs/architecture/sync-workflow.workflow.html) | workflow | The async knowledge-sync path: a Write/Edit/MultiEdit triggers the PostToolUse hook, which debounces, takes a flock and runs `codegraph sync` + `graphify update`; the Stop hook reads the transcript and writes per-model token totals to `.claude/costs.json` | [svg](docs/architecture/sync-workflow.workflow.svg) |
| [install-sequence](docs/architecture/install-sequence.html) | sequence | Install in time order: the operator runs `bootstrap.sh`, the kit lands in `~/.claude` with the merged `settings.json`, `kit_check.py` validates it, then the working set is cloned and the repo configured | [svg](docs/architecture/install-sequence.svg) |
| [sync-sequence](docs/architecture/sync-sequence.html) | sequence | Sync in time order: the session finishes a tool call, `knowledge-sync.sh` debounces, checks git and syncs both indexes, and the Stop hook bills the session | [svg](docs/architecture/sync-sequence.svg) |
| [knowledge-dataflow](docs/architecture/knowledge-dataflow.html) | dataflow | Where the knowledge goes: edits in the working tree update the `.codegraph/` and `graphify-out/` indexes, the agent consults them memory-first instead of grep, and records land in `MEMORY.md`, the changelog and `.claude/costs.json` | [svg](docs/architecture/knowledge-dataflow.svg) |
| [runtime-lifecycle](docs/architecture/runtime-lifecycle.html) | lifecycle | The session runtime states: open, consult-first, write, the PostToolUse sync (fresh, or deferred on a busy flock) and the billed stop, with a graceful no-index fallback | [svg](docs/architecture/runtime-lifecycle.svg) |

[![AI Coding Playbook system boundary: the playbook contracts, the kit user-scope layer, the install layer and the sync hooks wiring the Claude Code agent, the working-set repositories and the user scope](docs/architecture/c4-containers.svg)](docs/architecture/c4-containers.html)

The image above is the same system boundary rendered with [Archify](https://github.com/tt-a1i/archify); click it for the interactive version. Source: [`c4-containers.json`](docs/architecture/c4-containers.json).

Every Beautiful repository carries the same kind of set for its own stack; see each
sibling's `docs/architecture/README.md`, for example
[beautiful-android](https://github.com/Facta-Dev/beautiful-android/blob/main/docs/architecture/README.md).

## 1. Working model

- **Spec-driven + test-driven.** Nothing ships without an approved spec; the
  gate is fail-closed. A system or feature with no repo yet is designed first,
  as a blueprint ([`PLAYBOOK_BLUEPRINT.md`](PLAYBOOK_BLUEPRINT.md)), before
  the spec flow starts ([`package_builder`](https://github.com/Facta-Dev/package_builder) at [`pb.facta.dev`](https://pb.facta.dev) instantiates the
  scaffold, the spec gate decides whether it may merge).
- **Architecture is a contract, not a preference.** Backend = hexagonal
  (ports & adapters) organized by vertical slices; frontend = MVVM with a
  shared SDK across web, mobile and extension; routes follow the URL contract
  where the *user-type segment never authorizes*.
- **Tests are audit evidence.** The suite is designed so the same artifacts
  serve SOC 2 / ISO 27001 control evidence — not a separate compliance
  exercise bolted on later.
- **Parallel sessions** use explicit ownership and shared evidence. See the
  [Codex workflow](codex/playbooks/PLAYBOOK_CLAUDE_CODE_PART2-codex.md)
  and [Claude Code workflow](PLAYBOOK_CLAUDE_CODE.md).
- **Conventional commits, English code and comments**, traceability over a
  clean tree: everything the work produced is committed (assets, prompts,
  logs, costs).
- **Cheap model writes, cheap model digs, strong model decides.** The tiering
  and the [`advisor`](kit/agents/advisor.md) agent are specified in
  [`CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md`](CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md); every active repo carries the
  matching `model-routing:ollama` block in its [`CLAUDE.md`](CLAUDE.md).

## 2. Plugins

Codex uses [its marketplace installer](scripts/codex-kit/install-plugins-codex.py).
The inventory covers the four public baseline entries, Understand Anything,
the 21 Beautiful packs and twelve additional plugins. The private
`nanobanana@creding-plugins` entry requires a separately supplied marketplace.
Use `--only base`, `--only beautiful`, `--only packs` or a list of marketplace
names. The Codex launchers own provider selection regardless of Claude router
plugin availability.

The following table describes the Claude Code baseline in `~/.claude/settings.json`.

| Plugin | Marketplace | What it gives us |
| --- | --- | --- |
| [`ecc@ecc`](https://github.com/affaan-m/ECC) | [`affaan-m/ECC`](https://github.com/affaan-m/ECC) | Agent/skill/workflow pack: review, planning, build and audit workflows |
| [`ponytail@ponytail`](https://github.com/DietrichGebert/ponytail) | [`DietrichGebert/ponytail`](https://github.com/DietrichGebert/ponytail) | Lazy-senior-dev discipline: smallest diff, stdlib first, no speculative abstraction |
| [`rust-analyzer-lsp@claude-plugins-official`](https://github.com/anthropics/claude-plugins-official) | [official](https://github.com/anthropics/claude-plugins-official) | Rust language server (`v0ss`, `ReachPilotPro`) |
| [`claude-model-router-hook@claude-model-router-hook`](https://github.com/tzachbon/claude-model-router-hook) | — | Routes each request to the tier it deserves |
| `nanobanana@creding-plugins` | — | Image generation (`nanobanana:generate-image`) |

Plugin components are namespaced (`/ecc:*` commands, `ecc:*` agents). Never copy
a plugin component into `~/.claude`: it shadows the plugin agent by name and
bills its description every turn.

Stack and craft skill packs install on top of the baseline through
[`scripts/claude-kit/install-skill-packs.sh`](scripts/claude-kit/install-skill-packs.sh): the twenty-one
[Beautiful-series packs](#34-the-beautiful-series),
[`mattpocock-skills`](https://github.com/mattpocock/skills),
`motionsites-web-builder`, the six
[`garden-skills`](https://github.com/Facta-Dev/garden-skills) plugins,
[`ui-ux-pro-max`](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) and
[`superpowers`](https://github.com/Facta-Dev/superpowers). `ponytail` stays on the baseline upstream marketplace.

Project-level extras live in the project's `.claude/settings.json` — the
frontend/site repo ([`facta_frontend`](https://github.com/Facta-Dev/facta_frontend)) is the current example:
[`ei2`](https://github.com/Facta-Dev/ei2), [`pb`](https://github.com/Facta-Dev/package_builder),
the ten [`voltagent-*`](https://github.com/VoltAgent/voltagent) agent packs,
[`claude-seo@agricidaniel-claude-seo`](https://github.com/AgriciDaniel/claude-seo) and
[`github@claude-plugins-official`](https://github.com/anthropics/claude-plugins-official).

Rule: install at project level only what the baseline does not cover, and
never duplicate a baseline plugin in a project file.

## 3. Standard playbooks

For Codex, open the [complete catalog](codex/README-codex.md) or
[master playbook](codex/playbooks/PLAYBOOK_MASTER-codex.md). Each shared
file below has a matching `{file}-codex.md` edition. Follow the
[Codex maintenance guide](NEW_UPDATE_PLAYBOOK-codex.md) to update both sets.

| File | Governs | Use when |
| --- | --- | --- |
| [`PLAYBOOK_MASTER.md`](PLAYBOOK_MASTER.md) | Master index: catalog, precedence, cross-playbook invariants, Claude Code operating model, graphs, maintenance | First read of a session; resolving a conflict between playbooks |
| [`PLAYBOOK_INSTALL.md`](PLAYBOOK_INSTALL.md) | Installation and bootstrap: clone order, idempotent kit configuration, user-scope validation, minimal-token install path | Preparing a new machine or re-provisioning one |
| [`PLAYBOOK_CLAUDE_CODE.md`](PLAYBOOK_CLAUDE_CODE.md) | The Claude Code implementation kit: files, agents, skills, rules, hooks, permissions, memory, collaboration protocol, parallel sessions, SDD + TDD loop | Starting a repo, or auditing whether a repo is agent-ready |
| [`PLAYBOOK_BLUEPRINT.md`](PLAYBOOK_BLUEPRINT.md) | Pre-repo design: blueprint skill (full, quick, brownfield, audit, refresh, next), validator + stack-researcher agents, blueprint/tasks templates, structural lint | Designing an app, feature, or migration before code |
| [`PLAYBOOK_BACKEND.md`](PLAYBOOK_BACKEND.md) | Backend architecture: hexagonal + vertical slices, language-agnostic folder and dependency rules | Any backend service, any language |
| [`PLAYBOOK_GOLANG.md`](PLAYBOOK_GOLANG.md) | Go backend architecture: hexagonal ports and vertical slices, cmd/internal layout, chi, pgx/sqlc, River, go-redis, depguard gates. | Any Go backend |
| [`PLAYBOOK_NODEJS.md`](PLAYBOOK_NODEJS.md) | Node.js backend architecture: Fastify 5, pg + Kysely, migrations, email outbox, realtime hub, ESLint layer walls. | Any Node.js/TypeScript backend |
| [`PLAYBOOK_PYTHON.md`](PLAYBOOK_PYTHON.md) | Python backend architecture: FastAPI + pydantic v2, SQLAlchemy 2 async, Alembic, outbox, import-linter boundaries. | Any Python backend |
| [`PLAYBOOK_RUST.md`](PLAYBOOK_RUST.md) | Rust backend architecture: crate-per-capability, dependencies point inward, axum + sqlx, outbox worker, clippy pedantic. | Any Rust backend |
| [`PLAYBOOK_MCP_CODE_MODE_RUST.md`](PLAYBOOK_MCP_CODE_MODE_RUST.md) | MCP servers and Code Mode tool surfaces in Rust: tools as inbound adapters, meta-tools, sandboxed scripts, plan-bound approvals, journaled calls | Agent-facing tool surfaces, MCP servers |
| [`PLAYBOOK_DEVOPS_INFRA.md`](PLAYBOOK_DEVOPS_INFRA.md) | Platform and infrastructure: landing zone, IaC, Kubernetes baseline, data services, observability, DR, isolated pools — §2.1/D16 names the standard deploy shape: Cloudflare Tunnel → docker-compose (Nginx edge) | Any deployed service; infra/CI/CD changes |
| [`PLAYBOOK_DEVOPS_FRONTEND.md`](PLAYBOOK_DEVOPS_FRONTEND.md) | Deploying web frontends (static first): artifact layout and build rules, cache/version skew, security headers, Cloudflare/AWS/GCP/Azure/DigitalOcean/self-hosted recipes, rollout and rollback | Any web frontend deployment |
| [`PLAYBOOK_DEVOPS_CLI.md`](PLAYBOOK_DEVOPS_CLI.md) | Shipping the CLI: npm, GitHub Releases, Homebrew, WinGet, Scoop, apt/rpm, Docker and update channels | Any CLI delivery |
| [`PLAYBOOK_DEVOPS_MOBILE.md`](PLAYBOOK_DEVOPS_MOBILE.md) | Mobile delivery: signing, store releases, staged rollout, OTA (React Native · Android · iOS) | Mobile app delivery |
| [`PLAYBOOK_DEVOPS_CHROME_EXTENSION.md`](PLAYBOOK_DEVOPS_CHROME_EXTENSION.md) | Shipping the browser extension: Chrome Web Store, Edge, Firefox and enterprise channels | Extension delivery |
| [`PLAYBOOK_JAVA_J2EE.md`](PLAYBOOK_JAVA_J2EE.md) | Java enterprise (J2EE / Jakarta EE 11): Maven modules, CDI, JPA/JTA, JMS/outbox, JAX-RS, app-server deployment | Any Java enterprise backend |
| [`PLAYBOOK_FRONTEND.md`](PLAYBOOK_FRONTEND.md) | Frontend on React: SPA, MVVM + shared SDK (the client playbooks specialize it) | Any web client |
| [`PLAYBOOK_CHROME_EXTENSION.md`](PLAYBOOK_CHROME_EXTENSION.md) | Chrome MV3 extension: service worker, messaging, permissions, store review | Any extension |
| [`PLAYBOOK_DESKTOP_QT.md`](PLAYBOOK_DESKTOP_QT.md) | Desktop client on Qt/QML: layering, threading, packaging and updates | Desktop clients |
| [`PLAYBOOK_DESKTOP_ELECTRON.md`](PLAYBOOK_DESKTOP_ELECTRON.md) | Desktop client on Electron: process model, sandboxed renderers, typed IPC, packaging and updates (split into `_PART<n>` companions) | Electron desktop clients |
| [`PLAYBOOK_DESKTOP_GPUI.md`](PLAYBOOK_DESKTOP_GPUI.md) | GPU-accelerated Rust desktop on GPUI: entities/views/elements, foreground threading, platform adapters, packaging/signing/updates | Rust desktop apps (Windows · Linux · macOS) |
| [`PLAYBOOK_CLI.md`](PLAYBOOK_CLI.md) | Cross-platform terminal CLI/TUI: headless core + many frontends, stdout/stderr and exit-code contracts, PTY tests, signing and updates | Any CLI/TUI product |
| [`PLAYBOOK_CLI_RUST.md`](PLAYBOOK_CLI_RUST.md) | Rust enterprise CLI/TUI: ratatui/crossterm TUI, deterministic print/json/stream-json modes, exit-code contract, Linux/macOS/Windows adapters, signed updates | Any Rust terminal product |
| [`PLAYBOOK_UI_UX.md`](PLAYBOOK_UI_UX.md) | Shared UI, interaction and accessibility contracts (split into `_PART<n>` companions) | Reviewing any screen or design system |
| [`PLAYBOOK_AUTH_UI_UX.md`](PLAYBOOK_AUTH_UI_UX.md) | Authentication screens and flows (draft; split into `_PART<n>` companions) | Designing sign-in, recovery or onboarding |
| [`PLAYBOOK_USER_AUTH_UI_UX.md`](PLAYBOOK_USER_AUTH_UI_UX.md) | Authenticated user experience (draft; split into `_PART<n>` companions) | Building a signed-in user workspace |
| [`PLAYBOOK_ADMIN_UI_UX.md`](PLAYBOOK_ADMIN_UI_UX.md) | Administrator console (draft; split into `_PART<n>` companions) | Designing administrative dashboards and actions |
| [`PLAYBOOK_LANDINGS_UI_UX.md`](PLAYBOOK_LANDINGS_UI_UX.md) | Landing pages and conversion (draft) | Building a public landing page |
| [`PLAYBOOK_FRONTEND_MOBILE.md`](PLAYBOOK_FRONTEND_MOBILE.md) | Mobile frontend on React Native + Expo: variants, device classes, quality governor, scene engines, push | Any RN/Expo app |
| [`PLAYBOOK_MOBILE_ANDROID_KOTLIN.md`](PLAYBOOK_MOBILE_ANDROID_KOTLIN.md) | Native Android on Kotlin + Compose: Gradle module graph, UDF, Navigation 3, FCM, ARCore | Any native Android app |
| [`PLAYBOOK_MOBILE_IOS_SWIFT.md`](PLAYBOOK_MOBILE_IOS_SWIFT.md) | Native iOS on Swift 6 + SwiftUI written as code: Swift packages, Observation/MVVM, APNs, StoreKit, scene engines, App Store | Any native iOS app |
| [`PLAYBOOK_URLS.md`](PLAYBOOK_URLS.md) | Route/URL contract for API and SPA routes; the user-type segment never authorizes | Designing endpoints or permissions |
| [`PLAYBOOK_TESTS.md`](PLAYBOOK_TESTS.md) | Testing contract, slice-aligned, doubling as audit evidence | Every implementation |
| [`PLAYBOOK_SECURITY.md`](PLAYBOOK_SECURITY.md) | Security contract with per-language profiles (Node, Python, Go, Rust) | Every backend, before release |
| [`PLAYBOOK_AUDIT.md`](PLAYBOOK_AUDIT.md) | SOC 2 / ISO 27001 / ISO 9001 preparation, consuming the other playbooks as controls | Certification, enterprise or regulated deals |
| [`PLAYBOOK_REA.md`](PLAYBOOK_REA.md) | REA setup: register the reverse-engineering MCP + skill with every agent on the machine | Analyzing binaries, bundles or captured traffic |
| [`CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md`](CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md) | Model tiers (`opus`/`sonnet`/`haiku`), `advisor` agent, settings, verification, gotchas, rollback | Setting up a new machine or a new repo |

A large playbook continues in `PLAYBOOK_<NAME>_PART<n>.md`; the table indexes
the main entry, which opens with a Parts index and keeps the original section
numbers.

### Playbook copies per kit

Every kit ships **byte-identical** copies of the root playbooks it includes:
the five shared contracts (`SECURITY`, `TESTS`, `URLS`, `AUDIT`,
`CLAUDE_CODE`), the language-agnostic `BACKEND` or `FRONTEND`, and the kit's
stack playbook. Stack-specific rules belong in the stack playbook, never in a
hand-edited copy. `scripts/claude-kit/check-playbook-copies.sh` fails on any
drift. A playbook split into parts ships its `PLAYBOOK_<NAME>_PART<n>.md`
companions with it; the gate compares them too.

Large playbooks are split into numbered parts so each file stays navigable;
each main entry opens with a **Parts** index and keeps the original section
numbers.

| Kit | Playbook copies |
| --- | --- |
| [`golang/`](golang/) | [`PLAYBOOK_BACKEND.md`](golang/PLAYBOOK_BACKEND.md), [`PLAYBOOK_GOLANG.md`](golang/PLAYBOOK_GOLANG.md), [`PLAYBOOK_TESTS.md`](golang/PLAYBOOK_TESTS.md), [`PLAYBOOK_SECURITY.md`](golang/PLAYBOOK_SECURITY.md), [`PLAYBOOK_URLS.md`](golang/PLAYBOOK_URLS.md), [`PLAYBOOK_AUDIT.md`](golang/PLAYBOOK_AUDIT.md), [`PLAYBOOK_CLAUDE_CODE.md`](golang/PLAYBOOK_CLAUDE_CODE.md) |
| [`rust/`](rust/) | [`PLAYBOOK_BACKEND.md`](rust/PLAYBOOK_BACKEND.md), [`PLAYBOOK_RUST.md`](rust/PLAYBOOK_RUST.md), [`PLAYBOOK_TESTS.md`](rust/PLAYBOOK_TESTS.md), [`PLAYBOOK_SECURITY.md`](rust/PLAYBOOK_SECURITY.md), [`PLAYBOOK_URLS.md`](rust/PLAYBOOK_URLS.md), [`PLAYBOOK_AUDIT.md`](rust/PLAYBOOK_AUDIT.md), [`PLAYBOOK_CLAUDE_CODE.md`](rust/PLAYBOOK_CLAUDE_CODE.md) |
| [`nodejs/`](nodejs/) | [`PLAYBOOK_BACKEND.md`](nodejs/PLAYBOOK_BACKEND.md), [`PLAYBOOK_NODEJS.md`](nodejs/PLAYBOOK_NODEJS.md), [`PLAYBOOK_TESTS.md`](nodejs/PLAYBOOK_TESTS.md), [`PLAYBOOK_SECURITY.md`](nodejs/PLAYBOOK_SECURITY.md), [`PLAYBOOK_URLS.md`](nodejs/PLAYBOOK_URLS.md), [`PLAYBOOK_AUDIT.md`](nodejs/PLAYBOOK_AUDIT.md), [`PLAYBOOK_CLAUDE_CODE.md`](nodejs/PLAYBOOK_CLAUDE_CODE.md) |
| [`python/`](python/) | [`PLAYBOOK_BACKEND.md`](python/PLAYBOOK_BACKEND.md), [`PLAYBOOK_PYTHON.md`](python/PLAYBOOK_PYTHON.md), [`PLAYBOOK_TESTS.md`](python/PLAYBOOK_TESTS.md), [`PLAYBOOK_SECURITY.md`](python/PLAYBOOK_SECURITY.md), [`PLAYBOOK_URLS.md`](python/PLAYBOOK_URLS.md), [`PLAYBOOK_AUDIT.md`](python/PLAYBOOK_AUDIT.md), [`PLAYBOOK_CLAUDE_CODE.md`](python/PLAYBOOK_CLAUDE_CODE.md) |
| [`java/`](java/) | [`PLAYBOOK_BACKEND.md`](java/PLAYBOOK_BACKEND.md), [`PLAYBOOK_JAVA_J2EE.md`](java/PLAYBOOK_JAVA_J2EE.md), [`PLAYBOOK_TESTS.md`](java/PLAYBOOK_TESTS.md), [`PLAYBOOK_SECURITY.md`](java/PLAYBOOK_SECURITY.md), [`PLAYBOOK_URLS.md`](java/PLAYBOOK_URLS.md), [`PLAYBOOK_AUDIT.md`](java/PLAYBOOK_AUDIT.md), [`PLAYBOOK_CLAUDE_CODE.md`](java/PLAYBOOK_CLAUDE_CODE.md) |
| [`extension/`](extension/) | [`PLAYBOOK_CHROME_EXTENSION.md`](extension/PLAYBOOK_CHROME_EXTENSION.md), [`PLAYBOOK_FRONTEND.md`](extension/PLAYBOOK_FRONTEND.md), [`PLAYBOOK_TESTS.md`](extension/PLAYBOOK_TESTS.md), [`PLAYBOOK_SECURITY.md`](extension/PLAYBOOK_SECURITY.md), [`PLAYBOOK_URLS.md`](extension/PLAYBOOK_URLS.md), [`PLAYBOOK_AUDIT.md`](extension/PLAYBOOK_AUDIT.md), [`PLAYBOOK_CLAUDE_CODE.md`](extension/PLAYBOOK_CLAUDE_CODE.md) |
| [`desktop/`](desktop/) | [`PLAYBOOK_DESKTOP_QT.md`](desktop/PLAYBOOK_DESKTOP_QT.md), [`PLAYBOOK_FRONTEND.md`](desktop/PLAYBOOK_FRONTEND.md), [`PLAYBOOK_TESTS.md`](desktop/PLAYBOOK_TESTS.md), [`PLAYBOOK_SECURITY.md`](desktop/PLAYBOOK_SECURITY.md), [`PLAYBOOK_URLS.md`](desktop/PLAYBOOK_URLS.md), [`PLAYBOOK_AUDIT.md`](desktop/PLAYBOOK_AUDIT.md), [`PLAYBOOK_CLAUDE_CODE.md`](desktop/PLAYBOOK_CLAUDE_CODE.md) |
| [`desktop-electron/`](desktop-electron/) | [`PLAYBOOK_DESKTOP_ELECTRON.md`](desktop-electron/PLAYBOOK_DESKTOP_ELECTRON.md), [`PLAYBOOK_FRONTEND.md`](desktop-electron/PLAYBOOK_FRONTEND.md), [`PLAYBOOK_TESTS.md`](desktop-electron/PLAYBOOK_TESTS.md), [`PLAYBOOK_SECURITY.md`](desktop-electron/PLAYBOOK_SECURITY.md), [`PLAYBOOK_URLS.md`](desktop-electron/PLAYBOOK_URLS.md), [`PLAYBOOK_AUDIT.md`](desktop-electron/PLAYBOOK_AUDIT.md), [`PLAYBOOK_CLAUDE_CODE.md`](desktop-electron/PLAYBOOK_CLAUDE_CODE.md) |
| [`frontend-mobile/`](frontend-mobile/) | [`PLAYBOOK_FRONTEND_MOBILE.md`](frontend-mobile/PLAYBOOK_FRONTEND_MOBILE.md), [`PLAYBOOK_FRONTEND.md`](frontend-mobile/PLAYBOOK_FRONTEND.md), [`PLAYBOOK_TESTS.md`](frontend-mobile/PLAYBOOK_TESTS.md), [`PLAYBOOK_SECURITY.md`](frontend-mobile/PLAYBOOK_SECURITY.md), [`PLAYBOOK_URLS.md`](frontend-mobile/PLAYBOOK_URLS.md), [`PLAYBOOK_AUDIT.md`](frontend-mobile/PLAYBOOK_AUDIT.md), [`PLAYBOOK_CLAUDE_CODE.md`](frontend-mobile/PLAYBOOK_CLAUDE_CODE.md) |
| [`mobile-android/`](mobile-android/) | [`PLAYBOOK_MOBILE_ANDROID_KOTLIN.md`](mobile-android/PLAYBOOK_MOBILE_ANDROID_KOTLIN.md), [`PLAYBOOK_FRONTEND.md`](mobile-android/PLAYBOOK_FRONTEND.md), [`PLAYBOOK_TESTS.md`](mobile-android/PLAYBOOK_TESTS.md), [`PLAYBOOK_SECURITY.md`](mobile-android/PLAYBOOK_SECURITY.md), [`PLAYBOOK_URLS.md`](mobile-android/PLAYBOOK_URLS.md), [`PLAYBOOK_AUDIT.md`](mobile-android/PLAYBOOK_AUDIT.md), [`PLAYBOOK_CLAUDE_CODE.md`](mobile-android/PLAYBOOK_CLAUDE_CODE.md) |
| [`mobile-ios/`](mobile-ios/) | [`PLAYBOOK_MOBILE_IOS_SWIFT.md`](mobile-ios/PLAYBOOK_MOBILE_IOS_SWIFT.md), [`PLAYBOOK_FRONTEND.md`](mobile-ios/PLAYBOOK_FRONTEND.md), [`PLAYBOOK_TESTS.md`](mobile-ios/PLAYBOOK_TESTS.md), [`PLAYBOOK_SECURITY.md`](mobile-ios/PLAYBOOK_SECURITY.md), [`PLAYBOOK_URLS.md`](mobile-ios/PLAYBOOK_URLS.md), [`PLAYBOOK_AUDIT.md`](mobile-ios/PLAYBOOK_AUDIT.md), [`PLAYBOOK_CLAUDE_CODE.md`](mobile-ios/PLAYBOOK_CLAUDE_CODE.md) |
| [`frontend/`](frontend/) | [`PLAYBOOK_FRONTEND.md`](frontend/PLAYBOOK_FRONTEND.md), [`PLAYBOOK_TESTS.md`](frontend/PLAYBOOK_TESTS.md), [`PLAYBOOK_SECURITY.md`](frontend/PLAYBOOK_SECURITY.md), [`PLAYBOOK_URLS.md`](frontend/PLAYBOOK_URLS.md), [`PLAYBOOK_AUDIT.md`](frontend/PLAYBOOK_AUDIT.md), [`PLAYBOOK_CLAUDE_CODE.md`](frontend/PLAYBOOK_CLAUDE_CODE.md) |
| [`cli/`](cli/) | [`PLAYBOOK_CLI.md`](cli/PLAYBOOK_CLI.md), [`PLAYBOOK_TESTS.md`](cli/PLAYBOOK_TESTS.md), [`PLAYBOOK_SECURITY.md`](cli/PLAYBOOK_SECURITY.md), [`PLAYBOOK_URLS.md`](cli/PLAYBOOK_URLS.md), [`PLAYBOOK_AUDIT.md`](cli/PLAYBOOK_AUDIT.md), [`PLAYBOOK_CLAUDE_CODE.md`](cli/PLAYBOOK_CLAUDE_CODE.md) |
| [`cli-rust/`](cli-rust/) | [`PLAYBOOK_CLI_RUST.md`](cli-rust/PLAYBOOK_CLI_RUST.md) (plus `_PART2`/`_PART3`), [`PLAYBOOK_BACKEND.md`](cli-rust/PLAYBOOK_BACKEND.md), [`PLAYBOOK_TESTS.md`](cli-rust/PLAYBOOK_TESTS.md), [`PLAYBOOK_SECURITY.md`](cli-rust/PLAYBOOK_SECURITY.md), [`PLAYBOOK_URLS.md`](cli-rust/PLAYBOOK_URLS.md), [`PLAYBOOK_AUDIT.md`](cli-rust/PLAYBOOK_AUDIT.md), [`PLAYBOOK_CLAUDE_CODE.md`](cli-rust/PLAYBOOK_CLAUDE_CODE.md) |
| [`devops-frontend/`](devops-frontend/) | [`PLAYBOOK_DEVOPS_FRONTEND.md`](devops-frontend/PLAYBOOK_DEVOPS_FRONTEND.md), [`PLAYBOOK_FRONTEND.md`](devops-frontend/PLAYBOOK_FRONTEND.md), [`PLAYBOOK_TESTS.md`](devops-frontend/PLAYBOOK_TESTS.md), [`PLAYBOOK_SECURITY.md`](devops-frontend/PLAYBOOK_SECURITY.md), [`PLAYBOOK_URLS.md`](devops-frontend/PLAYBOOK_URLS.md), [`PLAYBOOK_AUDIT.md`](devops-frontend/PLAYBOOK_AUDIT.md), [`PLAYBOOK_CLAUDE_CODE.md`](devops-frontend/PLAYBOOK_CLAUDE_CODE.md) |
| [`desktop-gpui/`](desktop-gpui/) | [`PLAYBOOK_DESKTOP_GPUI.md`](desktop-gpui/PLAYBOOK_DESKTOP_GPUI.md) (plus `_PART2`–`_PART4`), [`PLAYBOOK_FRONTEND.md`](desktop-gpui/PLAYBOOK_FRONTEND.md), [`PLAYBOOK_TESTS.md`](desktop-gpui/PLAYBOOK_TESTS.md), [`PLAYBOOK_SECURITY.md`](desktop-gpui/PLAYBOOK_SECURITY.md), [`PLAYBOOK_URLS.md`](desktop-gpui/PLAYBOOK_URLS.md), [`PLAYBOOK_AUDIT.md`](desktop-gpui/PLAYBOOK_AUDIT.md), [`PLAYBOOK_CLAUDE_CODE.md`](desktop-gpui/PLAYBOOK_CLAUDE_CODE.md) |

The table lists the main entry for each contract; the `_PART<n>` companions
are listed by that entry and ship with it.

### 3.1 User-scope kit and install path

[`kit/`](kit/) holds shared templates, workflows and the Claude Code user kit.
[`kit/codex/`](kit/codex/) supplies Codex-specific sources.
[`scripts/codex-kit/`](scripts/codex-kit/README-codex.md) and
[`scripts/claude-kit/`](scripts/claude-kit/) install the corresponding edition.

| Path | What it is |
| --- | --- |
| [`kit/CLAUDE.md`](kit/CLAUDE.md) | User-scope instructions (English artifacts, model tiers, kit governance) |
| [`kit/agents/`](kit/agents/) | [`advisor`](kit/agents/advisor.md) (read-only decision advisor), [`kit-curator`](kit/agents/kit-curator.md) (kit maintenance), [`playbook-reviewer`](kit/agents/playbook-reviewer.md) (diff vs playbooks), [`playbook-curator`](kit/agents/playbook-curator.md) (playbook set maintenance), [`blueprint-validator`](kit/agents/blueprint-validator.md) (blueprint audit) and [`stack-researcher`](kit/agents/stack-researcher.md) (live pin resolution) |
| [`kit/skills/`](kit/skills/) | The 8 SDD + audit skills: [`spec-new`](kit/skills/spec-new/), [`spec-clarify`](kit/skills/spec-clarify/), [`spec-plan`](kit/skills/spec-plan/), [`spec-tasks`](kit/skills/spec-tasks/), [`tdd-cycle`](kit/skills/tdd-cycle/), [`spec-verify`](kit/skills/spec-verify/), [`retro`](kit/skills/retro/), [`kit-audit`](kit/skills/kit-audit/), plus [`blueprint`](kit/skills/blueprint/) (pre-repo design, six modes) |
| [`kit/templates/sdd/`](kit/templates/sdd/) | Spec, plan, tasks and lessons templates; [`kit/templates/blueprint/`](kit/templates/blueprint/) carries the blueprint and task-manifest skeletons |
| [`kit/settings.fragment.json`](kit/settings.fragment.json) | Base settings fragment merged into `~/.claude/settings.json` on every machine: default model (`sonnet` — the cost lever) and the deny list. Provider-agnostic |
| [`kit/providers/ollama.json`](kit/providers/ollama.json) | Ollama overlay, used by `claude-ollama` and merged into `settings.json` only when Ollama is the default: tier aliases (`opus`/`sonnet`/`haiku` → Ollama cloud models), local endpoint and the fixed literal token `ollama`, cheap subagent routing |
| [`kit/providers/anthropic.json`](kit/providers/anthropic.json) | Anthropic overlay, used by `claude-anthropic`: neutralizes the Ollama model pins per session and leaves endpoint/token to the user settings (gateway-friendly) |
| [`kit/bin/`](kit/bin/) | `claude-ollama` and `claude-anthropic` launchers: `claude --settings <provider overlay>`, installed into `~/.claude/bin/` and symlinked into `~/.local/bin` |
| [`kit/codex/`](kit/codex/) | Codex-native sources: [`bin/ollama-codex.sh`](kit/codex/bin/ollama-codex.sh) and [`bin/openai-codex.sh`](kit/codex/bin/openai-codex.sh) provider launchers (installed as `codex-ollama` / `codex-openai`) plus [`agents/`](kit/codex/agents/), [`skills/`](kit/codex/skills/), [`templates/`](kit/codex/templates/) and [`AGENTS-codex.md`](kit/codex/AGENTS-codex.md) |
| [`scripts/claude-kit/`](scripts/claude-kit/) | [`bootstrap.sh`](scripts/claude-kit/bootstrap.sh) (decision tree: OS + provider, chains the installers), [`install-user-kit.sh`](scripts/claude-kit/install-user-kit.sh) (kit into `~/.claude`, `--provider` picks the default settings env, both launchers always installed), [`clone-repos.sh`](scripts/claude-kit/clone-repos.sh) (working set by group), [`install-skill-packs.sh`](scripts/claude-kit/install-skill-packs.sh) (register + install the skill-pack plugins), [`configure-repo.sh`](scripts/claude-kit/configure-repo.sh) (wire one repo, `--check` to verify), [`kit_check.py`](scripts/claude-kit/kit_check.py) (read-only validator), [`blueprint-lint.py`](scripts/claude-kit/blueprint-lint.py) (structural checks for an emitted blueprint, M1–M10), [`check-playbook-copies.sh`](scripts/claude-kit/check-playbook-copies.sh) (copy-drift gate), [`split-playbook.py`](scripts/split-playbook.py) (split an oversized playbook into parts), [`playbook-lint.py`](scripts/playbook-lint.py) (set lint: front matter, manifest, links, size), [`generate-playbook-rules.py`](scripts/claude-kit/generate-playbook-rules.py) (path-scoped rules), [`pin-actions.py`](scripts/claude-kit/pin-actions.py) (Action SHA pinning), [`dedupe_plugins.py`](scripts/claude-kit/dedupe_plugins.py) (move user copies of plugin components aside) — flags and the no-delete contract: [scripts/claude-kit/README.md](scripts/claude-kit/README.md) |
| [`scripts/codex-kit/`](scripts/codex-kit/) | [`bootstrap-codex.sh`](scripts/codex-kit/bootstrap-codex.sh) (user kit + both commands; `--full \| --prereqs \| --tools \| --plugins`, read-only `--dry-run`/`--check`), [`install-codex.py`](scripts/codex-kit/install-codex.py) (user files with `--user` or a project path, `--stack` + `--stack-only`), [`install-ai-tools-codex.py`](scripts/codex-kit/install-ai-tools-codex.py) (CLI binaries + MCP registrations, `--index PATH`), [`configure-repo-codex.sh`](scripts/codex-kit/configure-repo-codex.sh) (`PROJECT [--index] [project installer options]`) — flags and boundaries: [scripts/codex-kit/README-codex.md](scripts/codex-kit/README-codex.md) |
| [`install/repos.txt`](install/repos.txt) | The working-set inventory — one `group\|org/repo\|why` per line, mirrored from §4. Single source of truth for [`clone-repos.sh`](scripts/claude-kit/clone-repos.sh) |

For Claude Code overwrite and backup behavior, see
[`PLAYBOOK_INSTALL.md`](PLAYBOOK_INSTALL.md) for the full bootstrap (clone, install, configure,
verify) and [`kit/README.md`](kit/README.md) for the ownership rules.

### 3.2 Per-stack kits

Each kit ships a runnable template, its technical playbooks, `AGENTS.md`
and the source workflows under `.claude/`. The Codex installer renders the
same stack skills under `.agents/skills/`, maps each matching command to a
`$skill` invocation and creates native TOML agents and routing references.

Every kit also carries the adapted MIT skills, each with a 1:1 command and a
`CREDITS.md`: five from `mattpocock/skills` (`diagnosing-bugs`, `domain-modeling`,
`grilling`, `research`, `tdd`) and four doctrine skills (`claim-check`,
`clean-room-rebuild`, `verified-status`, `corpus-retrieval`); the visual kits add
`visual-review`. Kit templates deliberately freeze the core stack reviewers
(architect, code-explorer, code-reviewer, build-resolver, test-author and the
per-stack specialists); the series' methodology agents — the ei2
customizations and the platform reviewers — ship with each companion
**Beautiful pack's plugin**: a repo minted from a kit installs its matching
pack to pick them up, so one wave of agents never forks into every template.

| Directory | Content | Status |
| --- | --- | --- |
| [`golang/`](golang/) | Runnable Go template (slices, auth core, worker, realtime) + [`AGENTS.md`](golang/AGENTS.md), [`MEMORY.md`](golang/MEMORY.md), 7 backend contracts (plus parts), 11 agents, 18 skills/commands, kit linters | Ready |
| [`rust/`](rust/) | Runnable Rust workspace (11 crates, axum 0.8, sqlx 0.8, sessions, outbox, realtime) + [`AGENTS.md`](rust/AGENTS.md), [`MEMORY.md`](rust/MEMORY.md), 7 backend contracts (plus parts), 11 agents (incl. `unsafe-reviewer`), 18 skills/commands, contract evals | Ready |
| [`nodejs/`](nodejs/) | Runnable Node 24 + TypeScript template (Fastify 5, Kysely, full auth core, outbox worker, WebSocket + SSE) + [`docs/`](nodejs/docs/) 00–14, [`AGENTS.md`](nodejs/AGENTS.md), [`MEMORY.md`](nodejs/MEMORY.md), 7 backend contracts (plus parts), 11 agents, 18 skills/commands, 14 kit contract evals | Ready |
| [`python/`](python/) | Runnable Python 3.12 + uv template (FastAPI, pydantic v2, SQLAlchemy 2 async, Alembic, full auth core, outbox worker, WebSocket + SSE) + [`docs/`](python/docs/) 00–14, [`AGENTS.md`](python/AGENTS.md), [`MEMORY.md`](python/MEMORY.md), 7 backend contracts (plus parts), 11 agents, 18 skills/commands, 14 kit contract evals | Ready |
| [`java/`](java/) | Runnable Jakarta EE 11 template (Java 21, Maven, CDI, JPA/Hibernate, Flyway, JAX-RS, widgets slice, JUnit/ArchUnit tests) + [`docs/`](java/docs/) 00–14 + ADRs, [`AGENTS.md`](java/AGENTS.md), [`MEMORY.md`](java/MEMORY.md), 7 backend contracts (plus parts), 10 agents, 15 skills/commands, contract evals | Ready (Maven gates in CI) |
| [`extension/`](extension/) | Runnable Chrome MV3 template (Vite 7, React 19 side panel, classic service worker, zod message protocol with sender validation, versioned storage, managed policy, zero host permissions) + [`docs/`](extension/docs/) 00–14, [`AGENTS.md`](extension/AGENTS.md), [`MEMORY.md`](extension/MEMORY.md), 7 client contracts (plus parts), 11 agents, 19 skills/commands, node contract evals | Ready |
| [`desktop/`](desktop/) | Runnable Qt 6 Widgets template (C++20, CMake presets, one static library per layer with link-time rules, MVVM notes slice, SQLite, managed policy, headless Qt Test) + [`docs/`](desktop/docs/) 00–14, [`AGENTS.md`](desktop/AGENTS.md), [`MEMORY.md`](desktop/MEMORY.md), 7 client contracts (plus parts), 11 agents, 19 skills/commands, C++ contract evals | Ready |
| [`desktop-electron/`](desktop-electron/) | Runnable Electron 45 + TypeScript template (Vite 7 multi-config, Electron Forge with @electron/fuses, three-process trust model, sandboxed renderers, typed IPC with envelope validation, MVVM notes slice, `node:sqlite`, vitest architecture tests) + [`docs/`](desktop-electron/docs/) 00–14, [`AGENTS.md`](desktop-electron/AGENTS.md), [`MEMORY.md`](desktop-electron/MEMORY.md), 7 client contracts (plus parts), 11 agents, 21 skills/commands, node contract evals | Ready (Playwright e2e gate SKIPS without a display/Electron binary) |
| [`frontend-mobile/`](frontend-mobile/) | Runnable React Native + Expo template (SDK 58, React 19.3, RN 0.88, plain App entry, device tiers + quality governor, typed route table, MVVM notes slice, vitest architecture tests, Metro export gate) + [`docs/`](frontend-mobile/docs/) 00–14, [`AGENTS.md`](frontend-mobile/AGENTS.md), [`MEMORY.md`](frontend-mobile/MEMORY.md), 7 client contracts (plus parts), 11 agents, 19 skills/commands, node contract evals | Ready |
| [`mobile-android/`](mobile-android/) | Runnable native Android template (Gradle 9.6, AGP 9.5, Kotlin 2.4, Compose, one Gradle module per layer, Navigation 3 typed NavKey, UDF notes slice, JVM tests, Gradle kit evals) + [`docs/`](mobile-android/docs/) 00–14, [`AGENTS.md`](mobile-android/AGENTS.md), [`MEMORY.md`](mobile-android/MEMORY.md), 7 client contracts (plus parts), 11 agents, 19 skills/commands, JVM contract evals | Ready |
| [`mobile-ios/`](mobile-ios/) | Runnable native iOS template (Swift 6, SwiftUI, iOS 18, XcodeGen `project.yml`, one SwiftPM package per layer, typed `NotesRoute` enum, UDF notes slice, Swift Testing, node contract evals, native gates that SKIP off macOS) + [`docs/`](mobile-ios/docs/) 00–14, [`AGENTS.md`](mobile-ios/AGENTS.md), [`MEMORY.md`](mobile-ios/MEMORY.md), 7 client contracts (plus parts), 11 agents, 19 skills/commands, node contract evals | Ready (native gates pending macOS/CI) |
| [`frontend/`](frontend/) | Runnable React 19 + Vite template v2 (TypeScript strict, MVVM + layer walls, four experience domains landings/auth/user/admin, per-page `{page}_{lang}.json` i18n, brand manifest + tokens + isotype, D3 charts, Motion modal, SmartImage, pagination with URL state, brand-driven landing-asset pipeline, 54 tests + 17 evals, staged verify gate) + 10 agents, 19 skills/commands, schemas, manifest, installer and kit linters | Ready (npm; GitHub CI workflows not added) |
| [`cli/`](cli/) | Runnable Node CLI template (TypeScript strict, headless core over ports, versioned exit-code and JSON envelope contracts, stdout/stderr split, vitest plus architecture tests, node contract evals, staged verify gate) + 9 agents, 19 skills/commands (nine adapted MIT skills included), schemas, manifest, installer and kit linters | Ready (npm; GitHub CI workflows not added) |
| [`cli-rust/`](cli-rust/) | Runnable Rust CLI/TUI template (3-crate workspace: `cli`, `cli-core`, `cli-contracts`; clap mode router, layered config precedence, versioned exit-code + JSON envelope contracts, terminal output sanitizer, 53 unit/contract/architecture tests + 19 contract evals, three-OS CI, staged verify gate) + 10 agents, 19 skills/commands, schemas, manifest, installer and kit linters | Ready (Rust 1.93.1; clippy/fmt/deny and 17-stage verify green) |
| [`devops-frontend/`](devops-frontend/) | Runnable static-frontend deployment kit (Vite + TypeScript SPA, artifact contract with runtime `config.json`/`version.json`/`_headers`/`_redirects`, Cloudflare/AWS/Nginx recipes, `seal-dist.sh` with checksums+SBOM+secrets scan, fail-closed `render-config.sh`, smoke probes, 32 tests + 21 contract evals, pnpm lockfile, staged verify gate) + agents, skills/commands, docs/ADRs | Ready (pnpm 11.10; `make ci`/`make verify` 17/17 green) |
| [`desktop-gpui/`](desktop-gpui/) | Runnable Rust GPUI desktop template (portable crates + `ui`-feature-gated gpui crate, 170 tests + 19 contract evals, pinned lockfile, cargo-deny, 15-stage staged verify; the ui gate is opt-in and needs the platform deps) + agents/skills/commands, docs/ADRs, CI | Ready (default gate headless; ui gate needs libxkbcommon-x11 + GPU) |

The [Go directory](golang/) is the reference implementation for the backend kits; the
[extension kit](extension/) is the reference for the client kits.

Every kit is a **runnable template**, not a snapshot: a renamed copy is a
working project. `frontend/` and `cli/` use npm with a committed
`package-lock.json`; the earlier kits use pnpm. The contract a
kit must satisfy — required surface, two eval
tiers, frozen domain-adapted fixtures, local playbook copies — is
[`PLAYBOOK_CLAUDE_CODE.md`](PLAYBOOK_CLAUDE_CODE.md) §21; the shared gate surface (`make ci`, `make evals`,
`make verify`) and what each gate proves is [`PLAYBOOK_TESTS.md`](PLAYBOOK_TESTS.md) §12.

### 3.3 Client families and the instruction budget

Each kit ships a path-scoped rule,
[`.claude/rules/playbooks.md`](golang/.claude/rules/playbooks.md), generated by
[`scripts/claude-kit/generate-playbook-rules.py`](scripts/claude-kit/generate-playbook-rules.py): it
names the code roots and points at the local playbooks; **none is
`@`-imported**. The harness keeps the first 40,000 chars of an instruction
file and caps the always-on set ([CLAUDE.md](kit/CLAUDE.md)/[AGENTS.md](golang/AGENTS.md) + imports + path-less
rules) at 120,000 chars; importing a playbook set is how a repo silently loses
half its contract while warning every session.

[`scripts/instruction-budget.sh`](scripts/instruction-budget.sh) ships in every kit and runs from
[`verify-template.sh`](golang/scripts/verify-template.sh); it fails when a file would be truncated or the set is
over budget. To adopt another playbook, add its path to the rule — not an
import.

The 40,000-char limit is hard for **always-on** instruction files. A playbook
is loaded on demand, so [`scripts/playbook-lint.py`](scripts/playbook-lint.py)
reports one over that size as a warning and
[`scripts/split-playbook.py`](scripts/split-playbook.py) splits it at section
boundaries into the `_PART<n>` companions. All current playbooks are under the
threshold. See
[`docs/adr/0002-playbook-size-is-split.md`](docs/adr/0002-playbook-size-is-split.md).

### 3.4 The Beautiful series

Every stack playbook has a runnable, machine-checkable companion repository.
Each one ships three standard Agent Skills — write (`<stack>-best-practices`),
review (`<stack>-review`) and port (`<stack>-port`) — plus a drop-in linter
config whose rules are proven to fire, a skill validator, and the same gate
shape (`check-skill`, `check-examples`, `check-lints` or the native
equivalent). The playbooks are the contract; these repositories are the
enforcement and the worked examples for frontier models.

The relationship is **1:n and bidirectional**: this repository is the single
normative source (the 1), and these twenty-one repositories are the implementations
(the n). The playbook governs each implementation; a gap found in an
implementation is reported back into the playbook. The normative rule, the two
directions and the registry are in
[`PLAYBOOK_MASTER_PART3.md` §12](PLAYBOOK_MASTER_PART3.md).

| Playbook | Companion repo(s) | Stack |
| --- | --- | --- |
| [`PLAYBOOK_BACKEND.md`](PLAYBOOK_BACKEND.md) | [beautiful-go](https://github.com/Facta-Dev/beautiful-go), [beautiful-nodejs](https://github.com/Facta-Dev/beautiful-nodejs), [beautiful-python](https://github.com/Facta-Dev/beautiful-python), [beautiful-rust](https://github.com/Facta-Dev/beautiful-rust) | Go, Node.js/TypeScript, Python, Rust |
| [`PLAYBOOK_JAVA_J2EE.md`](PLAYBOOK_JAVA_J2EE.md) | [beautiful-j2ee](https://github.com/Facta-Dev/beautiful-j2ee) | Java enterprise (J2EE / Jakarta EE 11) |
| [`PLAYBOOK_FRONTEND.md`](PLAYBOOK_FRONTEND.md) | [beautiful-react](https://github.com/Facta-Dev/beautiful-react) | React 19 + TypeScript |
| [`PLAYBOOK_CHROME_EXTENSION.md`](PLAYBOOK_CHROME_EXTENSION.md) | [beautiful-extension](https://github.com/Facta-Dev/beautiful-extension) | Chrome MV3 + TypeScript |
| [`PLAYBOOK_DESKTOP_QT.md`](PLAYBOOK_DESKTOP_QT.md) | [beautiful-qt](https://github.com/Facta-Dev/beautiful-qt) | Qt 6 + C++20 |
| [`PLAYBOOK_DESKTOP_ELECTRON.md`](PLAYBOOK_DESKTOP_ELECTRON.md) | [beautiful-electron](https://github.com/Facta-Dev/beautiful-electron) | Electron 45 + TypeScript |
| [`PLAYBOOK_FRONTEND_MOBILE.md`](PLAYBOOK_FRONTEND_MOBILE.md) | [beautiful-react-native](https://github.com/Facta-Dev/beautiful-react-native) | React Native + Expo |
| [`PLAYBOOK_MOBILE_ANDROID_KOTLIN.md`](PLAYBOOK_MOBILE_ANDROID_KOTLIN.md) | [beautiful-android](https://github.com/Facta-Dev/beautiful-android) | Kotlin + Compose |
| [`PLAYBOOK_MOBILE_IOS_SWIFT.md`](PLAYBOOK_MOBILE_IOS_SWIFT.md) | [beautiful-ios](https://github.com/Facta-Dev/beautiful-ios) | Swift 6 + SwiftUI |
| [`PLAYBOOK_CLI.md`](PLAYBOOK_CLI.md) | [beautiful-cli](https://github.com/Facta-Dev/beautiful-cli) | TypeScript CLI/TUI |
| [`PLAYBOOK_CLI_RUST.md`](PLAYBOOK_CLI_RUST.md) | [beautiful-cli-rust](https://github.com/Facta-Dev/beautiful-cli-rust) | Rust CLI/TUI |
| [`PLAYBOOK_MCP_CODE_MODE_RUST.md`](PLAYBOOK_MCP_CODE_MODE_RUST.md) | [beautiful-mcp](https://github.com/Facta-Dev/beautiful-mcp) | Rust MCP + Code Mode (implementation; no kit) |
| [`PLAYBOOK_DEVOPS_INFRA.md`](PLAYBOOK_DEVOPS_INFRA.md) | [beautiful-devops](https://github.com/Facta-Dev/beautiful-devops) | Platform and infrastructure (devops-series **hub**, 1:n over the delivery packs; implementation; no kit) |
| [`PLAYBOOK_DEVOPS_FRONTEND.md`](PLAYBOOK_DEVOPS_FRONTEND.md) | [beautiful-devops-frontend](https://github.com/Facta-Dev/beautiful-devops-frontend) | Static frontend deployment |
| [`PLAYBOOK_DEVOPS_CLI.md`](PLAYBOOK_DEVOPS_CLI.md) | [beautiful-devops-cli](https://github.com/Facta-Dev/beautiful-devops-cli) | CLI release channels and updates (no kit) || [`PLAYBOOK_DEVOPS_MOBILE.md`](PLAYBOOK_DEVOPS_MOBILE.md) | [beautiful-devops-mobile](https://github.com/Facta-Dev/beautiful-devops-mobile) | Mobile store delivery and OTA (no kit) |
| [`PLAYBOOK_DEVOPS_CHROME_EXTENSION.md`](PLAYBOOK_DEVOPS_CHROME_EXTENSION.md) | [beautiful-devops-extension](https://github.com/Facta-Dev/beautiful-devops-extension) | Extension store delivery (no kit) |

The shared contracts — [`PLAYBOOK_URLS.md`](PLAYBOOK_URLS.md), [`PLAYBOOK_TESTS.md`](PLAYBOOK_TESTS.md),
[`PLAYBOOK_SECURITY.md`](PLAYBOOK_SECURITY.md), [`PLAYBOOK_AUDIT.md`](PLAYBOOK_AUDIT.md) and [`PLAYBOOK_CLAUDE_CODE.md`](PLAYBOOK_CLAUDE_CODE.md) —
apply across the series: every companion repo carries the same three-skill
shape, the same "unbreakable contract" wording, and a CI workflow, and every
rule it enforces cites the playbook it comes from. All repositories are public
under <https://github.com/Facta-Dev> and link to each other as the 1:n series
described in [`PLAYBOOK_MASTER_PART3.md` §12](PLAYBOOK_MASTER_PART3.md). The
twenty-one companion repositories are also listed under skills in [§4.1](#41-skills-and-factory-packs).


### 3.5 Siblings

The twenty-one companion repositories, each of which links back to this
repository and to every other sibling:

[beautiful-android](https://github.com/Facta-Dev/beautiful-android),
[beautiful-cli](https://github.com/Facta-Dev/beautiful-cli),
[beautiful-cli-rust](https://github.com/Facta-Dev/beautiful-cli-rust),
[beautiful-desktop-gpui](https://github.com/Facta-Dev/beautiful-desktop-gpui),
[beautiful-devops](https://github.com/Facta-Dev/beautiful-devops),
[beautiful-devops-cli](https://github.com/Facta-Dev/beautiful-devops-cli),
[beautiful-devops-extension](https://github.com/Facta-Dev/beautiful-devops-extension),
[beautiful-devops-frontend](https://github.com/Facta-Dev/beautiful-devops-frontend),
[beautiful-devops-mobile](https://github.com/Facta-Dev/beautiful-devops-mobile),
[beautiful-electron](https://github.com/Facta-Dev/beautiful-electron),
[beautiful-extension](https://github.com/Facta-Dev/beautiful-extension),
[beautiful-go](https://github.com/Facta-Dev/beautiful-go),
[beautiful-ios](https://github.com/Facta-Dev/beautiful-ios),
[beautiful-j2ee](https://github.com/Facta-Dev/beautiful-j2ee),
[beautiful-mcp](https://github.com/Facta-Dev/beautiful-mcp),
[beautiful-nodejs](https://github.com/Facta-Dev/beautiful-nodejs),
[beautiful-python](https://github.com/Facta-Dev/beautiful-python),
[beautiful-qt](https://github.com/Facta-Dev/beautiful-qt),
[beautiful-react](https://github.com/Facta-Dev/beautiful-react),
[beautiful-react-native](https://github.com/Facta-Dev/beautiful-react-native),
[beautiful-rust](https://github.com/Facta-Dev/beautiful-rust).

The relationship is bidirectional: this repository is the normative source, and
each sibling reports a gap back here instead of patching the contract silently.

## 4. Skills, tooling and references

Orgs: [**Facta-Dev**](https://github.com/Facta-Dev) (skills and tooling),
[**contextzero**](https://github.com/contextzero) (tooling), and
[**matiasbaglieri**](https://github.com/matiasbaglieri) (personal tooling).
Visibility varies; several public repos are forked skill packs vendored for
use, not authored here.

### 4.1 Skills and factory packs

| Repo | What it is |
| --- | --- |
| [Facta-Dev/skills](https://github.com/Facta-Dev/skills) | Engineering skill pack ("skills for real engineers") |
| [Facta-Dev/skills-images-video-audio-3d](https://github.com/Facta-Dev/skills-images-video-audio-3d) | Image, video, audio and 3D generation skills (84 skills) |
| [Facta-Dev/garden-skills](https://github.com/Facta-Dev/garden-skills) | Web design, knowledge retrieval, video presentation skill pack |
| [beautiful-go](https://github.com/Facta-Dev/beautiful-go), [beautiful-nodejs](https://github.com/Facta-Dev/beautiful-nodejs), [beautiful-python](https://github.com/Facta-Dev/beautiful-python), [beautiful-rust](https://github.com/Facta-Dev/beautiful-rust), [beautiful-j2ee](https://github.com/Facta-Dev/beautiful-j2ee), [beautiful-react](https://github.com/Facta-Dev/beautiful-react), [beautiful-extension](https://github.com/Facta-Dev/beautiful-extension), [beautiful-cli](https://github.com/Facta-Dev/beautiful-cli), [beautiful-react-native](https://github.com/Facta-Dev/beautiful-react-native), [beautiful-qt](https://github.com/Facta-Dev/beautiful-qt), [beautiful-electron](https://github.com/Facta-Dev/beautiful-electron), [beautiful-android](https://github.com/Facta-Dev/beautiful-android), [beautiful-ios](https://github.com/Facta-Dev/beautiful-ios), [beautiful-mcp](https://github.com/Facta-Dev/beautiful-mcp), [beautiful-devops](https://github.com/Facta-Dev/beautiful-devops), [beautiful-cli-rust](https://github.com/Facta-Dev/beautiful-cli-rust), [beautiful-devops-frontend](https://github.com/Facta-Dev/beautiful-devops-frontend), [beautiful-desktop-gpui](https://github.com/Facta-Dev/beautiful-desktop-gpui), [beautiful-devops-cli](https://github.com/Facta-Dev/beautiful-devops-cli), [beautiful-devops-mobile](https://github.com/Facta-Dev/beautiful-devops-mobile), [beautiful-devops-extension](https://github.com/Facta-Dev/beautiful-devops-extension) | The twenty-one Beautiful-series skill packs (see [§3.4](#34-the-beautiful-series)) |
| [Facta-Dev/archify](https://github.com/Facta-Dev/archify) | Architecture / workflow / sequence diagram skill |
| [Facta-Dev/the-architect](https://github.com/Facta-Dev/the-architect) | Blueprint meta-agent (MIT, Enrique Rocha — upstream [soyenriquerocha/the-architect](https://github.com/soyenriquerocha/the-architect)): interview → stack research → validated blueprint; the kit's [`blueprint`](kit/skills/blueprint/) skill adapts it — maintained fork (sync upstream, fix bugs, PR upstream), cloned as a reference library |
| [Facta-Dev/ponytail](https://github.com/Facta-Dev/ponytail) | Fork of the lazy-senior-dev skill behind the `ponytail` plugin |
| [Facta-Dev/superpowers](https://github.com/Facta-Dev/superpowers), [Facta-Dev/frontend-slides](https://github.com/Facta-Dev/frontend-slides), [Facta-Dev/marketingskills](https://github.com/Facta-Dev/marketingskills), [Facta-Dev/ui-ux-pro-max-skill](https://github.com/Facta-Dev/ui-ux-pro-max-skill), [Facta-Dev/awesome-claude-skills](https://github.com/Facta-Dev/awesome-claude-skills), [Facta-Dev/awesome-claude-*](https://github.com/orgs/Facta-Dev/repositories?q=awesome-claude) | Vendored skill/framework collections |

### 4.2 Internal tooling

| Repo | What it is |
| --- | --- |
| [Facta-Dev/ai-coding-playbook](https://github.com/Facta-Dev/ai-coding-playbook) | This repo: working model, plugins, playbooks |
| [Facta-Dev/aws-ec2-setup](https://github.com/Facta-Dev/aws-ec2-setup) | Declarative Ubuntu infrastructure stack (PostgreSQL 17 + pgvector) |
| [Facta-Dev/claude-code-cli-cost-tracker](https://github.com/Facta-Dev/claude-code-cli-cost-tracker) | Cost tracking for the `claude` CLI |
| [Facta-Dev/open-code-review](https://github.com/Facta-Dev/open-code-review) | Code review CLI (`ocr`): deterministic file and rule selection plus an agent that reviews diffs with line-level findings |
| [matiasbaglieri/terrain](https://github.com/matiasbaglieri/terrain) | Agent tooling: RTK-style read/grep, skills and codegraph wiring |
| [Facta-Dev/OmniRoute](https://github.com/Facta-Dev/OmniRoute) | Model/gateway routing dashboard (private working copy of [diegosouzapw/OmniRoute](https://github.com/diegosouzapw/OmniRoute)) |
| [contextzero/repomix](https://github.com/contextzero/repomix) | Private working copy of [yamadashy/repomix](https://github.com/yamadashy/repomix) with local changes on `main` |
| [Facta-Dev/the-architect](https://github.com/Facta-Dev/the-architect) | Maintained fork of [soyenriquerocha/the-architect](https://github.com/soyenriquerocha/the-architect) (upstream wired as `remote upstream`; sync fast-forward, bugs fixed here and PR'd upstream) — the blueprint meta-agent the kit's [`blueprint`](kit/skills/blueprint/) skill adapts |

### 4.3 Reference clones (upstream, read-only)

Cloned for study or as vendored dependencies, not owned or contributed to:
[storytold/craft-anything](https://github.com/storytold/craft-anything), [rmcrackan/Libation](https://github.com/rmcrackan/Libation), [OlaProeis/Ferrite](https://github.com/OlaProeis/Ferrite),
[jo-inc/camofox-browser](https://github.com/jo-inc/camofox-browser), [aldinokemal/go-whatsapp-web-multidevice](https://github.com/aldinokemal/go-whatsapp-web-multidevice),
[EasyDevv/project-to-markdown](https://github.com/EasyDevv/project-to-markdown), [JoasASantos/REA-Prompts](https://github.com/JoasASantos/REA-Prompts),
[samber/cc-skills-golang](https://github.com/samber/cc-skills-golang), and the upstream forks in the Facta-Dev org
([ChatDev](https://github.com/Facta-Dev/ChatDev), [Fooocus](https://github.com/Facta-Dev/Fooocus), [FreeCAD](https://github.com/Facta-Dev/FreeCAD), [HunyuanVideo](https://github.com/Facta-Dev/HunyuanVideo), [MinerU](https://github.com/Facta-Dev/MinerU), [Wav2Lip](https://github.com/Facta-Dev/Wav2Lip),
[facefusion](https://github.com/Facta-Dev/facefusion), …).

### 4.4 The AI toolchain

The kit installs and wires the same code-intelligence and token stack into every
working-set repository; [`PLAYBOOK_INSTALL.md` §4.2](PLAYBOOK_INSTALL.md#42-code-intelligence-and-token-tools)
is the install reference.

| Tool | Role |
| --- | --- |
| [Archify](https://github.com/tt-a1i/archify) | Architecture, workflow, sequence, dataflow and lifecycle diagrams as explorable HTML, typed JSON and SVG under `docs/architecture/`; installed as a user-scope skill. |
| [Graphify](https://github.com/Graphify-Labs/graphify) | Repository knowledge graph at `graphify-out/graph.json` (installed as `graphifyy[sql]`, so migrations index too); `/graphify` plus `graphify query`, `path` and `explain` answer cross-file and document questions. |
| [CodeGraph](https://github.com/colbymchenry/codegraph) | Symbol graph at `.codegraph/`; `codegraph explore`, `impact` and `affected`, plus the `codegraph_explore` MCP tool, answer structural questions before grep. |
| [RTK](https://github.com/rtk-ai/rtk) | Token-optimized shell proxy: the `PreToolUse` hook rewrites Bash commands; `rtk gain` reports savings and `rtk discover` finds missed opportunities. |
| [claudectx](https://github.com/Horilla/claudectx) | Context audit: `npx claudectx analyze` reports what loads and what it costs; `optimize --apply` is the only mutating command. |
| [Codebase Memory MCP](https://github.com/DeusData/codebase-memory-mcp) | Optional second code graph over MCP; the installer sets `CBM_STARTUP_TIMEOUT_MS` and `MCP_TIMEOUT` for its large binary. |
| [Understand Anything](https://github.com/Egonex-AI/Understand-Anything) | Codebase-comprehension plugin: layers, guided tours and the knowledge-graph dashboard. |
| [claude-code-cli-cost-tracker](https://github.com/Facta-Dev/claude-code-cli-cost-tracker) | Stop-hook accounting: per-model input, output, cache-read, cache-write and total tokens, with USD, in `.claude/costs.json`. |
| [Open Code Review](https://github.com/Facta-Dev/open-code-review) | `ocr` CLI: deterministic file and rule selection (`ocr delegate`, LLM-free) plus the agent review pipeline (`ocr review`); native mode reuses the Claude Code env endpoint with `--model`. Gates TDD slices and spec verification. |

`configure-repo.sh` wires the per-repo `scripts/hooks/knowledge-sync.sh` and
`scripts/hooks/cost-sync.sh`, builds the initial `.codegraph/` and
`graphify-out/` indexes (`--no-index` skips; the hook only updates indexes that
already exist), and ignores both paths; the `memory-ops` rule makes the graph-first order
binding: CodeGraph and Graphify before grep, the repository `MEMORY.md` before
re-deriving history. The indexes and the cost file are local and gitignored;
only the Archify HTML, JSON and SVG set is committed.

Verified on 2026-12-07: Archify 3.3.5, Graphify 0.9.124, CodeGraph 1.6.4,
RTK 0.47.0, claudectx 1.1.5, Codebase Memory 0.12.1, Understand Anything
2.9.8 and Open Code Review 22cfc24. Terrain stays an optional evaluation
([`PLAYBOOK_INSTALL.md` §4.3](PLAYBOOK_INSTALL.md#43-optional-evaluation-archify-and-terrain));
it is not part of the default install.

---

## 5. Adding a repo to the inventory

A repo belongs here when it is actively worked on. To add one:

1. Add a row to the matching table — repo and one line of role.
2. Append the `model-routing:ollama` block to its [`CLAUDE.md`](CLAUDE.md) (idempotent
   marker; see [`CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md` §6](CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md)).
3. Enable only the project-level plugins the baseline does not cover.
4. Point the repo's [`CLAUDE.md`](CLAUDE.md) at the playbooks in [§3](#3-standard-playbooks) instead of restating
   them — through a path-scoped rule, never an `@`-import (§3.3).
5. Configure it with [`scripts/claude-kit/configure-repo.sh`](scripts/claude-kit/configure-repo.sh) `<repo> --provider=ollama|anthropic|both`
   and confirm with `--check`; then run [`kit_check.py`](scripts/claude-kit/kit_check.py) and confirm the repo
   carries no user-scope duplicate of a plugin command or agent. A stack kit
   is a template, not an install: a new app copies `<kit>/` and runs its
   `scripts/rename.sh <slug> <scope>`.

The full runbook — add a playbook, add a kit, add a Beautiful repository, or
refresh the series after an Anthropic change — is
[`NEW_UPDATE_PLAYBOOK.md`](NEW_UPDATE_PLAYBOOK.md).

## 6. License

MIT — see [`LICENSE`](LICENSE). The Agent Skills adapted from MIT-licensed
upstreams keep their MIT notices in each `CREDITS.md`.
