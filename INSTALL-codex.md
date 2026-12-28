# Install the Codex CLI kit

Run the commands below from the root of this checkout. Use Linux, macOS or WSL
with Bash, Git and Python 3.11+. Start with the [Codex CLI](https://developers.openai.com/codex/cli/)
on PATH. The two commands use the same Codex installation and your existing
configuration. The kit works independently of the Claude Code CLI.

## 1. Install the two commands

If you use npm and need the CLI, run `npm install -g @openai/codex` first.
Include the installation directory in your shell's PATH.

```bash
export PATH="$HOME/.local/bin:$PATH"
bash scripts/codex-kit/bootstrap-codex.sh --only launchers
command -v codex-ollama codex-openai codex-zai
codex-ollama --version
codex-openai --version
```

Use `--bin-dir /path/on/PATH` to choose a different directory. Persist the
PATH change in your shell profile if needed.

| Start a session | Provider | Setup |
| --- | --- | --- |
| `codex-ollama` | Ollama | Start your Ollama service. Check `ollama list`. The default model is `glm-5.3-flash:cloud` |
| `codex-openai` | OpenAI | Check `codex-openai login status`. If required run `codex-openai login` and select an available model |
| `codex-zai` | Z.AI GLM Coding Plan | Export `ZAI_API_KEY` in your shell profile. The default model is `glm-5.4` (override with `CODEX_ZAI_MODEL`) |

The Ollama default is a **cloud model**. It requires Ollama cloud access.
For a local model, set `CODEX_OLLAMA_MODEL` to a locally installed,
tool-capable model. For OpenAI, use `CODEX_OPENAI_MODEL` to select a model
when a global model pin is unsuitable. See the [provider runbook](CLAUDE_CODE_ROUTING_MODELS_OLLAMA-codex.md).

## 2. Install the shared user kit

The default bootstrap is offline. It installs both launchers, ten skills,
seven agents, reference rules and user hooks. It preserves existing
`AGENTS.md` files and leaves provider configuration and login data alone.

```bash
bash scripts/codex-kit/bootstrap-codex.sh --dry-run
bash scripts/codex-kit/bootstrap-codex.sh
bash scripts/codex-kit/bootstrap-codex.sh --check
```

For a previous manual conversion, preview the paths to be replaced. Only
use the two migration options for the changes you intend to accept.

```bash
bash scripts/codex-kit/bootstrap-codex.sh --migrate-hooks --upgrade-workflow --dry-run
bash scripts/codex-kit/bootstrap-codex.sh --migrate-hooks --upgrade-workflow
```

`--migrate-hooks` replaces recognized legacy commands, preserving other
handlers. `--upgrade-workflow` replaces conflicting kit skills, rules and roles
and retires older unsuffixed role files. The installer prints the timestamped
backup directory under `$CODEX_HOME/backups/` (default `~/.codex/backups/`).
A modified launcher or hook script is a conflict. Compare it with the source
and move it aside before installing a replacement. The installer refuses
redirected targets.

To isolate a test, use `--dest /path/to/temporary-home`. This places
`.local/bin`, `.agents` and `.codex` under that home. It cannot be combined
with marketplace or tool registration. `--only workflow` and `--only hooks`
can be selected separately or repeated alongside `--only launchers`.

## 3. Add tools and plugins

Preview the complete setup. Use `--full` when this machine needs both the
CLI tools and the marketplace packages. Networked installs may need GitHub
access, Node/npm, pipx, curl, GitHub CLI or the platform package manager.

```bash
bash scripts/codex-kit/bootstrap-codex.sh --full --dry-run
bash scripts/codex-kit/bootstrap-codex.sh --full
bash scripts/codex-kit/bootstrap-codex.sh --full --check
```

With existing working-set clones, use the following alternative.

```bash
bash scripts/codex-kit/bootstrap-codex.sh --full --local --dir ../work
```

`--local` uses the working-set clones for skill packs. Missing baseline
marketplaces still use their upstream repositories. To provision the clones
first, see [the installation playbook](codex/playbooks/PLAYBOOK_INSTALL-codex.md).
Select individual components when a full installation is unnecessary.

```bash
python3 scripts/codex-kit/install-plugins-codex.py --only base
python3 scripts/codex-kit/install-plugins-codex.py --only beautiful-go,beautiful-react --local --dir ../work
python3 scripts/codex-kit/install-ai-tools-codex.py
python3 scripts/codex-kit/install-ai-tools-codex.py --index /path/to/project
```

The tool installer shares binary installation recipes with the existing kit.
It registers missing CodeGraph and Codebase Memory MCP servers through Codex
and installs the Graphify skill if absent. Review existing server definitions
in `/mcp`. The project index command is opt-in. It can be run again to refresh
the indexes. Review ignore rules for private or generated content first.

## 4. Set up a repository

Existing `AGENTS.md` and Claude files stay in place. For a project already
using the user kit, install the selected stack's native additions.

```bash
python3 scripts/codex-kit/install-codex.py /path/to/project --stack golang --stack-only --dry-run
python3 scripts/codex-kit/install-codex.py /path/to/project --stack golang --stack-only
python3 scripts/codex-kit/install-codex.py /path/to/project --stack golang --stack-only --check
codex-ollama -C /path/to/project
codex-openai -C /path/to/project
```

For a standalone, shareable installation, omit `--stack-only`. Omit both
stack options for the ten shared workflows only. See `--help` for all sixteen
templates. The installer renders Codex assets and leaves application
scaffolding to the project. Check stack-specific commands against the target.
A project install does not modify the user installation.

## 5. Verify and activate

```bash
python3 scripts/codex-kit/test_install-codex.py
python3 scripts/codex-kit/verify-codex.py
python3 scripts/codex-kit/verify-codex.py --hooks /path/to/project
```

The second command starts a temporary Codex app server with opposite provider
defaults and checks provider selection, skill discovery and hook registration.
It sends no model prompt. The last command checks **your actual profile**.
Open `/hooks`, review the source of each `modified` or `untrusted` command and
approve only those you want to run. Repeat the check in a fresh session.
Installation never grants trust. See the [Codex hook reference](https://developers.openai.com/codex/hooks/).

Open `/skills` and try `$recon` for a code question. Use `$playbooks` on a
stack install. Open `/plugins` and `/mcp` to inspect optional integrations.
For the complete workflow use the [Codex catalog](codex/README-codex.md).

## 6. Recover a previous setup

Review the paths printed at installation. Compare the backup with the current
files. Restore user configuration files relative to `CODEX_HOME`, and entries
under the backup's `.agents/` relative to your home directory. Move newly
created files aside when reverting, including any `-codex.toml` role that
would duplicate a restored role. Keep subsequent local edits. Reopen Codex
and review hook trust. Use `codex plugin remove ID@MARKET` or
`codex mcp remove NAME` only for registrations you deliberately want to undo.
