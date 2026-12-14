---
id: claude-kit-0001
title: Dual-provider launcher (Claude subscription + Ollama)
slice: claude-kit
status: planned
owner: engineering-productivity
links: { issue: "", adr: [], controls: [] }
---
# Dual-provider launcher (Claude subscription + Ollama)

## Context and problem

Users may hold both a Claude subscription (OAuth) and an Ollama cloud plan.
The kit currently couples the provider to the machine: `install-user-kit.sh
--provider=ollama` merges the Ollama endpoint, the fixed bearer token, the tier
aliases and the subagent model into the single `~/.claude/settings.json`;
`--provider=anthropic` merges the base fragment only. Switching provider means
re-running the installer or hand-editing settings.

Shell aliases and `ollama launch claude` cannot switch the provider because a
settings `env` block is written into the process environment and overrides the
shell value. Verified on Claude Code 2.1.341: exporting
`ANTHROPIC_DEFAULT_SONNET_MODEL` or `ANTHROPIC_BASE_URL` was ignored, while a
`--settings` overlay changed both the alias and the transport. The docs place
`--settings` above user settings and below managed settings, and treat an
empty string in a higher layer as unset for provider selection.

Authentication precedence makes the coupling sharper: `ANTHROPIC_AUTH_TOKEN`
(Bearer) outranks the subscription OAuth login. A leftover `ollama` token in
the user settings would be sent to the Anthropic API and fail.

## Goals / Non-goals

**Goals**

- G1: two entry commands, `claude-anthropic` and `claude-ollama`, each running
  Claude Code with its provider's endpoint, credentials and tier aliases, while
  sharing one config directory (kit, agents, memory, history, plugins, login).
- G2: keep `--provider=ollama|anthropic` working as today; add `both`.
- G3: migrate legacy provider env out of the user settings when the install
  makes the global layer provider-neutral.

**Non-goals**

- Two configuration directories (`CLAUDE_CONFIG_DIR`). It stays the documented
  alternative for isolated kits/accounts, not the shipped default.
- Per-provider agents, skills, hooks, MCP servers or plugins. The kit remains
  provider-agnostic.
- Managed settings or organization policy.
- Provider auto-detection. The choice stays explicit.
- Native Windows wrappers; the installer is POSIX (WSL2 included).

## Users and scenarios

- **Dual subscriber**: has a Claude Pro/Max login and an Ollama plan. Runs
  `claude-anthropic` for subscription work and `claude-ollama` for cheap
  tiers, with the same skills and memory in both.
- **Ollama-only user (existing install)**: keeps `--provider=ollama`; a bare
  `claude` still resolves the Ollama tiers.
- **Anthropic-only user**: bare `claude` uses the subscription; the Ollama
  wrapper is present but harmless if Ollama is not running.

## Requirements

- FR-001: `install-user-kit.sh` accepts `--provider=ollama|anthropic|both`;
  `both` leaves the provider env out of `settings.json`.
- FR-002: the kit ships two overlays, `kit/providers/ollama.json` (endpoint,
  fixed token `ollama`, tier aliases, subagent model, compact window,
  `model: sonnet`) and `kit/providers/anthropic.json` (the Ollama-specific
  model keys set to `""` plus `model: sonnet`). Endpoint and token are
  migration-only: the Anthropic overlay does not override them, so a
  hand-configured gateway in the user settings keeps working.
- FR-003: every install puts both overlays under `<dest>/providers/`.
- FR-004: every install puts the wrappers `claude-ollama` and `claude-anthropic`
  under `<dest>/bin/` and symlinks them into `--bin-dir` (default
  `~/.local/bin`); an existing non-kit path is never overwritten.
- FR-005: each wrapper runs `claude --settings
  "${CLAUDE_CONFIG_DIR:-$HOME/.claude}/providers/<provider>.json" "$@"`.
- FR-006: `--provider=ollama` keeps today's pins in `settings.json`;
  `--provider=anthropic` and `--provider=both` leave it neutral.
- FR-007: during an `anthropic|both` merge, provider env keys whose value is
  identical to the Ollama overlay's value are removed from the user settings
  after a backup; every other key is preserved.
- FR-008: `--no-settings` installs overlays and wrappers but leaves
  `settings.json` untouched.
- FR-009: `--dry-run` reports every new action and writes nothing.
- FR-010: docs describe the two commands and the overlays: routing runbook
  (§2, §3, §6, §8, §10, §11), `PLAYBOOK_INSTALL.md`, `README.md`,
  `scripts/claude-kit/README.md`, `kit/CLAUDE.md`, `CHANGELOG.md`; the
  per-repo routing blocks resolve tiers through the active provider overlay.
- FR-011: `install-user-kit.sh --self-test` exercises the matrix in a temporary
  destination and exits non-zero on any failed assertion.
- FR-012: `bootstrap.sh` accepts `both` and passes it to both installers;
  `configure-repo.sh` accepts `both` and writes a
  `<!-- model-routing:both -->` block.

## Acceptance criteria

- AC-001 (FR-001): `install-user-kit.sh --provider=both --dest=D --bin-dir=B`
  exits 0; `D/settings.json` has none of the seven provider env keys and keeps
  `model: sonnet` and the permissions deny list.
- AC-002 (FR-002, FR-003): `D/providers/ollama.json` and
  `D/providers/anthropic.json` parse as JSON; the Ollama one carries
  `http://127.0.0.1:11434` and the three tier aliases; the Anthropic one sets
  the three tier aliases and the subagent model to `""` and does not name an
  endpoint or token.
- AC-003 (FR-004, FR-005): `D/bin/claude-{ollama,anthropic}` exist and are
  executable, contain `--settings` and the matching overlay path, and the
  symlinks in `B` resolve to them.
- AC-004 (FR-006): `--provider=ollama` writes the pins into `settings.json`;
  `--provider=anthropic` does not.
- AC-005 (FR-007): a seeded legacy `settings.json` (provider pins plus a
  user-owned key) loses only the pin keys after `--provider=both`; the user key
  survives and the backup holds the original values.
- AC-006 (FR-008): `--no-settings` leaves `settings.json` byte-identical while
  installing overlays and wrappers.
- AC-007 (FR-009): `--dry-run` creates no destination file.
- AC-008 (FR-011): `--self-test` exits 0 with one PASS line per criterion.
- AC-009 (FR-010): every listed doc names the two commands and no doc still
  points at `kit/settings.ollama.json`; `kit_check.py --self-test` and
  `check-playbook-copies.sh --self-test` stay green.
- AC-010 (NFR idempotency): a second identical install changes no installed
  file (settings, overlays, wrappers) and reports them as current.
- AC-011 (FR-012): `bootstrap.sh --provider=both --dry-run` plans both
  installers with `both`; `configure-repo.sh <repo> --provider=both` writes the
  `both` marker.

## Security, privacy and compliance

- The only credential is the fixed literal token `ollama` accepted by the
  local proxy; it is not a secret. No other token is written.
- The migration removes only values identical to the shipped Ollama overlay;
  it never removes a user-modified endpoint. Every changed `settings.json` is
  backed up first.
- Wrappers preserve argument quoting (`"$@"`) and never evaluate user input.
- The Anthropic overlay cannot override managed settings; organization policy
  (for example `allowedProviders`) still wins.
- An exported `ANTHROPIC_API_KEY` outranks the subscription by design; the
  overlays do not neutralize it. This is documented, not silently changed.

## Interfaces

- CLI: `install-user-kit.sh --provider=ollama|anthropic|both`,
  `--bin-dir=DIR`, `--self-test`; `bootstrap.sh --provider=...`;
  `configure-repo.sh --provider=ollama|anthropic|both`.
- Files: `<dest>/providers/{ollama,anthropic}.json`,
  `<dest>/bin/claude-{ollama,anthropic}`, `<bin-dir>/claude-{ollama,anthropic}`.
- Commands: `claude-anthropic [args...]`, `claude-ollama [args...]`.

## Open questions

(none — decisions recorded in clarify.md)
