# Codex playbook workflow

Write code, comments, tests, specifications and documentation in English.
Keep project commands and conventions in the repository's `AGENTS.md`.

- Start with `$recon` for multi-file questions. Use CodeGraph for definitions
  and call paths, Graphify for cross-module relationships and direct inspection
  for missing coverage. Read the applicable stack playbooks on demand.
- For feature work run `$spec-new`, `$spec-clarify`, `$spec-plan`, `$spec-tasks`,
  `$tdd-cycle` and `$spec-verify`. Store decisions and evidence in `specs/<slug>/`.
  Use `$blueprint` for a complete design or architecture audit.
- Consult `advisor` before finalizing a plan, after a repeated error and
  before declaring completion. Supply the decision, relevant diff and tests.
- Use `codex-ollama` for the Ollama workhorse and `codex-openai` for OpenAI.
  Agents inherit the active session model. Keep escalation manual.
- Read the installed `.codex/rules/memory-ops-codex.md` for index maintenance
  and `.codex/rules/diagrams-codex.md` when documenting architecture.
- Keep plugin assets in their marketplace. Propose changes to hooks,
  providers and permissions for human review. Keep credentials private.
