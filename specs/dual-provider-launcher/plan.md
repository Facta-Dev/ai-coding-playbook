---
id: claude-kit-0001
status: draft
---
# Plan — dual-provider launcher

## Architecture per layer

### Domain

The provider is a **session property**, not a machine property:

- `providers/ollama.json` — endpoint, fixed bearer token, tier aliases,
  subagent model, compact window, default model.
- `providers/anthropic.json` — the Ollama-specific model keys as `""` (unset
  for provider selection) plus the default model. Endpoint and token are left
  alone here: the migration removes the exact Ollama values from the user
  settings, so a hand-configured gateway keeps its endpoint and token.
- The base `settings.json` — provider-neutral: permissions, hooks, kit env,
  `model: sonnet`.

Invariant: a provider overlay contains only `env` and `model`. Anything shared
(permissions, hooks, plugins) stays in the base layer so the two sessions cannot
drift.

### Application

`install-user-kit.sh` owns the matrix:

| `--provider` | settings.json | overlays | wrappers | migration removal |
|---|---|---|---|---|
| `ollama` | base + Ollama pins | both | both | no |
| `anthropic` | base only | both | both | yes |
| `both` | base only | both | both | yes |

Removal is exact-match: for every `env` entry in the Ollama overlay, drop the
user-settings entry only when the value is identical. The Python merge receives
the overlay path and applies removal before merging the base fragment.

`bootstrap.sh` forwards `both`; `configure-repo.sh` accepts it and writes the
`<!-- model-routing:both -->` block extracted from the runbook.

### Adapters

- Wrapper scripts `kit/bin/claude-ollama` and `kit/bin/claude-anthropic`:
  three lines each, `exec claude --settings
  "${CLAUDE_CONFIG_DIR:-$HOME/.claude}/providers/<p>.json" "$@"`.
- Symlinks in `--bin-dir` (default `~/.local/bin`). Existing non-kit paths are
  reported and left alone; the installer never deletes or overwrites a
  user-owned bin entry.

## Ports and adapters

No new port: the installer's existing `install_file` (hash, backup, skip
modified) is the adapter for overlays and wrappers. Symlink creation is a new
small function with the same no-overwrite contract.

## Data model and migrations (expand/contract)

Expand: ship the overlays and wrappers alongside the current settings merge.
Contract: when the user re-runs with `anthropic|both`, the provider pins leave
`settings.json` (exact-match removal, backup first). No file format change; the
state file gains `providers/*` and `bin/*` hashes through the existing
`install_file` path.

## Contract changes and compatibility

- CLI: `--provider` gains `both`; `--bin-dir` and `--self-test` are new.
- Existing `--provider=ollama` behavior is unchanged (pins in settings).
- Existing `--provider=anthropic` behavior gains the exact-match removal, which
  is the intended migration and is backed up.
- `kit/settings.ollama.json` moves to `kit/providers/ollama.json`; all
  references update. No compatibility copy (the old path was installer-internal).
- The repo routing block gains a `both` variant; existing markers are still
  treated as configured.

## Test strategy matrix

| AC | Level | Test path |
|---|---|---|
| AC-001 | integration (temp dest) | `scripts/claude-kit/install-user-kit.sh --self-test` |
| AC-002 | integration | same |
| AC-003 | integration | same |
| AC-004 | integration | same |
| AC-005 | integration (seeded legacy settings) | same |
| AC-006 | integration | same |
| AC-007 | integration | same |
| AC-008 | integration (the self-test itself) | same |
| AC-009 | static | `kit_check.py --self-test`, `check-playbook-copies.sh --self-test`, `grep` for stale paths |
| AC-010 | integration | same self-test |
| AC-011 | integration | same self-test (dry-run bootstrap) plus `configure-repo.sh --dry-run` |

CI: add `bash scripts/claude-kit/install-user-kit.sh --self-test` to
`.github/workflows/ci.yml` next to the existing self-tests.

## Rollout and feature flags

No flag: the new mode is opt-in through `--provider=both`. The installer is
versioned (`kit/VERSION` 1.11.0) so re-runs update unedited files and keep
edited ones. Rollback: `--provider=ollama` re-adds the pins; the backup
directory restores the previous `settings.json`.

## Risks and mitigations

| Risk | Mitigation |
|---|---|
| Upstream changes `--settings` env precedence | The mechanism is documented with the version (2.1.341); the self-test validates wiring, and the runbook records the probe command to re-verify behavior. |
| Migration removes a hand-edited endpoint | Exact-value removal only; backup before every write; changelog names the behavior. |
| `~/.local/bin` missing from PATH | Installer warns with the direct path to the wrapper. |
| User already has a file at a bin path | Never overwritten; warning names the conflict and the manual symlink command. |
| `CLAUDE_CONFIG_DIR` set but install uses the default dest | Wrappers resolve the env var at run time; help text says to install with `--dest` matching the env var. |
| Bash 3.2 (macOS) | No associative arrays, no `${var,,}`; `bash -n` in CI. |
| Ollama down hangs the wrapper | Documented; no silent fallback to the subscription (a wrong-provider answer is worse than an error). |

## Constitution check

- [x] Architecture — one config dir, layered settings; reuses the installer's
  file contract. No parallel install path.
- [x] Security — no new secrets; fixed literal token only; exact-match
  migration; backups; wrappers quote arguments.
- [x] Testing — every AC maps to an integration assertion in `--self-test`;
  CI runs it; docs checks stay in the static job.
