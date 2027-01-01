#!/usr/bin/env bash
# Apply the project workflow and optionally create or check both graph indexes.
set -euo pipefail
script_dir="$(cd "$(dirname "$0")" && pwd)"
if [[ $# -eq 0 || "$1" == --help || "$1" == -h ]]; then
  echo "Usage: configure-repo-codex.sh PROJECT [--index] [project installer options]"
  exec python3 "$script_dir/install-codex.py" --help
fi
project="$1"
[[ "$project" != -* ]] || { echo "Pass the project directory first." >&2; exit 2; }
shift
index=0
mode=()
flags=()
for arg in "$@"; do
  case "$arg" in
    --index) index=1 ;;
    --dry-run|--check) mode+=("$arg"); flags+=("$arg") ;;
    --user|--dest|--dest=*) echo "Use bootstrap-codex.sh for user installs." >&2; exit 2 ;;
    *) flags+=("$arg") ;;
  esac
done
python3 "$script_dir/install-codex.py" "$project" "${flags[@]}"
if (( index )); then
  python3 "$script_dir/install-ai-tools-codex.py" --index "$project" "${mode[@]}"
fi
