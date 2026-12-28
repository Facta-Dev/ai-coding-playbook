#!/usr/bin/env bash
# Install the local kit first. Networked integrations are explicit and repeatable.
set -euo pipefail
script_dir="$(cd "$(dirname "$0")" && pwd)"
export PATH="$HOME/.local/bin:$PATH"
install_flags=()
plugin_flags=()
mode=()
plugins=0
tools=0
prereqs=0
isolated=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --full) prereqs=1; plugins=1; tools=1 ;;
    --prereqs) prereqs=1 ;;
    --plugins) plugins=1 ;;
    --tools) tools=1 ;;
    --local|--dir=*) plugin_flags+=("$1") ;;
    --dir) plugin_flags+=("$1" "${2:?--dir needs a checkout directory}"); shift ;;
    --dest|--dest=*) isolated=1; install_flags+=("$1") ;;
    --dry-run|--check) mode+=("$1"); install_flags+=("$1") ;;
    -h|--help)
      echo "Usage: bootstrap-codex.sh [--full | --prereqs | --tools | --plugins] [--local --dir DIR] [installer options]"
      echo "Default: offline user kit with codex-ollama and codex-openai. --full adds prerequisites, tools and plugins."
      exec python3 "$script_dir/install-codex.py" --help ;;
    *) install_flags+=("$1") ;;
  esac
  shift
done
if (( isolated && (prereqs || plugins || tools) )); then
  echo "--dest isolates kit files. Tools and marketplaces use a real user profile." >&2
  exit 2
fi
if (( !plugins && ${#plugin_flags[@]} )); then
  echo "--local and --dir require --plugins or --full" >&2
  exit 2
fi
if (( prereqs )); then
  bash "$script_dir/install-prereqs-codex.sh" "${mode[@]}"
fi
python3 "$script_dir/install-codex.py" --user "${install_flags[@]}"
if (( tools )); then
  python3 "$script_dir/install-ai-tools-codex.py" "${mode[@]}"
fi
if (( plugins )); then
  python3 "$script_dir/install-plugins-codex.py" "${plugin_flags[@]}" "${mode[@]}"
fi
