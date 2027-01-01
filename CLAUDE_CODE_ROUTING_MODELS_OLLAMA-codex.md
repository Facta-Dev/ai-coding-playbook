# Codex provider commands

Use the same shell pattern as the Claude kit. The entry points select the
provider for one process and pass through the working directory, arguments
and exit status. No launcher changes the login, approval mode or default
configuration of a subsequent session.

| Claude Code CLI | Codex CLI | Model selection in Codex |
| --- | --- | --- |
| `claude-ollama` | `codex-ollama` | `CODEX_OLLAMA_MODEL` or `glm-5.3-flash:cloud` |
| `claude-anthropic` | `codex-openai` | `CODEX_OPENAI_MODEL` or the configured Codex model |

## Install and check

```bash
bash scripts/codex-kit/bootstrap-codex.sh --only launchers
bash scripts/codex-kit/bootstrap-codex.sh --only launchers --check
python3 scripts/codex-kit/verify-codex.py
```

The executable sources are [ollama-codex.sh](kit/codex/bin/ollama-codex.sh)
and [openai-codex.sh](kit/codex/bin/openai-codex.sh). The installer puts
`codex-ollama` and `codex-openai` in `~/.local/bin` by default. Add this
directory to PATH. A bare `codex` continues to use your own configuration.

## Ollama

Start the Ollama service and verify that `ollama list` contains your chosen
model. The workhorse uses the cloud tag and needs an authenticated Ollama
service. Use a local model supported by your installation to keep generation
on the machine. Test one short prompt in an empty directory before using
repository context. A model can answer text and still lack tool support.

```bash
ollama list
codex-ollama exec --ephemeral "Reply with OLLAMA_OK only. Do not use tools."
CODEX_OLLAMA_MODEL=minimax-m3.1-flash:cloud codex-ollama
```

## OpenAI

```bash
codex-openai login status
codex-openai exec --ephemeral "Reply with OPENAI_OK only. Do not use tools."
```

Use `codex-openai login` for an unauthenticated profile. A global Ollama
model pin can also affect the OpenAI launcher. Set `CODEX_OPENAI_MODEL` to
an OpenAI model available to the account in that case. Never store keys in
launcher scripts, project instructions or Git.

## Model policy

The local workhorse corresponds to the team's `sonnet` role. Use the lighter
tier for explicitly selected search or mechanical tasks when available.
Keep escalation manual. Codex role definitions inherit the session model.
Claude provider aliases and Claude's routing plugin do not define native
Codex models. Confirm the active provider and model in the session status.

The wrappers use per-run configuration overrides supported by the tested CLI.
Re-run the discovery check after upgrades. See [Codex advanced configuration](https://learn.chatgpt.com/docs/config-file/config-advanced)
and [the complete installation guide](INSTALL-codex.md).
