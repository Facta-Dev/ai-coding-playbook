#!/usr/bin/env bash
# Use the shared platform bootstrap with the native Codex package.
set -euo pipefail
script_dir="$(cd "$(dirname "$0")" && pwd)"
case "${1:-}" in
  --check)
    for tool in git curl python3 node npm codex; do
      command -v "$tool" >/dev/null || { echo "Missing $tool" >&2; exit 1; }
    done
    python3 -c 'import sys; sys.exit(0 if sys.version_info >= (3, 11) else "Python 3.11+ required")'
    codex --version
    ;;
  -h|--help) echo "Usage: install-prereqs-codex.sh [--dry-run | --check]" ;;
  ""|--dry-run) exec bash "$script_dir/../claude-kit/install-prereqs.sh" --codex "$@" ;;
  *) echo "Unknown prerequisite option: $1" >&2; exit 2 ;;
esac
