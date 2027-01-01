## Language

Every artifact is English: code, identifiers, comments, docstrings, tests,
specs, commit messages, agent and skill definitions, documentation. Non-English
text appears only in user-facing localization. State this once in each repo's
`CLAUDE.md`. The repo-level `CLAUDE.md` carries the project-specific commands.

## Model tiers (provider overlays)

Tier aliases resolve through the active provider overlay. `claude-ollama` uses
`~/.claude/providers/ollama.json`: `opus` = escalation
(`deepseek-v4-pro:cloud`), `sonnet` = workhorse (`glm-5.3-flash:cloud`),
`haiku` = cheap digging (`minimax-m3.1-flash:cloud`). `claude-anthropic` uses
the native Claude aliases; a bare `claude` follows the settings default. A
bare `claude` must stay on `sonnet`. The router routes every class to the
open-source Ollama tiers — do not escalate to the `opus` tier for routine,
review or debugging work (owner rule 2026-12-15).

- Stay on `sonnet`; the `opus` tier is a manual, exceptional one-off (never
  routing, review or debugging).
- Pass `model` explicitly to subagents: haiku for search and mechanical work,
  sonnet for everything else — architecture and deep review included.

## Delegation and cost

- Consult the `advisor` agent before locking a plan, when the same error
  reappears twice, and before declaring a task done. Pass concrete context
  (plan, diff, test output), never "investigate the repo".
- Check spend with `/cccost` or `/ecc:cost-report` when a session feels heavy;
  the Stop hook keeps the repo's per-model token totals — the primary
  performance signal — in `.claude/costs.json`.
  Prefer one focused session per topic over one long mixed one.

## Memory hygiene

- Auto memory lives in `projects/<project>/memory/`: one fact per file plus one
  `MEMORY.md` index line. Save preferences, constraints, and pointers — not
  code structure or git history.
- Durable lessons go to `~/.claude/lessons/`; kit changes go to
  `~/.claude/proposals/` and need human approval.
- Never store secrets, tokens, or credentials in memory, docs, or settings.

## Changelog

Every change to this repository ships a dated entry in its `CHANGELOG.md` in
the same change, once its work is finished (Keep a Changelog format, newest
first; create the file on the first change). `README.md` links the changelog
and carries a short synthesis of what the latest change did and what it is
for.

## Multi-session etiquette

One topic per session; write shared state into the repo (specs, ADRs, plan
files) instead of relying on transcript memory. Re-read a file before editing
when another session may have touched it.

## Kit governance

- Plugins are namespaced: use `/ecc:*` commands and `ecc:*` agents; never copy
  plugin components into `~/.claude`.
- Kit changes go through the `kit-curator` agent, except one-line edits.
- The control plane (`settings.json`, `hooks/`, permissions, model routing) is
  human-only: propose it, never edit it unprompted.
- Run `python3 ~/.claude/scripts/kit_check.py` after changing agents, skills, or rules.

## Spec-driven development

Non-trivial work follows `spec-new` → `spec-clarify` → `spec-plan` →
`spec-tasks` → `tdd-cycle` → `spec-verify`. Status machine: draft → clarified →
planned → in-progress → verified → closed (or superseded). Specs live in
`specs/<slug>/`; templates resolve from `specs/_templates/`, then
`~/.claude/templates/sdd/`, then the embedded skeleton.

## Never

- Never `git push --force` or `git reset --hard` without explicit approval.
- Never read or print `.env`, `*.pem`, `*.key`, credentials, `~/.ssh`, or
  `~/.aws` contents.
- Never edit settings, hooks, or permissions without being asked.
