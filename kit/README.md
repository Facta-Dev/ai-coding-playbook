# kit/ — canonical user-scope Claude Code files

`kit/` holds the user-scope Claude Code layer (the `~/.claude` layer) as
versioned files. `scripts/claude-kit/install-user-kit.sh` copies it into
`~/.claude` on a machine.

| Path | Ownership |
| --- | --- |
| `CLAUDE.md` | user-owned content, repo-canonical |
| `agents/*.md` | user-owned content, repo-canonical (`advisor`, `kit-curator`, `playbook-reviewer`, `playbook-curator`, `code-scout`, `blueprint-validator`, `stack-researcher`) |
| `skills/*/SKILL.md` | user-owned content, repo-canonical (8 SDD + audit + `recon` + `blueprint`) |
| `templates/*/*.md` | user-owned content, repo-canonical (`sdd/` for the spec flow, `blueprint/` for pre-repo design) |
| `hooks/*` | managed helper scripts copied to `~/.claude/hooks/`; `codegraph_gate.py` is wired as a PreToolUse `Read|Bash` hook by `install-ai-tools.sh` (deny-once with the exact `codegraph node`/`explore` call; fail-open without an index) |
| `rules/*.md` | managed user rules; path-scoped files (e.g. `diagrams.md`, Archify architecture diagrams) activate only on matching paths. `memory-ops.md` stays always-loaded: memory-first protocol backed by the `knowledge-sync` PostToolUse hook in `scripts/hooks/` |
| `settings.fragment.json` | managed — base fragment (default model + deny list), merged into `settings.json` on every machine |
| `providers/ollama.json` | managed — Ollama overlay (tier aliases, endpoint, subagent model), used by `claude-ollama`; also merged into `settings.json` when Ollama is the install default |
| `providers/anthropic.json` | managed — Anthropic overlay, used by `claude-anthropic`: neutralizes the Ollama model pins per session and leaves endpoint/token to the user settings |
| `providers/zai.json` | managed — Z.AI overlay (GLM-5.4/GLM-5.3-Flash tiers, the `api.z.ai/api/anthropic` endpoint, timeouts), used by `claude-zai`; the API key rides the launcher environment, never the file |
| `bin/claude-ollama`, `bin/claude-anthropic`, `bin/claude-zai` | managed — launchers installed into `~/.claude/bin/` and symlinked into `~/.local/bin`; each runs `claude --settings <provider overlay>`; `claude-zai` exports `ANTHROPIC_AUTH_TOKEN` from `ZAI_API_KEY` for the session (the key never lives in settings) |

User-owned = the installer skips an existing destination unless `--force`;
managed = the installer writes it. Overwrites are always backed up.

`kit/` is the single source of truth for the user scope: edit here, then
reinstall — do not hand-edit `~/.claude`. No secrets and no `@`-imports of
playbooks in this directory. `providers/ollama.json` carries the Ollama
endpoint and the fixed literal token `ollama` (not a secret), so
`claude-ollama` reaches Ollama on a fresh machine; the installer merges it
into `settings.json` only when the install passes `--provider=ollama` — the
provider is never auto-detected. `--provider=both` keeps the settings neutral
and installs both launchers. See `CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md` §3 and
§3.1.

`kit/CLAUDE.md` does not import `@RTK.md`: RTK is optional machine tooling.
On a machine that uses it, keep (or add) `@RTK.md` as the first line of
`~/.claude/CLAUDE.md`; the installer skips an existing file unless `--force`.
