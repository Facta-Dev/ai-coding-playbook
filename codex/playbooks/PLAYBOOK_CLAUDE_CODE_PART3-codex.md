---
id: CLAUDE_CODE_PART3
version: 1.1.0
status: active
last_reviewed: 2026-12-27
review_cadence_days: 60
owner: engineering-productivity
depends_on: [CLAUDE_CODE]
---

# Operating and verifying the Codex kit

[Kit structure](PLAYBOOK_CLAUDE_CODE-codex.md) · [Workflow](PLAYBOOK_CLAUDE_CODE_PART2-codex.md)

## 15. Continuous integration

Run the installer tests in temporary directories with Python 3.11 or newer.
They cover launchers, workflow rendering, conflict handling, hooks and stack
metadata. Check generated files and links after editing a playbook. Keep
marketplace credentials and live model calls outside offline CI.

```bash
python3 scripts/codex-kit/test_install-codex.py
python3 scripts/codex-kit/generate-playbooks-codex.py --check
python3 scripts/claude-kit/blueprint-lint.py --self-test
python3 scripts/playbook-lint.py
```

## 16. Operating cadence

At session start, check the project commands, active worktree and latest task
evidence. Before implementation, route changed paths to their playbooks. After
a change, run focused checks and inspect the diff. At a handoff, record exact
commands, results, known limitations and the next unverified criterion.

## 17. Adoption

Start with the two launchers and an isolated standalone project. Add the
shared user workflows, project stack skills and graph indexes. Enable MCP and
plugin integrations once each is verified. Review hook trust separately.
Share a project install through version control when other developers need
the same workflows without a user bootstrap.

## 18. Troubleshooting

| Symptom | Check | Recovery |
| --- | --- | --- |
| Command missing | `command -v codex-ollama codex-openai` | Put the installer's bin directory on PATH |
| Model unavailable | `ollama list` or `codex-openai login status` | Select an available model or authenticate with the chosen provider |
| Skill missing | `/skills`, installed scope and frontmatter | Run the installer with `--check` using the original options |
| Hook failed | Event, source, status and command in `/hooks` | Resolve path and protocol errors, then review trust |
| Stale graph | `codegraph status . --strict` and `graphify-out/graph.json` | Refresh explicitly after checking for an active writer |
| Plugin disabled | `codex plugin list --marketplace NAME --json` | Review the setting with the operator |
| Duplicate role | User and project TOML names | Use `--stack-only` with user workflows or migrate the older kit with backup |

## 19. Acceptance

- Both launchers select the intended provider and preserve prompt arguments.
- User guidance and existing project commands survive a repeat install.
- The ten shared skills and seven roles have valid definitions. The chosen
  stack contributes the same workflows and roles as its template.
- An isolated Codex probe can discover the installed skills and hooks.
- The operator has reviewed the actual commands that should run. Check
  unresolved plugin trust independently of installation status.
- A small change produces a verifiable test result, an updated index where
  enabled and a token record when the provider reports usage.

## 20. Installation and recovery

Follow [INSTALL-codex.md](../../INSTALL-codex.md). Keep the preview, the
backup directory printed by the installer and the verification output.
Restore individual files from the backup after comparing local edits. Review
hook trust after restoring commands. Check the project in a fresh session.

## 21. Adding a runnable stack

### 21.1 Shared sources

Register the stack in the shared generator's `KITS` map. Include project
instructions, build and test commands, scoped rules, skills with descriptions
and unique role names. Preserve the licenses and credits of imported workflows.

### 21.2 Native files

Test a disposable install with `--stack NAME`. Inspect the emitted skill
frontmatter, explicit-only invocation policies, role instructions and routing
map. Verify that command names are usable as skills.

### 21.3 Evidence

Run a preview, an install, a repeat run and `--check`. Query the stack's core
symbol through CodeGraph and one module relationship through Graphify. Record
missing optional integrations separately from required failures.

### 21.4 Keeping copies aligned

Maintain the technical requirements in the shared playbook. Run the generator
to refresh Codex editions, their links and the manifest. Maintain native
operating instructions in the authored Codex playbooks. Run
`bash scripts/claude-kit/check-playbook-copies.sh` for the shared stack copies
and the Codex generator's `--check` for the Codex catalog.

## Appendix A. Reference templates

Use the SDD templates in the relevant skill's `assets/` directory. The
blueprint skill includes both its templates and an offline Python linter.

## Appendix B. Example

A route change starts with the URL, backend, security and test contracts.
Record the request, response and authorization behavior in the spec. Test
a successful request and an unauthorized one. Check generated client impact
and cite the actual test output in verification.

## Appendix C. Plugin packs

Use `python3 scripts/codex-kit/install-plugins-codex.py --dry-run` to see the
marketplace names and plugin IDs. Prefer a single selected pack when working
on a narrow stack. Use `--check` to detect disabled or missing entries.
