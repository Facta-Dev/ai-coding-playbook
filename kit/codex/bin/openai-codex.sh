#!/usr/bin/env bash
set -euo pipefail
# `-c` stays as of codex 0.179.0: deprecated in help ("prefer a dedicated flag
# or set the key in config.toml"), but no per-run form resolves model_provider
# without it (--oss/-m do not surface in config/read; `-p` breaks app-server).
# Re-probe after upgrades: python3 scripts/codex-kit/verify-codex.py (no model call).
options=(-c 'model_provider="openai"')
if [[ -n "${CODEX_OPENAI_MODEL:-}" ]]; then
  options+=(-c "model=$CODEX_OPENAI_MODEL")
fi
exec codex "${options[@]}" "$@"
