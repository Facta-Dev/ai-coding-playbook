#!/usr/bin/env bash
set -euo pipefail
# A per-run model override keeps bare Codex and the OpenAI launcher independent.
# `-c` is deprecated in codex 0.179.0 help ("prefer a dedicated flag or set the
# key in config.toml"), but no dedicated flag selects a custom model_provider:
# --oss/-m do not resolve through app-server config/read and `-p` profile
# layering aborts `--no-daemon app-server` with exit 1. No deadline is printed.
# Re-probe after upgrades: python3 scripts/codex-kit/verify-codex.py (no model call).
model="${CODEX_OLLAMA_MODEL:-glm-5.3-flash:cloud}"
exec codex -c 'model_provider="ollama"' -c "model=$model" "$@"
