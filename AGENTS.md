# ai-coding-playbook — agent instructions

<!-- model-routing:ollama -->
## Codex model routing

See the [provider runbook](CLAUDE_CODE_ROUTING_MODELS_OLLAMA-codex.md).

- Start with `codex-ollama` for the Ollama workhorse or `codex-openai` for
  OpenAI. Bare `codex` uses the user's configuration in `~/.codex/config.toml`.
  The Ollama routing policy maps `sonnet` to `glm-5.3-flash:cloud` and `haiku`
  to `minimax-m3.1-flash:cloud` for mechanical work. Keep automatic routing
  on the workhorse and lighter tier (2026-12-15).
- Consult the `advisor` subagent before locking a plan, when the same error
  reappears twice, and before declaring a task done. Pass concrete context
  (plan, diff, test output) — not the whole repo.
- Stay on `sonnet`: the escalation tier is out of the routing (owner rule
  2026-12-15) — escalate only manually, for a genuinely exceptional one-off.
- Write all artifacts in English, including code, comments, tests, specs,
  instructions and documentation.

## Project commands

- Validate the shared catalog with `python3 scripts/playbook-lint.py`.
- Refresh Codex editions with `python3 scripts/codex-kit/generate-playbooks-codex.py`.
  Use `--check` to detect drift without writing.
- Test the kit with `python3 scripts/codex-kit/test_install-codex.py` and
  check native discovery with `python3 scripts/codex-kit/verify-codex.py`.
- Use the [Codex catalog](codex/README-codex.md) to route project changes.
  Consult CodeGraph for symbols and Graphify for architectural relationships.

## Changelog

Every change to this repository ships a dated entry in
[`CHANGELOG.md`](CHANGELOG.md) in the same change, once its work is finished
(Keep a Changelog format, newest first; each entry carries the kit version).
[`README.md`](README.md) links the changelog and carries a short synthesis of
what the latest change did and what it is for.
