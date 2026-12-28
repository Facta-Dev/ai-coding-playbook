# Audit a Codex installation

1. Run `python3 "${CODEX_HOME:-$HOME/.codex}/scripts/kit_check-codex.py" --json`
   for the user installation. From the playbook checkout run
   `bash scripts/codex-kit/bootstrap-codex.sh --check`.
   For a project run `python3 scripts/codex-kit/install-codex.py <project> --check`
   with the same stack options used during installation.
2. Inspect `codex plugin list --json`, `codex mcp list` and `/hooks`. Report
   enabled, missing, duplicate or untrusted items separately. Compare the names
   of local skills and roles with the enabled plugin inventory.
3. Check that both provider launchers resolve on PATH and that `$recon` can use
   the repository's indexes. Record only versions, counts and failing paths.
4. For each correction write evidence, impact, proposed diff and rollback
   under `~/.codex/proposals/<date>-<slug>.md`. Keep configuration, permissions,
   hook trust, provider selection and plugin caches under operator control.
