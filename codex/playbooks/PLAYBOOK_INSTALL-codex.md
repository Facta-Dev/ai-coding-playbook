---
id: INSTALL
version: 1.1.0
status: active
last_reviewed: 2026-12-27
review_cadence_days: 60
owner: engineering-productivity
depends_on: [CLAUDE_CODE, MASTER]
---

# Provisioning a Codex environment

The [installation guide](../../INSTALL-codex.md) has the exact commands.
Use this playbook to choose a scope and verify it on one or many machines.

## 0. Cost

Rendering, validation and marketplace installation do not require model
requests. Downloads use the configured registries. Indexing consumes local
CPU and disk. A live generation test can consume model quota.

## 1. Prerequisites

Use Git, Bash, Python 3.11+ and Codex CLI. Include `~/.local/bin` in PATH.
Bring an OpenAI login for `codex-openai` or an Ollama service with the
required model for `codex-ollama`. Keep an explicit list of machines and
repositories that may send data to a cloud provider.

## 2. Machine bootstrap

| Scope | Command from the checkout |
| --- | --- |
| Provider commands only | `bash scripts/codex-kit/bootstrap-codex.sh --only launchers` |
| Offline user kit | `bash scripts/codex-kit/bootstrap-codex.sh` |
| Complete installation | `bash scripts/codex-kit/bootstrap-codex.sh --full` |
| Local working-set packs | `bash scripts/codex-kit/bootstrap-codex.sh --plugins --local --dir ../work` |
| MCP and graph tools | `bash scripts/codex-kit/bootstrap-codex.sh --tools` |

Start with `--dry-run`. Re-run with `--check` after installation. Select the
provider each time you open a session. The same kit serves both providers.

## 3. Source checkouts

Clone the target project with Git using your organization's approved source.
For the optional working set use the shared inventory and clone utility.
The utility only handles Git checkouts. Review private repository access
and the selected group before running it.

```bash
bash scripts/claude-kit/clone-repos.sh --group=selected --dir=../work --dry-run
bash scripts/claude-kit/clone-repos.sh --group=selected --dir=../work
```

Some companion packs are in the reference group. See [the inventory](../../install/repos.txt)
before a local installation. The default plugin installer uses marketplace
sources directly and requires no working-set clone.

## 4. Configure a repository

### 4.1 Workflow

```bash
python3 scripts/codex-kit/install-codex.py /path/to/project --stack python
python3 scripts/codex-kit/install-codex.py /path/to/project --stack python --check
```

Use `--stack-only` on both commands when the shared skills come from the user
kit. Keep the project's `AGENTS.md` and document the build and test commands.

### 4.2 Optional indexes

```bash
python3 scripts/codex-kit/install-ai-tools-codex.py --index /path/to/project
python3 scripts/codex-kit/install-ai-tools-codex.py --index /path/to/project --check
```

Validate `codegraph explore` against a symbol you know. Confirm a graph
relationship with `graphify query`. Review the `/mcp` connection state and
enable approved index hooks through `/hooks`.

### 4.3 Additional tooling

Archify and Terrain remain optional. Review tool-specific generated files
before committing them. Keep generated context, usage, caches and indexes
out of the application build.

## 5. Verification

Check the [user and project acceptance criteria](PLAYBOOK_CLAUDE_CODE_PART3-codex.md)
and inspect native discovery in a new session. For each chosen integration
verify the installed ID, provider selection, relevant command, hook trust
and actual result. Retain only redacted diagnostics.

## 6. Model calls

Run `codex-ollama exec` or `codex-openai exec` on a minimal prompt in an
empty test repository. Select read-only mode for a diagnostic. Verify the
provider shown in the output. Review any reported usage separately.

## 7. Troubleshooting

A conflict is intentional protection against overwrites. Compare the
reported paths. Use `--migrate-hooks` for known legacy hooks and
`--upgrade-workflow` for approved kit replacements. A native plugin marked
disabled stays disabled. Inspect `/plugins` and the matching marketplace.

## 8. Rollback

Restore the backed-up files under their original scope, compare subsequent
changes, and retire only the files created by this installation. Keep
unrelated settings, plugin data, credentials and repositories. Review
trust after any change to an executable hook.
