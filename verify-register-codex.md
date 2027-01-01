# Codex compatibility checks

The tested CLI is `codex-cli 0.179.0`. Repeat these checks on upgrades.
The [shared register](verify-register.md) tracks platform-specific claims.

| Capability | Evidence and reference | Owner | Next review |
| --- | --- | --- | --- |
| Per-process providers | `verify-codex.py` and a short prompt per launcher. [Advanced configuration](https://learn.chatgpt.com/docs/config-file/config-advanced) | Engineering productivity | 2027-01-26 |
| Skills and explicit invocation | Check user and project discovery with `skills/list` and `/skills`. [Skills](https://learn.chatgpt.com/docs/build-skills) | Engineering productivity | 2027-01-26 |
| Native TOML roles | Check the seven role names in a clean session. [Subagents](https://learn.chatgpt.com/docs/agent-configuration/subagents) | Engineering productivity | 2027-01-26 |
| Hook protocol and review | `verify-codex.py --hooks .` plus synthetic command, context and token events. [Hooks](https://developers.openai.com/codex/hooks/) | Operator | 2027-01-26 |
| Marketplaces and plugins | `install-plugins-codex.py --check`. [CLI reference](https://learn.chatgpt.com/docs/developer-commands?surface=cli) | Engineering productivity | 2027-01-26 |
| Graph tooling | `install-ai-tools-codex.py --check`, then a real symbol and graph query in the project | Repository owner | 2027-01-26 |

Trust is local to an installation. A passing catalog or discovery check does
not assert that an operator has approved a hook or exercised every external
integration.
