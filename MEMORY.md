# MEMORY.md — ai-coding-playbook

Durable operational memory for this repo: decisions, constraints and
pointers. One fact per line under the right heading; no transcripts, no
secrets.

## Protocol

This repo follows the memory-ops rule (`.claude/rules/memory-ops.md`):
for structural questions consult the indexes before grep/read — CodeGraph
(`.codegraph/`, `codegraph explore "<question>"`) and Graphify
(`graphify-out/graph.json`, `graphify query "<question>"`). The
knowledge-sync hook keeps both fresh after edits.

## Decisions

- Blueprint is a **pre-repo design artifact** (`./blueprints/`); the SDD flow
  (`spec-new` → `spec-verify`, `specs/<slug>/`) owns changes made inside an
  existing repo. Blueprint `tasks.json` and SDD `tasks.md` are different files
  and must never share a name or a directory.
- Stack kits are **templates, not installers**: a new app is `cp -R <kit>/`
  plus `scripts/rename.sh <slug> <scope>`; an existing repo gets
  `configure-repo.sh` (generic wiring) plus its Beautiful skill pack.
  `configure-repo.sh --kit` fails on purpose — never reintroduce kit installs
  into existing repos (placeholders and duplicate agent names).
- Code review is part of the loop via **Open Code Review** (`ocr`, fork
  `Facta-Dev/open-code-review`, mirror of upstream `22cfc24`): `tdd-cycle`
  runs the LLM-free `ocr delegate preview|rule` gate per slice; `spec-verify`
  runs native `ocr review` with a model tier different from the implementer
  and records critical/high findings in `verify.md`. OCR excludes docs
  (`.md` is `unsupported_ext`), so a docs-only slice has nothing to review.

## Constraints

- `blueprint-lint.py` enforces the machine subset of `PLAYBOOK_BLUEPRINT.md`
  §5 (M1–M10); the `blueprint-validator` agent owns the judgment rows. Do not
  add a machine check without a self-test case; the self-test also asserts the
  hardcoded kit→Beautiful pairs match the `KITS` map, and CI runs it.
- The blueprint flow never hardcodes a version: `stack-researcher` resolves
  live and every pin carries source URL + date.

## Pointers

- Kit surface: `kit/skills/blueprint/`, `kit/agents/blueprint-validator.md`,
  `kit/agents/stack-researcher.md`, `kit/templates/blueprint/`.
- Control: `scripts/claude-kit/blueprint-lint.py` (`--self-test` covers 27
  cases; a broken bundle exits 2).
- `ocr` install: `install-ai-tools.sh --only=ocr` builds the clone
  (`OCR_SRC`, `../work/open-code-review`, or `~/work/open-code-review`) and
  installs `dist/opencodereview` as `~/.local/bin/ocr`; npm is the fallback.
- Review routing: `kit/model-router.json` is the template (installed by
  `install-user-kit.sh` to `~/.claude/model-router.json`); every class —
  `implementation` and `debugging`/review alike — routes to the open-source
  Ollama workhorse (`sonnet`/`medium` and `sonnet`/`high`) and the escalation
  tier is out of the routing entirely (owner rule 2026-12-15; antecedent:
  routine work on `opus` exhausted the Ollama weekly quota and a 429 killed
  a running loop). The runbook section 5.1 is the source. Native `ocr` calls are not billed
  into `.claude/costs.json`; the delegation gate is LLM-free.
  Native review resolves `ANTHROPIC_BASE_URL`/`ANTHROPIC_AUTH_TOKEN` from the
  Claude Code env plus `--model` — no `~/.opencodereview/config.json` needed.
- Attribution: `kit/skills/blueprint/CREDITS.md`; provenance row
  `V-BLUEPRINT-1`.
- Series registry: **twenty-one implementations, sixteen kits**. `beautiful-mcp`
  implements `PLAYBOOK_MCP_CODE_MODE_RUST.md` (split into `_PART2`) and
  `beautiful-devops` implements `PLAYBOOK_DEVOPS_INFRA.md`; neither has a kit.
  Three packs are kit-backed: `beautiful-cli-rust` (kit `cli-rust`,
  `PLAYBOOK_CLI_RUST.md`), `beautiful-devops-frontend` (kit
  `devops-frontend`, `PLAYBOOK_DEVOPS_FRONTEND.md`) and
  `beautiful-desktop-gpui` (kit `desktop-gpui`, `PLAYBOOK_DESKTOP_GPUI.md`),
  so `KITS` and `SERIES_PAIRS` stand at sixteen. All five packs are registered
  in `install-skill-packs.sh`.
- Dual-provider launchers (kit 1.11.0, 2026-12-13): `--provider=both` keeps
  `~/.claude/settings.json` neutral and installs both overlays
  (`~/.claude/providers/`) plus the `claude-ollama` / `claude-anthropic`
  launchers — one config dir, per-session provider switch. Runbook §3.1; spec
  `specs/dual-provider-launcher/`; `install-user-kit.sh --self-test` (42
  assertions) runs in CI.
- Set size (2026-12-15): **57 playbooks, 0 lint warnings** —
  `PLAYBOOK_FRONTEND.md` split by concern into `PLAYBOOK_FRONTEND_PART2.md`
  (Parts index, per-part manifest entry, rewritten § refs, 10-kit + 2-pack
  byte-identical mirrors).
- Delivery series (2026-12-13): `PLAYBOOK_DEVOPS_{CLI,MOBILE,CHROME_EXTENSION}.md`
  are root plays (platform layer, no kit) pairing with
  `beautiful-devops-cli/-mobile/-extension` — local git repos in the working
  set, pending the push to `Facta-Dev` (their `repos.txt` rows are `selected`,
  and `install-skill-packs.sh` carries the PACKS rows). A `DEVOPS` parent id
  does not exist; the plays depend on `DEVOPS_INFRA` and `playbook-lint`
  rejects the missing id. Mirror convention split by pack type, deliberate:
  `beautiful-devops-cli` ships the shared-contract `playbooks/` mirror set
  (the kit-backed shape), while `-mobile` and `-extension` follow the no-kit
  template and route citations to the upstream GitHub URLs — do not "fix" one
  toward the other without a stated policy.
- Evals (2026-12-14): `claude plugin eval` without `--model` resolved the
  escalation tier — pin **`--model sonnet`** on every eval run. `--scaffold`
  is required or the workspace stages empty and every grader fails
  structurally. The CLI 2.1.x accepts only `focus: trace` in grader front
  matter (the older sibling packs carry dead shapes). All nine case.yaml now
  carry `max_turns: 45` / `timeout_seconds: 1500` (prompt.md carries the same
  pair; its values win). Judges read the raw run trace — long runs (big
  traces) push the multi-part weight-2 graders to judge-FAIL. Polish round
  (2026-12-14): every multi-part grader split into narrow single-assertion
  weight-1 graders (9/12/13 splits), `check-skill.py` skips an eval
  `results/` dir, `.gitignore` carries `**/evals/results/`, and the three
  new packs plus all 21 siblings are pushed to `Facta-Dev` (registry at 21;
  the pack amends went up with `--force-with-lease`, owner-approved). Final
  (polished) round: 9/9 cases positive, Δ +0.20…+0.87, mean +0.54 — the
  grader splits paid for themselves. Product rule from the owner: **no
  Anthropic models for implementation or evals in this product — Ollama tiers
  only.**
- Devops series (2026-12-14): `beautiful-devops` is the devops-series **hub**
  (1:n over the four delivery packs) — `deploy-intake` asks what/where/form
  and routes; the provider deploy table (self-hosted/DO/AWS/GCP/Azure) rides
  in its README; the standard deploy shape lives in INFRA §2.1/D16 (Cloudflare
  Tunnel → docker-compose with the Nginx edge, GitHub Actions deploys, K8s/
  Terraform add-ons by ADR) with the Appendix G testable sketch. Platform
  reviewers: terraform/kubernetes/github-actions (INFRA pack),
  cloud-deploy (Frontend), container-image (CLI); mobile/extension carry none
  on purpose (store-native surfaces).
- Release + gate discipline (2026-12-15): released-pack manifests move in
  lockstep — `plugin.json`, `.claude-plugin/plugin.json` and
  `marketplace.json` versions plus the CHANGELOG compare-link ref, all four
  enforced by the pack's `check-skill.py` (`claude plugin update` is
  version-based: no bump, no delivery to installed users). The
  `j2ee` checker's `_mentions_version` digit-lookbehind bug (it rejected the
  canonical trailing `compare/vA...vB` ref) was fixed in the fork pattern.
  `kit_check.py` gates size where it is authored: body-size checks run only
  against `--root kit/` — the installed machine mirror hosts third-party
  corpora and kit copies, so its size is a mirror fact, not an authoring fact.
- `DEVOPS_INFRA` is a root-only platform contract (no kit, no Beautiful repo);
  the pack self-test's `UNPACKED` set lists tool clones that ship a marketplace
  but are not skills packs (`repomix`, `codebase-memory-mcp`, the scenario
  media collection, `ponytail`).
- Blueprint lineage: `kit/skills/blueprint` adapts **the-architect** (MIT,
  Enrique Rocha — upstream at `soyenriquerocha/the-architect`, was
  `Hainrixz`; the set tracks the **maintained fork** `Facta-Dev/the-architect`
  (local clone wires `upstream` to the author and `origin` to the fork —
  `fetch upstream`, fast-forward merge, push to the fork tracks upstream
  evolution; bugs are fixed in the fork and PR'd upstream — not a
  machine-default install). The upstream v2 carries the full knowledge
  corpora and three subagents; the kit skill stays normative inside the set.
  The fork's subagents are **provider-neutral** (`model: inherit`) — the
  design flow runs on either provider over the kit's launchers — shipped
  upstream as open PRs (`soyenriquerocha/the-architect`: #7 comment-sync,
  #8 provider-neutral).
- ei2 fragmentation (2026-12-14): every Beautiful pack carries ONE net-new
  methodology agent customized from the private ei2 library
  (`templates/ei2/agents/packages/`, 93 MIT packages — the pack agent names
  its source; robustness ×6, design-critique ×8, tool-surface ×1, cli
  ergonomics ×2, listing/AEO ×4). Methodology kept, plumbing dropped,
  vocabulary re-anchored to the pack's play; provenance line + CREDITS row +
  README attribution required on any future pack agent. The kit deliberately
  gained no agents (per-session description budget).
- Codex CLI kit (kit 1.13.0, 2026-12-27): kit/codex with the
  codex-ollama/codex-openai launchers and the scripts/codex-kit installers;
  the five UI/UX plays (UI_UX, AUTH, USER_AUTH, ADMIN, LANDINGS) registered;
  the installer hygiene pattern (dry-run purity, pinned codebase-memory
  portable, --version verification) mirrors the claude kit.
