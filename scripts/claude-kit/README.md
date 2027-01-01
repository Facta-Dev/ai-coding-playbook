# scripts/claude-kit — the install layer

Shell-only, zero model tokens. Run with `bash`; no dependencies beyond git,
python3 and the standard shell. Every script takes `--flag=value` or `--flag value`.

| Script | Flags | Exit |
| --- | --- | --- |
| `bootstrap.sh` | `--provider=ollama\|anthropic\|both` (required), `--group=`, `--dir=DIR`, `--dry-run` | 0 ok, 1 precondition missing or a step failed |
| `install-prereqs.sh` | `--dry-run` | 0 every required tool present/installed, 1 one is still missing |
| `install-user-kit.sh` | `--dry-run`, `--force`, `--no-settings`, `--provider=ollama\|anthropic\|both` (required unless `--no-settings`), `--dest=DIR`, `--bin-dir=DIR`, `--self-test`; records `kit/VERSION` and per-file hashes in `<dest>/kit-state.txt` so a re-run updates unedited files, keeps edited ones, and backs up every overwrite; installs both provider overlays and the `claude-ollama` / `claude-anthropic` launchers | 0 ok, 1 error |
| `install-plugins.sh` | `--only=LIST`, `--dry-run` | 0 installed/skipped, 1 an install failed |
| `clone-repos.sh` | `--group=selected\|core\|tools\|reference\|all` (default `selected`), `--dir=DIR`, `--depth=N`, `--dry-run` | 0 cloned/skipped, 1 a clone failed |
| `install-skill-packs.sh` | `--dir=DIR`, `--local`, `--remote`, `--only=NAME[,NAME]`, `--dry-run`, `--self-test` | 0 installed/skipped, 1 an install failed |
| `install-cost-tracker.sh` | `--dir=DIR`, `--settings-only`, `--no-settings`, `--dry-run` | 0 installed/skipped, 1 install or settings merge failed |
| `install-ai-tools.sh` | `--only=rtk,graphify,understand-anything,codegraph,claudectx,codebase-memory,knowledge-sync,cost-sync,ocr`, `--dry-run`; installs the codegraph gate hook when codegraph is present | 0 installed/verified, 1 install or merge failed |
| `configure-repo.sh` | `<repo-path>`, `--provider=ollama\|anthropic\|both` (required), `--check`, `--dry-run`; `--kit` is rejected (stack kits are templates: copy + `rename.sh`, never install) | 0 ok, 1 drift or error |
| `kit_check.py` | `--root=DIR`, `--json`, `--self-test` | 0 clean, 1 warnings, 2 errors |
| `blueprint-lint.py` | `PATH` (blueprint file or bundle), `--json`, `--self-test` | 0 clean, 1 warnings, 2 errors |
| `check-playbook-copies.sh` | `--self-test` | 0 all copies mirror the root, 1 drift/missing/extra copy |
| `generate-playbook-rules.py` | `--check` | 0 rules current, 1 drift |
| `pin-actions.py` | `--check`, `--root=DIR` | 0 every action pinned, 1 mutable ref |
| `dedupe_plugins.py` | `--root=DIR`, `--backup-dir=DIR`, `--apply`, `--restore`, `--rebuild-manifest` | 0 always; failures are reported in the output |

## The contract

- **Never delete.** No script removes a file it did not create.
- **Never overwrite a user-owned file.** An existing destination is skipped,
  not replaced; `--force` applies only to installer-owned files.
- **Back up before writing.** A changed `settings.json` is copied to
  `~/.claude/backups/install-<UTC timestamp>/` (user scope) or
  `.claude/backups/configure-<YYYY-MM-DD>/` (repo scope).
- **Idempotent.** A second run reports "skipped" and changes nothing.
- **No `@-imports`.** `CLAUDE.md` links the playbooks by path or URL.
- **Plugins are registered, never copied.** `install-skill-packs.sh` adds each
  marketplace and installs its plugins through `claude plugin`; nothing lands
  in `~/.claude/skills/`.

See [PLAYBOOK_INSTALL.md](../../PLAYBOOK_INSTALL.md) for the full bootstrap.
