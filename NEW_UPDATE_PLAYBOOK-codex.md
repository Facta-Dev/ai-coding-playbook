# Maintaining the Codex edition

Start with the changed source and its entry in [manifest.json](manifest.json).
Use [the Codex catalog](codex/README-codex.md) to find the corresponding
edition. Stable IDs let two teams use the same requirement and section number
in either CLI.

## Add or change a playbook

1. Update the shared playbook, metadata, dependencies, catalog and scoped
   routing. Follow [the shared maintenance procedure](NEW_UPDATE_PLAYBOOK.md).
2. Keep the native operational guides listed in `AUTHORED` in
   [the generator](scripts/codex-kit/generate-playbooks-codex.py) under manual
   review. They cover setup, the CLI lifecycle and review boundaries. Match
   the source ID and version when revising one of these guides.
3. For generated editions, change the shared technical requirement or its
   explicit conversion in the generator. Keep product examples, historical
   claims and third-party attributions accurate.
4. Run the commands below. Check for broken links, missing catalog entries,
   changes to executable instructions and unsupported provider assumptions.

```bash
python3 scripts/playbook-lint.py
python3 scripts/claude-kit/generate-playbook-rules.py --check
bash scripts/claude-kit/check-playbook-copies.sh
python3 scripts/codex-kit/generate-playbooks-codex.py
python3 scripts/codex-kit/generate-playbooks-codex.py --check
python3 scripts/codex-kit/test_install-codex.py
```

## Add a stack or plugin

Use the shared stack map and the shared marketplace tables. Confirm the
marketplace and published plugin ID independently of the repository name.
Test `--local` against a disposable installation before changing a user
profile. Run `python3 scripts/codex-kit/verify-codex.py` after any discovery
change. Verify both providers and preserve the user's existing instructions.

## Release

Record checks and outstanding risks in the spec. Update the
[verification register](verify-register-codex.md), [changelog](CHANGELOG.md)
and [README](README.md). Include generated changes in the same release.
