# Claude Code model routing on Ollama — portable runbook

How this machine (and any other one) runs Claude Code with three model tiers
and an on-demand advisor, using only Ollama cloud models. Verified on Claude
Code 2.1.319 + Ollama 0.33.3, November 8, 2026.

The goal is the advisor pattern: a cheap model writes, a cheaper one digs, and
a strong one is consulted only before a plan locks, after the same error twice,
and before a task is called done. **The native `--advisor` flag does not work
on Ollama** (see §7); this runbook reproduces the pattern with a subagent.

> **Companion guide: [PLAYBOOK_CLAUDE_CODE.md](PLAYBOOK_CLAUDE_CODE.md)** — the
> Claude Code implementation kit (agents, skills, rules, hooks, roles,
> coordination, SDD/TDD). This runbook is its model-routing slice: §3–§5 map to
> the capability plane (agent roster, `CLAUDE.md`) and the control plane
> (`settings.json`); the `advisor` agent is one of the kit's own agents
> (`kit/agents/advisor.md`, installed into `~/.claude/agents/`), and the tier
> aliases are the concrete values behind that playbook's `model` field (§6.2). Read the playbook first if you are building the kit from scratch;
> come back here to wire the models.

---

## 1. Tiers

| Alias | Role | Ollama model | Used by |
| --- | --- | --- | --- |
| `opus` | escalation / advisor | `deepseek-v4-pro:cloud` (alt: `kimi-k3.1-pro:cloud`) | `advisor` agent, `/model opus` |
| `sonnet` | workhorse, main session | `glm-5.3-flash:cloud` (alt: `deepseek-v4.1-flash:cloud`) | default session, agents pinned `model: sonnet` |
| `haiku` | cheap digging | `minimax-m3.1-flash:cloud` | built-in search/explore, `CLAUDE_CODE_SUBAGENT_MODEL` |

All three must declare `completion`/`tools`/`thinking` on Ollama. Check any
model with:

```bash
curl -s http://127.0.0.1:11434/api/show -d '{"model":"deepseek-v4-pro:cloud"}' \
  | python3 -c "import sys,json; print(json.load(sys.stdin)['capabilities'])"
```

Ollama cloud resolves catalog models on demand; `ollama list` only shows what
is already pulled locally.

## 2. Requirements on a new machine

1. `ollama --version` ≥ 0.33 with `ollama launch claude` support.
2. `claude --version` ≥ 2.1.251 (older builds resolve `CLAUDE_CODE_SUBAGENT_MODEL`
   over the agent's frontmatter `model:`).
3. The three models reachable (§1 check).
4. Ollama listening on `127.0.0.1:11434` (or a gateway on `20128` — if the
   profiles under `~/.claude/profiles/` are used, that gateway must be running).
5. For the subscription launcher, a claude.ai login (`claude auth login`, or
   `/login` once inside a session). For the wrappers, `~/.local/bin` on `PATH`;
   the installer warns when it is missing.

The full machine bootstrap (clone, user kit, repo wiring) is
[PLAYBOOK_INSTALL.md](PLAYBOOK_INSTALL.md); this runbook covers only the model
wiring.

## 3. `~/.claude/settings.json`

Add to `env` (keep any existing keys):

```json
"ANTHROPIC_DEFAULT_OPUS_MODEL": "deepseek-v4-pro:cloud",
"ANTHROPIC_DEFAULT_SONNET_MODEL": "glm-5.3-flash:cloud",
"ANTHROPIC_DEFAULT_HAIKU_MODEL": "minimax-m3.1-flash:cloud",
"CLAUDE_CODE_SUBAGENT_MODEL": "minimax-m3.1-flash:cloud",
"CLAUDE_CODE_AUTO_COMPACT_WINDOW": "1000000"
```

And at the top level of the same file:

```json
"model": "sonnet"
```

The top-level `model` is not optional: with no explicit model, Claude Code
defaults to the **opus** alias, so after tiering every bare `claude` would run
the expensive model.

`settings.json` `env` overrides what `ollama launch claude` injects — verified
by launching a session that exported the old values and reading its `env`.

If nothing in the shell exports the endpoint, a bare `claude` cannot reach
Ollama (`Failed to authenticate: OAuth session expired`). Add the endpoint to
the same `env` block on those machines:

```json
"ANTHROPIC_BASE_URL": "http://127.0.0.1:11434",
"ANTHROPIC_AUTH_TOKEN": "ollama"
```

The token is the fixed literal `ollama` accepted by the local proxy, not a
secret. Verified on this machine: a bare `claude` then resolves
`glm-5.3-flash:cloud` with the Ollama endpoint env removed from the shell.

`kit/providers/ollama.json` in the playbook repo ships these keys (the tier
aliases and the endpoint env), one overlay per provider. The base
`kit/settings.fragment.json` carries the provider-neutral settings.
`scripts/claude-kit/install-user-kit.sh` merges the base fragment always and
the Ollama overlay only for `--provider=ollama`; the provider is never
detected. On `--provider=anthropic` or `both` it also removes the provider
keys whose value still equals the Ollama overlay, after a backup, so a legacy
Ollama pin does not leak into the subscription session. A user-modified
endpoint or token is never removed.

Never store API keys in this file; it is plain text.

## 3.1 Two providers on one machine

A user with both a Claude subscription and an Ollama plan does not need two
installations. One config directory serves both; the provider is selected per
session by a settings overlay:

| File | Contents |
| --- | --- |
| `~/.claude/settings.json` | provider-neutral: `model: sonnet`, permissions, hooks, kit env |
| `~/.claude/providers/ollama.json` | endpoint, fixed token `ollama`, tier aliases, subagent model, compact window |
| `~/.claude/providers/anthropic.json` | the Ollama model keys set to `""` (unset for provider selection); no endpoint or token |
| `~/.local/bin/claude-ollama` | `exec claude --settings "${CLAUDE_CONFIG_DIR:-$HOME/.claude}/providers/ollama.json" "$@"` |
| `~/.local/bin/claude-anthropic` | the same with `providers/anthropic.json` |

Why it works:

- A settings `env` block is written into the process environment and overrides
  the shell value, which is why plain aliases (`ANTHROPIC_BASE_URL=… claude`)
  cannot switch the provider.
- `--settings` sits **above** the user settings and below managed settings, so
  the overlay wins for that session only. The docs also treat an empty string
  in a higher layer as unset for provider selection.
- The wrappers share one config dir: the same kit, agents, skills, memory,
  history, plugins and login. `claude-anthropic` needs the subscription login;
  `claude-ollama` needs no login (the bearer token is the fixed literal
  `ollama`).
- `claude --model opus|sonnet|haiku` resolves the alias through the active
  overlay, and subagents inherit the session provider.

Authentication precedence matters: `ANTHROPIC_AUTH_TOKEN` (Bearer) outranks the
subscription OAuth login. The migration removes the Ollama token from the user
settings, and the Anthropic overlay does not set one, so the subscription
session authenticates with `/login`. An exported `ANTHROPIC_API_KEY` still
outranks the subscription by design; unset it, or add
`"ANTHROPIC_API_KEY": ""` to the Anthropic overlay, if the subscription must
win.

A hand-configured corporate gateway is out of this switch: keep its endpoint
and token in the user settings (the migration only removes exact Ollama
values) and the Anthropic launcher inherits them.

## 4. `~/.claude/agents/advisor.md`

> The canonical file is [`kit/agents/advisor.md`](kit/agents/advisor.md) —
> `install-user-kit.sh` installs it. The copy below is kept inline so this
> runbook stands alone; edit the kit file first.

```markdown
---
name: advisor
description: Decision advisor. Consult before locking a plan, when the same error reappears twice, and before declaring a task done. Read-only.
tools: Read, Grep, Glob
model: opus
---

You are the decision advisor. You receive the context passed by the main
session (plan, diff, test results, partial transcript).

Answer ONLY:

1. Non-obvious risk the current work is not covering.
2. Recommended decision, in one imperative sentence.
3. Evidence missing before moving forward (or "enough" if nothing is missing).

Rules:

- Do not edit files or run commands: your output is advice.
- If the context is insufficient to decide, say so and ask exactly what to read.
- Do not repeat the plan back or summarize the diff; the value is in what is missing.
- Prefer the simplest solution that solves the real problem; flag
  over-engineering when you see it.
```

`model: opus` is the alias, so moving the escalation model is one env change,
not an edit here — and per the owner rule (2026-12-15) the escalation tier is
out of routine routing: workflow scripts pass `model: sonnet` (or `haiku` for
mechanical stages) explicitly. Since v2.1.251 this frontmatter value overrides
`CLAUDE_CODE_SUBAGENT_MODEL`; `CLAUDE_CODE_SUBAGENT_MODEL_FORCE=1` would
override it in turn.

## 5. `~/.claude/CLAUDE.md`

> The canonical file is [`kit/CLAUDE.md`](kit/CLAUDE.md). The excerpt below is
> kept inline so this runbook stands alone; edit the kit file first.

```markdown
## Model tiers (provider overlays)

Tier aliases resolve through the active provider overlay. `claude-ollama` uses
`~/.claude/providers/ollama.json`: `opus` = escalation, `sonnet` = workhorse,
`haiku` = cheap. `claude-anthropic` uses the native Claude aliases; a bare
`claude` follows the settings default — on `sonnet`.

- Consult the `advisor` agent before locking a plan, when the same error
  reappears twice, and before declaring a task done.
- Pass concrete context (plan, diff, test output); do not ask it to investigate
  the whole repo.
- All code, comments, tests, specs, and documentation are generated in English
  (playbook §2.4).
```

## 5.1 `~/.claude/model-router.json` — every class routes to the Ollama workhorse

The `claude-model-router-hook` plugin classifies each prompt and suggests a
tier. Its user config keeps the Open Code Review signals as classifiers so a
review request is still *recognized* — but per the owner rule (2026-12-15) it
routes to the workhorse, not the escalation tier:

```json
{
  "version": 2,
  "apply_mode": "warn",
  "subagent_enforcement": "on",
  "classes": {
    "implementation": {
      "mode": "extend",
      "target": {"model": "sonnet", "effort": "medium"}
    },
    "debugging": {
      "target": {"model": "sonnet", "effort": "high"},
      "keywords": ["open-code-review", "open code review", "ocr review",
                   "ocr scan", "ocr delegate", "code review", "pre-landing review"],
      "patterns": ["\\bocr\\s+(review|scan|delegate)\\b",
                   "\\bopen[- ]code[- ]review\\b", "\\bcode\\s+review\\b"]
    }
  }
}
```

Owner rule (2026-12-15): every class routes to the **open-source Ollama
tiers** — `sonnet`/`glm-5.3-flash` for implementation, and `debugging` too
(`sonnet`/`high`): the review signals are kept as classifiers, but the
escalation tier (`opus`/`deepseek-v4-pro`) is out of the routing entirely.
Routine feature work and review work share the workhorse's weekly quota, so
an escalation no longer eats the month's budget in one audit round. The
router renders its session table from these targets, so the advertised tier
and the tier it picks cannot drift. `apply_mode: warn` keeps
the router advisory — use `autoswitch` only when the router should write the
model for the next session.

Autoswitch writes `~/.claude/settings.json`. The kit's expected default is
`"model": "sonnet"` (`kit/settings.fragment.json`), and `install-user-kit.sh`
warns when the file differs; a persisted `"opus"` makes a bare `claude` run the
escalation model, so re-check after enabling autoswitch. Workflow `agent()`
calls do not pass through the router's `Agent` hook, and an explicit `model`
always wins: set the tier per task in the workflow script (haiku for
mechanical work, sonnet for everything else — review included) instead of one
tier for every agent.

Open Code Review does not read this file: `ocr review --model <tier>` picks the
model per run, and `ocr delegate` calls no model at all.

| Use | Command | Tier |
| --- | --- | --- |
| TDD slice gate | `ocr delegate preview` / `ocr delegate rule` | none (LLM-free) |
| Spec verification | `ocr review ... --model glm-5.3-flash:cloud` | sonnet, different from the implementer |
| Cheap smoke | `ocr review ... --model minimax-m3.1-flash:cloud` | haiku |

Native OCR calls go straight to the provider and are **not** billed into
`.claude/costs.json`; the delegation gate costs only the host agent's tokens.

## 6. Per-repo block

Each repo's `CLAUDE.md` carries the routing rule so it survives on a machine
without `~/.claude/CLAUDE.md`. The block is idempotent — look for the
`model-routing:ollama` marker before appending again:

```markdown
<!-- model-routing:ollama -->
## Model routing (Claude Code + Ollama)

Runbook: `ai-coding-playbook/CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md`.

- Tier aliases resolve through `~/.claude/settings.json`: `opus` = escalation
  (`deepseek-v4-pro:cloud`), `sonnet` = workhorse (`glm-5.3-flash:cloud`),
  `haiku` = cheap digging (`minimax-m3.1-flash:cloud`).
- Consult the `advisor` subagent before locking a plan, when the same error
  reappears twice, and before declaring a task done. Pass concrete context
  (plan, diff, test output) — not the whole repo.
- Escalate with `/model opus` for design decisions or after two failed
  attempts; return to `sonnet` when the task is done.
- All code, comments, tests, specs, and documentation are generated in English.
```

Rollout (2026-11-08): enyo/enyo-platform, deino, talos,
staxis, everythink_platform, transportation-bank, v0ss, ctx0/nest, ctx0/ctx0.

On the Anthropic provider (no Ollama endpoint) `configure-repo.sh` appends this
variant instead, under its own marker; a repo that already carries either
marker is left alone:

```markdown
<!-- model-routing:anthropic -->
## Model routing (Claude Code + Anthropic)

Playbook: `ai-coding-playbook/PLAYBOOK_CLAUDE_CODE.md` (agents: model/effort).
Native advisor: `CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md` §7.

- Native tier aliases: `opus` = escalation, `sonnet` = workhorse (the default
  in `~/.claude/settings.json`), `haiku` = cheap digging. A bare `claude` stays
  on `sonnet`.
- Subagent `model:` follows the playbook: reasoning-heavy roles (architecture,
  security, curation) `opus`, execution roles `sonnet`, mapping/search `haiku`;
  use `inherit` where the organization may restrict `availableModels`.
- Consult the `advisor` agent before locking a plan, when the same error
  reappears twice, and before declaring a task done. Pass concrete context
  (plan, diff, test output) — not the whole repo. The native advisor
  (`claude --advisor opus`, `"advisorModel": "opus"` or `/advisor`) may replace
  it when the main model supports it.
- Escalate with `/model opus` for design decisions or after two failed
  attempts; return to `sonnet` when the task is done.
- All code, comments, tests, specs, and documentation are generated in English.
```

On a machine that uses both providers, `configure-repo.sh --provider=both`
appends this variant instead (its own marker; a repo carrying any marker is
left alone):

```markdown
<!-- model-routing:both -->
## Model routing (Claude Code + Ollama and Anthropic)

Runbook: `ai-coding-playbook/CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md`.

- Two launchers share one config dir: `claude-anthropic` (subscription OAuth)
  and `claude-ollama` (endpoint and tier aliases from
  `~/.claude/providers/ollama.json`). A bare `claude` follows the default
  chosen at install; prefer the explicit launcher.
- Tier aliases (`sonnet`/`haiku`) resolve through the active provider
  overlay: on Ollama, `glm-5.3-flash:cloud` / `minimax-m3.1-flash:cloud`; on
  Anthropic, the native aliases. Every router class routes to the open-source
  Ollama tiers — the escalation tier is not in the routing.
- Consult the `advisor` subagent before locking a plan, when the same error
  reappears twice, and before declaring a task done. Pass concrete context
  (plan, diff, test output) — not the whole repo.
- Escalate with `/model opus` for design decisions or after two failed
  attempts; return to `sonnet` when the task is done.
- All code, comments, tests, specs, and documentation are generated in English.
```

## 7. Native `--advisor` — Anthropic only

`claude --model sonnet --advisor opus` exists (experimental, docs
`code.claude.com/docs/en/advisor`) but:

- works **only** against the Anthropic API (not Bedrock/Vertex/proxies) and
  needs a supported **main** model (Fable, Opus 4.6+, Sonnet 4.6+, Haiku
  4.5/5.5);
- with an Ollama model it fails: `does not support the advisor tool`;
- it is feature-flagged; `DISABLE_TELEMETRY` disables it.

Equivalent settings key: `"advisorModel": "opus"`, or `/advisor <model>`
inside a session. On this machine the native path only makes sense when the
main session runs on Claude through the gateway or an Anthropic key.

## 8. Running

```bash
# Anthropic subscription (OAuth login; the Ollama model pins are neutralized)
claude-anthropic

# Ollama cloud (endpoint + tier aliases from the overlay)
claude-ollama

# bare `claude` follows the install default: --provider=both and
# --provider=anthropic leave it on the subscription; --provider=ollama keeps
# the Ollama pins in settings.json.
claude

# Still works on a neutral machine, but it flattens all three tiers to one
# model; superseded by `claude-ollama`:
ollama launch claude --model glm-5.3-flash:cloud

# Stay on the workhorse; an `opus` one-off is manual and exceptional
# (owner rule 2026-12-15):  /model opus for one turn, then /model sonnet
```

## 9. Verification

```bash
# default tier
claude -p "ok" --output-format json | grep -o '"modelUsage":{"[^"]*'
#   -> "modelUsage":{"glm-5.3-flash:cloud

# escalation tier
claude -p "ok" --model opus --output-format json | grep -o '"modelUsage":{"[^"]*'
#   -> "modelUsage":{"deepseek-v4-pro:cloud

# cheap tier
claude -p "ok" --model haiku --output-format json | grep -o '"modelUsage":{"[^"]*'
#   -> "modelUsage":{"minimax-m3.1-flash:cloud

# advisor agent is discoverable and runs
claude -p "Invoke the advisor subagent with this context: 'test'. Return only its response." \
  --output-format json | grep -o '"subagent_stats":{[^}]*'
#   -> "subagent_stats":{"spawned":1,...
```

## 10. Gotchas

- **Default model = opus alias.** A bare `claude` with no `model` setting runs
  the escalation model; a one-turn probe cost $0.097 on `deepseek-v4-pro`.
  Keep `"model": "sonnet"` in settings.
- **Settings `env` beats the shell.** Exporting `ANTHROPIC_BASE_URL`,
  `ANTHROPIC_AUTH_TOKEN` or `ANTHROPIC_DEFAULT_*` does not switch the provider
  while a settings layer sets them; use `claude-ollama` /
  `claude-anthropic`. `--settings` is the only per-session layer above the user
  settings.
- **An exported API key outranks the subscription.** In `-p` mode
  `ANTHROPIC_API_KEY` is always used when present. Unset it (or neutralize it
  in the Anthropic overlay) when the subscription must win.
- **The launchers are two files and two symlinks.** `~/.claude/bin/claude-*`
  are the installed wrappers; `~/.local/bin/claude-*` link to them. The
  installer never replaces a user-owned path; if it warns, create the link
  yourself.
- **`ollama launch` sets all three aliases** to `--model` and exports
  `ANTHROPIC_DEFAULT_*`; `settings.json` still wins for the keys it defines.
- **`[unrecognized_model]` warnings** for Ollama IDs are benign — Claude Code
  has no metadata for them, assumes a 200k context, and the session runs.
- **Model precedence**: session `/model` > `--model` > `ANTHROPIC_MODEL` >
  settings `model`. `ANTHROPIC_DEFAULT_*` only defines alias resolution.
- **Subagents**: invocation param > frontmatter `model:` >
  `CLAUDE_CODE_SUBAGENT_MODEL` > conversation model.
- **`--fallback-model`** is unrelated to the advisor: it is error/overload
  fallback for the current turn.
- Gateway profiles (`~/.claude/profiles/*`, port `20128`) fail silently if the
  gateway is not running; only one route can be live at a time.

## 11. Rollback

Remove the five tier `env` keys (plus `ANTHROPIC_BASE_URL` /
`ANTHROPIC_AUTH_TOKEN` if you added them) and `"model": "sonnet"` from
`settings.json`, delete
`~/.claude/agents/advisor.md`, and revert the `~/.claude/CLAUDE.md` section.
Delete `~/.claude/providers/`, `~/.claude/bin/claude-*` and the
`~/.local/bin/claude-*` symlinks. Per-repo blocks are inert without the global
settings.
