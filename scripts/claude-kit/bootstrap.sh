#!/usr/bin/env bash
#
# bootstrap.sh — pick the install path for this machine and run it.
#
# Decision tree:
#
#   PRECONDITIONS: git, python3 >= 3.9, claude >= 2.1.x (gh optional; needed
#   only to clone private repositories)
#        |
#   OS?
#        |- Linux / macOS / WSL2  -> continue
#        |- native Windows        -> stop: install WSL2 and re-run inside it
#        |
#   PROVIDER? (explicit --provider; there is never an auto-detection)
#        |- --provider=ollama      -> OLLAMA path
#        |    settings env: tier aliases (opus/sonnet/haiku -> Ollama cloud
#        |    models), endpoint + the fixed literal token `ollama`, cheap
#        |    subagent routing. Verify with the probes in section 9 of
#        |    CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md.
#        |- --provider=anthropic   -> ANTHROPIC path (Anthropic login or gateway)
#        |    settings env: none (no endpoint pinning); the `model: sonnet`
#        |    default still applies; native `--advisor` available (runbook §7)
#        |
#   SCOPE?
#        |- prereqs         install-prereqs.sh (git, curl, python3, node/npm, claude)
#        |- user kit        install-user-kit.sh [--provider=...]
#        |- kit check       kit_check.py (0 errors required)
#        |- baseline plugins install-plugins.sh (README §2 set)
#        |- working set     clone-repos.sh --group=<group>
#        |- skill packs     install-skill-packs.sh
#        |- cost tracker    install-cost-tracker.sh (files + statusLine/hooks)
#        |- ai tools        install-ai-tools.sh (rtk, graphify, understand-anything,
#        |                   codegraph, claudectx, codebase-memory)
#        |- self-config     configure-repo.sh <playbook checkout> (idempotent)
#        '- afterwards      per-repo configure of your projects, probes
#
# The provider branch only changes which settings env is merged; everything
# downstream is identical shell work (zero model tokens).
#
# Usage:
#   bash scripts/claude-kit/bootstrap.sh --provider=ollama|anthropic [other flags]
#        [--group=selected|core|tools|reference|all]
#        [--dir=DIR] [--dry-run]
#     --provider=   required: ollama or anthropic (no auto-detection)
#     --group=      clone-repos group (default: selected)
#     --dir=        working-set root (default: ~/work)
#     --dry-run     print the plan, run nothing
#
# Exit 0 = all steps ran (or printed) clean; exit 1 = precondition missing or
# a step failed.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
KIT_DIR="$(cd "$SCRIPT_DIR/../../kit" && pwd)"
PLAYBOOK_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

PROVIDER=""
GROUP="selected"
DIR="$HOME/work"
DRY_RUN=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --provider=*) PROVIDER="${1#--provider=}"; shift;;
    --provider)   PROVIDER="${2:-}"; shift 2;;
    --group=*)    GROUP="${1#--group=}"; shift;;
    --group)      GROUP="${2:-}"; shift 2;;
    --dir=*)      DIR="${1#--dir=}"; shift;;
    --dir)        DIR="${2:-}"; shift 2;;
    --dry-run)    DRY_RUN=1; shift;;
    -h|--help)    sed -n '2,/^$/p' "$0" | sed 's/^# \{0,1\}//'; exit 0;;
    *) echo "bootstrap: unknown arg '$1'" >&2; exit 1;;
  esac
done

# The provider is a decision, not a detection: the two paths write different
# settings env (Ollama tier aliases + endpoint vs. base fragment only), so a
# machine must say which one it is before anything is installed.
case "$PROVIDER" in
  ollama|anthropic) ;;
  "")
    echo "bootstrap: ERROR — choose --provider=ollama or --provider=anthropic explicitly; there is no auto-detection." >&2
    exit 1;;
  auto)
    echo "bootstrap: ERROR — --provider=auto is not supported; pick ollama or anthropic explicitly." >&2
    exit 1;;
  *)
    echo "bootstrap: ERROR — unknown provider '$PROVIDER' (ollama|anthropic)" >&2
    exit 1;;
esac

say() { echo "bootstrap: $*"; }

run() {
  # run <cmd...> — execute one install step, or print it on --dry-run.
  local cmd="$1"; shift
  if [[ "$DRY_RUN" -eq 1 ]]; then
    echo "+ $cmd $*"
  else
    say "step: $cmd $*"
    bash "$cmd" "$@"   # kit scripts are bash entry points; keeps quoting simple
  fi
}

# --- 1. OS ---------------------------------------------------------------------
OS_NAME="$(uname -s)"
case "$OS_NAME" in
  Linux)
    OS="Linux"
    if grep -qi microsoft /proc/version 2>/dev/null; then
      OS="Linux (WSL2)"
    fi
    ;;
  Darwin)
    OS="macOS"
    ;;
  MINGW*|MSYS*|CYGWIN*)
    echo "bootstrap: native Windows detected — the kit scripts and hooks are first-class on POSIX shells."
    echo "bootstrap: install WSL2, then re-run inside it:  wsl -e bash $SCRIPT_DIR/bootstrap.sh"
    exit 1
    ;;
  *)
    echo "bootstrap: unsupported OS '$OS_NAME' — Linux, macOS or WSL2 required." >&2
    exit 1
    ;;
esac
say "os: $OS"

# --- 2. prerequisites: install what is missing, then verify ----------------------
DRYFLAG=""
if [[ "$DRY_RUN" -eq 1 ]]; then
  DRYFLAG="--dry-run"
fi

run "$SCRIPT_DIR/install-prereqs.sh" $DRYFLAG
if [[ "$DRY_RUN" -eq 0 ]]; then
  for tool in git python3 claude; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      echo "bootstrap: prerequisite still missing after install-prereqs.sh: $tool" >&2
      exit 1
    fi
  done
fi
say "prereqs: git $(command -v git >/dev/null && git --version | awk '{print $3}' || echo '?'), python3 $(command -v python3 >/dev/null && python3 --version | awk '{print $2}' || echo '?'), claude $(command -v claude >/dev/null && claude --version 2>/dev/null | awk '{print $1}' || echo '?')"

# --- 3. provider branch (validated above; nothing is probed) --------------------
PROVIDER_FINAL="$PROVIDER"
case "$PROVIDER_FINAL" in
  ollama)    say "provider: ollama (tier env + endpoint will be merged)";;
  anthropic) say "provider: anthropic (base settings only, no endpoint pinning)";;
esac

# --- 4. the install chain ----------------------------------------------------------
KIT_CHECK="$SCRIPT_DIR/kit_check.py"

run "$SCRIPT_DIR/install-user-kit.sh" --provider="$PROVIDER_FINAL" $DRYFLAG
if [[ "$DRY_RUN" -eq 0 ]]; then
  say "kit check:"
  set +e
  python3 "$KIT_CHECK"
  KC=$?
  set -e
  if [[ "$KC" -ge 2 ]]; then
    echo "bootstrap: kit_check.py exited $KC (configuration errors) — fix them and re-run." >&2
    exit 1
  fi
fi
run "$SCRIPT_DIR/install-plugins.sh" $DRYFLAG
run "$SCRIPT_DIR/clone-repos.sh" --group="$GROUP" --dir="$DIR" $DRYFLAG
run "$SCRIPT_DIR/install-skill-packs.sh" --dir="$DIR" $DRYFLAG
run "$SCRIPT_DIR/install-cost-tracker.sh" --dir="$DIR" $DRYFLAG
run "$SCRIPT_DIR/install-ai-tools.sh" $DRYFLAG
run "$SCRIPT_DIR/configure-repo.sh" "$PLAYBOOK_ROOT" --provider="$PROVIDER_FINAL" $DRYFLAG

# --- 4.5 wire every cloned working-set repo --------------------------------------
# The rules are not optional extras: every repo that uses the playbook gets the
# same wiring (memory-ops rule + knowledge-sync/rtk hooks + kit files). Product
# repos resolve their language kit; skill packs get the generic wiring.
declare -A KIT_MAP=(
  [beautiful-python]=python [beautiful-rust]=rust [beautiful-go]=golang
  [beautiful-nodejs]=nodejs [beautiful-j2ee]=java
  [beautiful-electron]=desktop-electron [beautiful-extension]=extension
  [beautiful-qt]=desktop [beautiful-react-native]=frontend-mobile
  [beautiful-android]=mobile-android [beautiful-ios]=mobile-ios
  [beautiful-react]=frontend [beautiful-cli]=cli
)
for repopath in "$DIR"/*/; do
  repo="${repopath%/}"
  [[ -d "$repo/.git" ]] || continue
  base="$(basename "$repo")"
  kitarg=""
  [[ -n "${KIT_MAP[$base]:-}" ]] && kitarg="--kit=${KIT_MAP[$base]}"
  run "$SCRIPT_DIR/configure-repo.sh" "$repo" $kitarg --provider="$PROVIDER_FINAL" $DRYFLAG
done

# --- 5. next steps (not automated: per-repo judgment) ------------------------------
say ""
say "done — path taken: $OS -> $PROVIDER_FINAL -> user kit + kit_check + baseline plugins + clone($GROUP) + skill packs + cost tracker + ai tools + playbook self-config"
say "next steps (manual or per-repo):"
echo "  1. wire repos:    bash $SCRIPT_DIR/configure-repo.sh ~/work/<repo> --kit=<golang|nodejs|python|rust|java|extension|desktop|desktop-electron|frontend-mobile|mobile-android|mobile-ios|frontend|cli>"
echo "  2. verify:        python3 $SCRIPT_DIR/kit_check.py; claude -p probes per the routing runbook §9"
echo "  3. in-session:    /context and /doctor"
