# Codex kit scripts

Use [INSTALL-codex.md](../../INSTALL-codex.md) for the complete procedure.
Run these scripts from a checkout containing `kit/` and `scripts/`. Paths
are resolved from the script location. Bash, Git and Python 3.11+ are sufficient
for rendering and the offline test suite. CLI discovery and integrations need
Codex on PATH.

| Entry point | Purpose | Read-only operation |
| --- | --- | --- |
| [bootstrap-codex.sh](bootstrap-codex.sh) | User kit and both commands. `--full` adds tools and plugins | `--dry-run` or `--check` |
| [install-codex.py](install-codex.py) | User files with `--user` or standalone project files with a path | `--dry-run` or `--check` |
| [install-plugins-codex.py](install-plugins-codex.py) | Baseline and skill packs through Codex marketplaces | `--dry-run` prints a clean install. `--check` queries local marketplace inventory |
| [install-ai-tools-codex.py](install-ai-tools-codex.py) | CLI binaries, Graphify skill, CodeGraph and Codebase Memory servers, or `--index PATH` | `--check` tests required tools or indexes |
| [generate-playbooks-codex.py](generate-playbooks-codex.py) | Build the Codex catalog, manifest and derived editions | `--check` compares generated contents and validates local links |
| [verify-codex.py](verify-codex.py) | Real CLI discovery in a scratch profile or current hook status with `--hooks PATH` | Sends no model prompt |
| [test_install-codex.py](test_install-codex.py) | Regression suite with temporary homes, projects and fixtures | Uses local sources only |

## Scope and conflicts

The default bootstrap writes user skills into `~/.agents/skills/`, Codex
assets into `$CODEX_HOME` or `~/.codex/` and launchers into `~/.local/bin`.
`--dest HOME` uses only the supplied home for the default locations. Pass
`--only launchers`, `--only workflow` or `--only hooks` to limit writes.
The installer previews the full plan, rejects path collisions and symbolic
links, and preserves an existing `AGENTS.md`. With `--check`, missing or
conflicting assets cause a nonzero exit. Successful checks return zero.

Use `--migrate-hooks` for known legacy RTK, CodeGraph, knowledge-sync and
cost-sync entries. Review changed commands in `/hooks`. Use
`--upgrade-workflow` only after reviewing the affected skills, roles,
templates and rules. Conflicting files are backed up before replacement.
Retired legacy role files are preserved in the same backup. Neither option
rewrites provider configuration.

## Stack conversion

[workflow-codex.py](workflow-codex.py) reads the shared kit and the selected
stack from this checkout. It preserves skill attribution, translates command
references into Codex skills and renders native TOML with inherited models.
The target directory name supplies the application slug. No application
source code is generated. A stack install includes the `$playbooks` skill,
its routing references and an offline copy of the catalog under `references/`.
The existing Claude project remains available independently.

## Integration boundaries

The [hook adapter](hooks/hook-codex.py) consumes one event on standard input.
RTK's Claude-compatible mode supplies a rewrite. The adapter emits the Codex
protocol only for a changed command. The CodeGraph prompt integration emits
additional context, and per-model usage accounting stores counts only.
The shared [index updater](../hooks/knowledge-sync.sh) refreshes existing
indexes after edits and at turn completion.

Tools reuse the shared binary installer in `--binaries-only` mode. Codex
registrations use `codex mcp add` and `codex plugin add`. Disabled entries are
reported for review. Use `--local --dir DIR` with the plugin installer to
resolve the skill-pack marketplaces from existing working-set clones. The
[shared inventory](../../install/repos.txt) and
[clone utility](../claude-kit/clone-repos.sh) are provider independent.
