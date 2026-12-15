---
id: BLUEPRINT
version: 1.1.0
status: active
last_reviewed: 2026-12-01
review_cadence_days: 60
owner: architecture
depends_on: [MASTER, CLAUDE_CODE]
---

# PLAYBOOK_BLUEPRINT.md — from idea to buildable blueprint

A **blueprint** is a design document, not code. It is written before the
repository exists (or before the change): what the system is, what stack it
uses, what it explicitly does not do, and — the section the document exists to
produce — a numbered build order whose every step is executable and verifiable.
A fresh coding agent, with zero prior context, must be able to build from it
without asking a single clarifying question.

This playbook is the normative contract. The `blueprint` skill is the
procedure, the templates are the shape, the validator and the linter are the
controls. Where this playbook and a stack playbook disagree about a stack
decision, the stack playbook wins; where this playbook and the skill disagree
about the flow, this playbook wins and the skill is a bug.

## 1. Scope and the SDD boundary

**Blueprint = pre-repo design.** It ends in a handoff: a bundle (or a single
file) under `./blueprints/` in the user's working directory. It is not tied to
a repository, and the design session writes no application code.

**Spec = per-change inside a repository.** The spec-driven flow in
[`PLAYBOOK_CLAUDE_CODE.md`](PLAYBOOK_CLAUDE_CODE.md) — `spec-new` →
`spec-clarify` → `spec-plan` → `spec-tasks` → `tdd-cycle` → `spec-verify` —
owns changes made *inside* an existing repo: `specs/<slug>/`, Gherkin
acceptance criteria, a per-spec task table. It is unchanged by this playbook.

Two consequences, both load-bearing:

- A blueprint ends where the builder's own SDD loop begins. The blueprint's
  §9 build order is coarse product-level sequencing (one step per sitting); the
  builder writes specs per step if its repo requires them. This playbook does
  not replace or shorten `spec-new`.
- The blueprint's machine-readable file is `tasks.json`. The SDD flow's file is
  `specs/<slug>/tasks.md`. Never use one name for the other, and never put both
  in one place.

What this playbook does **not** restate: stack knowledge
([`PLAYBOOK_BACKEND.md`](PLAYBOOK_BACKEND.md), the stack playbooks and the
Beautiful-series repositories are the authority), the test contract
([`PLAYBOOK_TESTS.md`](PLAYBOOK_TESTS.md)), or the security contract
([`PLAYBOOK_SECURITY.md`](PLAYBOOK_SECURITY.md)). A blueprint cites them; it
does not copy them.

## 2. When to load this playbook

Load it when the deliverable is a **design artifact**:

| Situation | Entry |
|---|---|
| A new product or greenfield project | `blueprint full` |
| The user already knows the stack; the plan just needs writing down | `blueprint quick` |
| A feature, refactor, integration or migration against existing code | `blueprint brownfield` |
| An existing blueprint needs a fresh adversarial audit | `blueprint audit` |
| Pins in an existing blueprint may be stale | `blueprint refresh` |
| A build session resumes from `tasks.json` | `blueprint next` |

Do **not** load it for a per-change spec (use the SDD flow), for code review
(use [`PLAYBOOK_CLAUDE_CODE.md`](PLAYBOOK_CLAUDE_CODE.md) review rules), or as
a substitute for a stack playbook.

## 3. Modes

| Mode | Entry | Deliverable | Gate |
|---|---|---|---|
| **full** | Greenfield, nothing locked | Bundle or single file | Gate A + Gate B + validator PASS |
| **quick** | Greenfield, stack known or build small | Same artifact, smart defaults stated out loud | Same gates; three questions total |
| **brownfield** | Existing repo in the cwd; a binary, bundle or captured traffic is mapped with REA ([`PLAYBOOK_REA.md`](PLAYBOOK_REA.md)) | Change blueprint with Repo Map, Delta and, for a migration, §9.1 | Gate A + Gate B + validator PASS |
| **audit** | Existing blueprint or bundle | Findings table, PASS or FAIL, coverage count | Validator verdict |
| **refresh** | Existing blueprint with pins | Drift table: pinned vs live, with actions | Every pin re-resolved live |
| **next** | Bundle with `tasks.json` | One task card: what to do next and how it is proven done | Every `verify` command printed |

## 4. Pipeline, gates and invariants

```
[new system]  DISCOVERY → DEEP DIVE → ARCHITECTURE →(user confirms)→ GENERATE
[existing code]          BROWNFIELD ────────────────┘
```

Standing invariants — they apply on every turn of the design session:

1. **Never generate before the confirmation gate.** The interview is mandatory;
   fast-track shortens it, never removes it.
2. **At most three questions per message.** Conversational, not an
   interrogation.
3. **Be opinionated.** Recommend one option with a rationale. Never hand the
   user a menu of five.
4. **Mark every unresolved decision inline** as
   `[NEEDS CLARIFICATION: <question> — blocks <what>]`. A marker is closed by an
   answer, a stated default the user confirms, or an explicit Non-Goal.
   Entering GENERATE with an open marker is forbidden.
5. **Never recall a version number from memory.** Every pin traces to a live
   registry check made in this session, recorded with package, version, source
   URL and date. A package that could not be verified says so; an honest gap
   beats a wrong pin.
6. **Every build step carries observable acceptance criteria and a verify
   command.** Form: `WHEN <trigger> THE SYSTEM SHALL <observable response>`
   plus a command that exits 0. "Billing works" is a defect.
7. **The blueprint is self-contained.** A fresh instance with zero context
   builds from it without asking a question.
8. **Write to the user's working directory** — `./blueprints/<slug>/` or
   `./blueprints/<slug>-blueprint.md`. Never inside an installed kit.
9. **Maintain a RUNNING BRIEF.** After each transition, restate in ten lines
   or fewer: product, shape, runtime stack, capabilities, confirmed decisions,
   open markers. It is the memory that survives compaction.
10. **Never write application code.** The deliverable is the document.
11. **Never hard-depend on an optional helper.** If a subagent or skill is
    missing, do the work inline, say so in one line, and keep going.
12. **The repo's conventions beat this playbook's defaults** in brownfield
    work, always. Record a disagreement in the Decision log; never silently
    introduce a second style.
13. **In brownfield work, pins come from the repository's lockfile.** The
    lockfile is what runs today, and it is read, not recalled — invariant 5
    still applies before any bump. An upgrade never rides along unless the
    change requires it; a required upgrade is verified live and carries its
    source URL and date.

**Gate A — zero markers.** Scan the draft for underspecified decisions: scope
boundaries, delete semantics, who can see whose data, account and key
ownership, money, scale, hosting, compliance, content ownership. Emit one
marker per gap, resolve all of them.

**Gate B — adversarial pre-mortem.** Eight angles against the plan: false
assumption, market, competition, viability, unit economics, execution,
six-months-out obituary, blind spot. Keep the three to seven findings that
survive their own rebuttal; each becomes a Risk Register row, a Non-Goal, or a
redesign. The gate is mandatory; the tooling is not.

### 4.1 The Facta tooling map

The design phase has more than this playbook. These are the Facta repositories
that serve it, by phase. The map is a pointer table, not a second registry: the
working-set inventory is `install/repos.txt`; the thirteen kits and their
Beautiful implementations are the `KITS` map in
`scripts/claude-kit/generate-playbook-rules.py`, and
[`PLAYBOOK_MASTER_PART3.md`](PLAYBOOK_MASTER_PART3.md) §12.3 is the full
registry of fifteen implementations (it also lists `beautiful-mcp` and
`beautiful-devops`, the MCP + Code Mode and platform implementations, which have
no kit).

| Phase | Repository | What it contributes |
|---|---|---|
| Discovery | `work/skills` | research against primary sources, grilling interviews, domain modeling, to-spec |
| Discovery | `work/marketingskills` | customer research, competitor profiling, positioning, ICP — the market half of a brief |
| Brownfield map | `work/terrain` | C4 architecture docs plus an agent-context pack, refreshed from the code |
| Brownfield map | `work/codebase-memory-mcp` | persistent code/doc graph: architecture, call paths, blast radius, ADR CRUD |
| Brownfield map | `work/project-to-markdown`, `work/repomix` | repo → one markdown or packed file for analysis, with token counts and secret scanning |
| Brownfield map | `work/claudectx` | context-cost analysis: CLAUDE.md, ignore file, prompt-cache and drift |
| Brownfield, no source tree | `work/REA-Prompts` + [`PLAYBOOK_REA.md`](PLAYBOOK_REA.md) | feature tracing and binary/bundle exploration when the target is an artifact |
| Deep dive | `work/skills`, `work/craft-anything` | primary-source research; clean-room study of an existing target |
| Architecture | `work/archify` | architecture, workflow, sequence, data-flow and lifecycle diagrams as standalone HTML |
| Architecture | `work/ui-ux-pro-max-skill`, `work/garden-skills` | design system (palette, type, components) and browser-rendered visual deliverables |
| Version research | `stack-researcher`; `work/cc-skills-golang` (godig); `work/OmniRoute` | live registry pins; Go package truth; model/provider catalog |
| Blueprint generation | `work/the-architect` | the blueprint meta-agent the kit's `blueprint` skill adapts (MIT, Enrique Rocha — github.com/soyenriquerocha/the-architect) as the **Facta-Dev fork** (`Facta-Dev/the-architect`; local clone wires `upstream` to the author and `origin` to the fork: `git fetch upstream && git merge --ff-only upstream/main && git push origin main` tracks upstream evolution, bugs are fixed in the fork and PR'd upstream — fork `main` carries the provider-neutral agents until those PRs merge; use the fork (clone mode or a local marketplace) until then). Its plugin/clone mode runs on **either provider** — the subagents are provider-neutral (`model: inherit`, Facta-Dev PR upstream) and the kit's dual-provider launchers select the tier, so the design flow works on a Claude subscription session and on an Ollama one alike. The plugin/clone mode carries the full knowledge corpora (14 shapes, 5 runtime tracks, 18 capabilities) and its own three subagents for standalone use — the kit skill stays normative inside this set |
| Generate | `work/awesome-claude-skills`, `work/garden-skills`, `work/skills-images-video-audio-3d` | skill authoring, visual deliverables, media capability skills |
| Build loops | `work/superpowers`, `work/ponytail` | chunked build methodology; minimal-diff discipline for brownfield changes |
| Cost | `work/claude-code-cli-cost-tracker`, `work/claudectx` | per-repository token spend and context cost |

The skill's DISCOVERY shape table is the design-time view of the same
kit→Beautiful pairs; it is not a second registry either.

### 4.2 Model tiers for the design session

The aliases resolve through `ANTHROPIC_DEFAULT_*` — their mapping lives in
[`CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md`](CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md),
never here.

| Work | Tier | How |
|---|---|---|
| DISCOVERY, DEEP DIVE, composition | `sonnet` | the session default |
| ARCHITECTURE message, Gate B pre-mortem | `opus` | ask the user to run `/model opus` before the message, or dispatch the pre-mortem to an `opus` subagent — a session cannot switch its own model |
| `blueprint-validator` | `opus` | pinned in the agent frontmatter |
| `stack-researcher` | `sonnet` | pinned in the agent frontmatter |
| Mechanical work (repo map, lint runs, greps) | `haiku` | only where a subagent or command accepts a model override |

## 5. The fail list — written once

This is the single source of truth for what an unacceptable blueprint is.
Rows tagged **lint** are enforced mechanically by
`scripts/claude-kit/blueprint-lint.py` (check ids M1–M10); rows tagged
**validator** are enforced by the `blueprint-validator` agent's judgment. The
skill and the agent reference this list; neither restates it.

| # | Condition | Control |
|---|---|---|
| 1 | A build step missing any of `Do`, `Done when`, `Verify`, `Checkpoint` | lint M2 |
| 2 | Fewer than one or more than six EARS criteria in a step | lint M3 (warning below two) |
| 3 | A criterion that is not observable — `works`, `looks right`, `is implemented`, `is wired up`, `is complete`, `functions as expected`, `properly handles` | lint M4 |
| 4 | A surviving placeholder or marker — `{PLACEHOLDER}`, `[NEEDS CLARIFICATION`, `TODO`, `TBD` | lint M5 |
| 5 | A Verify block that is absent or not a shell fence, or a Checkpoint without a `step-NN-slug` tag | lint M6 |
| 6 | A missing numbered section 1–20, or a Non-Goals fence with fewer than five rows | lint M1, M8 |
| 7 | A broken bundle: missing `tasks.json`/`epics/`/`workspace/`, a task field absent or invalid, a `verify` string instead of an array, a verify path authored nowhere, or `workspace/.claude/commands/` present | lint M7 |
| 8 | A migration described in §1 or §9 with no §9.1 parity-and-cutover section | lint M9 |
| 9 | A step that retroactively breaks an earlier step's `Verify` — boot-time env validation demanding variables a later step introduces is the canonical shape | validator |
| 10 | A criterion whose completion waits on an outside party — review queue, certificate authority, real device, human sign-off | validator |
| 11 | A dangling reference, or a contract drawn from a section marked `NOT APPLICABLE` | validator |
| 12 | Version provenance missing or contradicted — no source URL/date, a prerelease used as stable, a hosted service given a version, a pin no step installs | validator + stack-researcher |
| 13 | Two emitted artifacts disagreeing about a shared value, a tree-walking config that does not exclude the bundle path, or a resolution convention with no reconciliation | validator |
| 14 | A check the medium cannot observe — a runtime assertion over types, a static parse over a runtime value, a type check over I/O | validator |
| 15 | A known-bad role combination from §9 shipped into the design | validator |
| 16 | A step touching more than five files (`tasks.json` warns at M7; the blueprint step itself is judgment) | validator |
| 17 | A §2 `Series fit` line that is absent (warning), names neither a kit nor a Beautiful repository, names one without its counterpart or a mismatched pair, or states an `EXCEPTION` without a reason | lint M10 |
| 18 | A §2 series citation that does not match the stack the table actually describes | validator |

Findings are BLOCKER, MAJOR or MINOR. PASS requires zero BLOCKER and zero
MAJOR. The bar never moves.

## 6. Emission modes and bundle layout

**The mode is derived from the step count, announced in one line, never
asked.** Twelve or more steps → bundle; eleven or fewer → single file. An
explicit user preference wins silently.

```
./blueprints/<slug>/
├── blueprint.md          # the 20-section narrative
├── tasks.json            # the machine-readable task DAG
├── epics/
│   └── NN-<name>.md
└── workspace/            # copied INTO the target project root
    ├── CLAUDE.md
    ├── AGENTS.md
    ├── <verify-critical config>
    └── .claude/
        ├── settings.json
        ├── skills/<name>/SKILL.md
        └── rules/<name>.md
```

- The bundle lives under `./blueprints/` in the user's working directory.
- `workspace/` is copied as one directory into the target project root; on a
  brownfield repo, `CLAUDE.md` and `AGENTS.md` **merge into** the existing
  files, never overwrite them.
- `workspace/` also carries every config a `Verify` command needs in order to
  run — runner configs, fixtures, compose files — at its project path.
- **`.claude/commands/` is never emitted.** A slash command fires only when a
  human types it; an autonomous builder types nothing. Repeatable workflows go
  in `.claude/skills/`.
- Single-file mode inlines §19 as fenced blocks, has no `tasks.json` and no
  `epics/`; resume is manual.

**Handoff pointers.** Once the validator passes, name the optional
Facta-native next steps with their fallbacks: `package_builder` (pb.facta.dev)
instantiates the scaffold and its spec gate decides the merge; `ei2` runs the
bounded build loop; `claude-code-cli-cost-tracker` (`cccost`) reports the
build's token spend. Each is a pointer with a manual fallback — never a
dependency.

## 7. The step contract

Every build step is one sitting: at most five files, two to six acceptance
criteria, one round of design thinking. A step has exactly four fields:

```markdown
#### Step N — Short imperative title

**Do**
Files created or modified, tests included. Reference sections by number;
never restate a version pin.

**Done when**
- [ ] WHEN <trigger> THE SYSTEM SHALL <observable response>

**Verify**
```bash
<literal command>   # expect: exit 0 — the assertion
```

**Checkpoint**
```bash
git add -A && git commit -m "step N: <slug>"
git tag step-NN-<slug>
```
```

Rules that make the form work:

- **Verify exits 0 when the step is correct.** A documented error path is
  wrapped: `status=0; cmd || status=$?; test "$status" -eq N`. A bare `!` or
  `test $? -ne 0` passes vacuously and is not a gate.
- **A Verify may not depend on its own Checkpoint.** At Verify time the work is
  untracked and the tag does not exist; assert files on disk instead.
- **No derived number you did not count.** If a gate asserts a count, derive it
  from the artifact and state it identically everywhere; prefer a property
  ("every entity exists") over a magic number.
- **Human-dependent checks are not build gates.** Store review, a real device,
  a certificate authority, a human approval: post-build launch checklist.
- **Nothing that only the medium cannot observe.** If a command cannot decide
  it, it is not a criterion.
- **10–18 steps total, epics of 5–9 steps.** Fewer steps means they are too
  coarse; more means v1 is too wide.

## 8. The `tasks.json` contract

Bundle mode only. A JSON array (no wrapper) of task objects with `id`
(`E{n}-T{n}`), `title`, `epic`, `dependencies`, `priority`, `acceptance`,
`verify` (always an array), `checkpoint`, `files`, `status`
(`pending`/`in_progress`/`done`). Array order **is** the build order; never
re-rank. `priority` is metadata for humans, never a selector.

- **Path closure:** every path a `verify` command names is authored by this
  task's `files`, an earlier task's `files`, or a file under `workspace/`.
- **Crash recovery:** resolve every `in_progress` task first by re-running its
  full `verify` array; all-zero → `done`, any failure → finish that task.
  Never reset to `pending`; never start another task while one is unresolved.
- **One task per handoff:** `blueprint next` prints one card, not three.
- The full field rules and resume protocol are in
  `kit/templates/blueprint/tasks.md`.

## 9. Known-bad role combinations (rules, not data)

Checked before the stack is locked. A hit is a design error, not a warning:
change the stack, or record in the blueprint why the conflict does not apply.
Versions never appear here; `stack-researcher` resolves them live.

| Conflict | What breaks | Do instead |
|---|---|---|
| Two identity providers (hosted provider + framework auth library) | Two session cookies, two user tables, no source of truth | Exactly one owns the session; the second is only a federated login into it |
| Utility CSS + runtime CSS-in-JS | Two cascade models; client boundary defeats server rendering | One paradigm; move an existing system to its compiled variant before porting |
| Long-lived worker + request-scoped host | The loop runs locally, evaporates in production | Split tiers: request-scoped web, long-lived worker, one database |
| In-memory realtime state + horizontally scaled host | Rooms and presence are per-instance; reconnects land elsewhere | External pub/sub and external state store |
| Raw-TCP driver + a runtime without sockets | Connects at dev, fails at runtime on the edge | The platform's HTTP/WebSocket driver or an ORM adapter |
| Serverless connections + un-pooled Postgres | Connection exhaustion under the first spike | Pool for the app, direct URL for migrations and workers |
| Document database + relational data | Joins and invariants become racy application code | Postgres; `jsonb` for genuinely shapeless payloads |
| SQL ORM + SDK-only document platform | No SQL wire protocol exists | The platform SDK, or a SQL database |
| Schema-first graph API + simple CRUD | Gateway and resolvers for six endpoints | REST or typed RPC; graph only when many clients need many shapes |
| A second HTTP framework inside a full-stack framework | Two routers and middleware chains; auth silently skipped | The framework's own routes, or a separate deployable |
| Two migration systems on one database | Drift; the next migration fails in production | One owns the schema; the dashboard is read-only |
| Custom native modules + a prebuilt generic client | The store client cannot load the native code | Move to a development build at the first native module |
| Extension platform + a pipeline that emits eval or remote code | Dev builds are rejected by CSP; production passes | Static files; keep HMR in a standalone harness page |
| Self-hosted search + a static/edge-only host | No persistent process or disk to run it | Hosted search, or a container host alongside the site |

## 10. Controls

| Control | What it is | What it proves |
|---|---|---|
| `kit/skills/blueprint/SKILL.md` | The design procedure, six modes | The flow is repeatable and self-contained |
| `kit/agents/blueprint-validator.md` | Read-only adversarial auditor | Judgment: zero BLOCKER/MAJOR before handoff |
| `kit/agents/stack-researcher.md` | Live pin resolution | Every version has a source and a date |
| `kit/templates/blueprint/*.md` | Document and task-manifest skeletons | Emission shape |
| `scripts/claude-kit/blueprint-lint.py` | Deterministic structural checks M1–M10, exit 0/1/2, `--self-test` | The machine subset of §5 |

**Fallbacks, stated in one line when used:** if the linter is absent, run the
manual §5 checklist; if the templates are absent, use the skeleton embedded in
the skill; if the validator or researcher will not dispatch, do the work
inline and say the audit or lookup was self-run. The work is required; the
delegation is not.

## 11. Checklist — before a blueprint is handed over

- [ ] Zero `[NEEDS CLARIFICATION]` markers and zero template placeholders.
- [ ] Every section 1–20 present; Non-Goals has at least five rows.
- [ ] §2 carries the `Series fit` line: a kit and its Beautiful repository, or
      an `EXCEPTION` with a reason.
- [ ] Every step has the four fields; every criterion is EARS and observable.
- [ ] Every `Verify` exits 0 on a correct step; error paths are wrapped.
- [ ] Every Checkpoint carries a `step-NN-slug` tag.
- [ ] Every pin has package, version, source URL and date; no pin from memory.
- [ ] Brownfield: pins come from the repository's lockfile, and an upgrade
      appears only when the change requires it.
- [ ] Path closure holds in every `tasks.json` task.
- [ ] Migrations carry §9.1 with all six parts.
- [ ] Known-bad combinations checked; no hit unaddressed.
- [ ] `blueprint-lint` exits 0 (or the manual §5 pass is recorded).
- [ ] The validator returned PASS with zero BLOCKER and zero MAJOR.
- [ ] Handoff names the absolute bundle path, the stack in one table, the task
      count, the first command to run, and the optional handoff pointers with
      their fallbacks.

## 12. References

- [`PLAYBOOK_MASTER.md`](PLAYBOOK_MASTER.md) — precedence and invariants.
- [`PLAYBOOK_CLAUDE_CODE.md`](PLAYBOOK_CLAUDE_CODE.md) — the kit, skills,
  agents and the SDD boundary this playbook hands off to.
- [`PLAYBOOK_TESTS.md`](PLAYBOOK_TESTS.md) — what a `Verify` command is
  allowed to claim.
- [`PLAYBOOK_SECURITY.md`](PLAYBOOK_SECURITY.md) — threat model every
  blueprint inherits.
- [`PLAYBOOK_BACKEND.md`](PLAYBOOK_BACKEND.md) — the backend architecture the
  build must satisfy.
- [`PLAYBOOK_MASTER_PART3.md`](PLAYBOOK_MASTER_PART3.md) — the 1:n series:
  every stack recommendation cites its playbook and its Beautiful repository.
- [`PLAYBOOK_REA.md`](PLAYBOOK_REA.md) — mapping an artifact when there is no
  source tree to read.
- [`CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md`](CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md)
  — what the tier aliases resolve to.
