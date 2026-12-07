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
| `settings.ollama.json` | managed — Ollama-only fragment (tier aliases, endpoint, subagent model), merged when Ollama is the provider |

User-owned = the installer skips an existing destination unless `--force`;
managed = the installer writes it. Overwrites are always backed up.

`kit/` is the single source of truth for the user scope: edit here, then
reinstall — do not hand-edit `~/.claude`. No secrets and no `@`-imports of
playbooks in this directory. `settings.ollama.json` carries the Ollama
endpoint and the fixed literal token `ollama` (not a secret), so a bare
`claude` reaches Ollama on a fresh machine; the installer merges it only when
the install passes `--provider=ollama` — the provider is never auto-detected. See
`CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md` §3.

`kit/CLAUDE.md` does not import `@RTK.md`: RTK is optional machine tooling.
On a machine that uses it, keep (or add) `@RTK.md` as the first line of
`~/.claude/CLAUDE.md`; the installer skips an existing file unless `--force`.
