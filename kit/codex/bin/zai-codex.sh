#!/usr/bin/env bash
set -euo pipefail
# Codex on the Z.AI GLM Coding Plan (OpenAI Responses protocol:
# https://api.z.ai/api/v1). The key never lives in any config file: codex
# resolves it through env_key=ZAI_API_KEY — export ZAI_API_KEY="..." in
# ~/.zshrc first. Installed by scripts/codex-kit/install-codex.py; edit the
# kit source. Re-probe after upgrades: python3 scripts/codex-kit/verify-codex.py
: "${ZAI_API_KEY:?export ZAI_API_KEY=\"<your z.ai key>\" in ~/.zshrc first}"
options=(
  -c 'model_provider="zai"'
  -c 'model_providers.zai.name="Z.AI GLM Coding Plan"'
  -c 'model_providers.zai.base_url="https://api.z.ai/api/v1"'
  -c 'model_providers.zai.env_key="ZAI_API_KEY"'
  -c 'model_providers.zai.wire_api="responses"'
)
model="${CODEX_ZAI_MODEL:-glm-5.4}"
options+=(-c "model=$model")
exec codex "${options[@]}" "$@"
