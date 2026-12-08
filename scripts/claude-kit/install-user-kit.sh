#!/usr/bin/env bash
#
# install-user-kit.sh — install the canonical user-scope Claude Code kit
# (kit/) into a machine's ~/.claude. PURE BASH: no jq, no node. python3 is
# used only for the settings.json deep merge.
#
# Versioned and non-destructive: the installer records the kit version and a
# per-file hash in <dest>/kit-state.txt. Re-running it updates files you have
# not edited, keeps edited files with a warning, and backs up every overwrite.
# A pre-version install has no record: kit-owned files (agents/, skills/,
# templates/, rules/, hooks/, scripts/) are updated with a backup, while
# CLAUDE.md and model-router.json are kept unless --force is given.
#
# Usage:
#   bash scripts/claude-kit/install-user-kit.sh [--dry-run] [--force]
#        [--no-settings] [--provider=ollama|anthropic] [--dest=DIR]
#     --dry-run      print the actions, change nothing
#     --force        overwrite existing destination files (backed up)
#     --no-settings  do not merge the settings fragments
#     --provider=    which settings env to merge (required unless
#                    --no-settings; never auto-detected):
#                      ollama     merge fragment.json + ollama.json (tier
#                                 aliases, endpoint, subagent model)
#                      anthropic  merge fragment.json only (no env pinning)
#     --dest=DIR     destination root (default: $HOME/.claude)
#
# Both `--flag=value` and `--flag value` are accepted.
#
# Exit 0 = installed (or no-op), exit 1 = fatal (missing kit/, bad JSON).

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
KIT_DIR="$(cd "$SCRIPT_DIR/../../kit" && pwd)"

DEST="${HOME}/.claude"
DRY_RUN=0
FORCE=0
MERGE_SETTINGS=1
PROVIDER=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dry-run)     DRY_RUN=1; shift;;
    --force)       FORCE=1; shift;;
    --no-settings) MERGE_SETTINGS=0; shift;;
    --provider=*)  PROVIDER="${1#--provider=}"; shift;;
    --provider)    PROVIDER="${2:-}"; shift 2;;
    --dest=*)      DEST="${1#--dest=}"; shift;;
    --dest)        DEST="${2:-}"; shift 2;;
    -h|--help)
      sed -n '2,/^$/p' "$0" | sed 's/^# \{0,1\}//'
      exit 0;;
    *) echo "install-user-kit: unknown arg '$1'" >&2; exit 1;;
  esac
done

# The provider decides which env keys are merged into settings.json, and it is
# a decision, not a detection: an Ollama machine gets the tier aliases plus the
# endpoint env; an Anthropic (or gateway) machine gets the base fragment only,
# so its settings carry no endpoint pinning that would break its own traffic.
if [[ "$MERGE_SETTINGS" -eq 1 ]]; then
  case "$PROVIDER" in
    ollama|anthropic) ;;
    "")
      echo "install-user-kit: ERROR — choose --provider=ollama or --provider=anthropic (or pass --no-settings); there is no auto-detection." >&2
      exit 1;;
    auto)
      echo "install-user-kit: ERROR — --provider=auto is not supported; pick ollama or anthropic explicitly." >&2
      exit 1;;
    *) echo "install-user-kit: unknown provider '$PROVIDER' (ollama|anthropic)" >&2; exit 1;;
  esac
  say() { echo "install-user-kit: $*"; }
  say "provider: $PROVIDER"
fi

if [[ ! -d "$KIT_DIR" ]]; then
  echo "install-user-kit: ERROR — kit directory $KIT_DIR not found" >&2
  exit 1
fi

STAMP="$(date -u +%Y%m%d-%H%M%SZ)"
BACKUP_DIR="$DEST/backups/install-$STAMP"
STATE_FILE="$DEST/kit-state.txt"
KIT_VERSION="$(cat "$KIT_DIR/VERSION" 2>/dev/null || true)"
[[ -n "$KIT_VERSION" ]] || KIT_VERSION="unknown"

COPIED=0
UPDATED=0
OVERWRITTEN=0
CURRENT=0
SKIPPED=0
WARNINGS=0

say() { echo "install-user-kit: $*"; }
warn() { echo "install-user-kit: WARN — $*" >&2; WARNINGS=$((WARNINGS + 1)); }

hash_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | cut -d' ' -f1
  else
    cksum "$1" | cut -d' ' -f1
  fi
}

state_hash_for() {
  # state_hash_for <relative path> — the hash recorded at the last install.
  [[ -f "$STATE_FILE" ]] || return 0
  awk -v f="$1" '$2 == f { print $1; exit }' "$STATE_FILE"
}

kit_owned() {
  # Files the kit owns outright; root files are user-editable and protected.
  case "$1" in
    agents/*|skills/*|templates/*|rules/*|hooks/*|scripts/*) return 0;;
    *) return 1;;
  esac
}

NEW_STATE="$(mktemp)"
trap 'rm -f "$NEW_STATE"' EXIT
record_file() {
  # record_file <relative path> <hash>
  printf '%s  %s\n' "$2" "$1" >> "$NEW_STATE"
}

OLD_VERSION="$(sed -n 's/^version=//p' "$STATE_FILE" 2>/dev/null | head -1 || true)"
if [[ -n "$OLD_VERSION" && "$OLD_VERSION" != "$KIT_VERSION" ]]; then
  say "upgrading kit v$OLD_VERSION -> v$KIT_VERSION"
elif [[ -n "$OLD_VERSION" ]]; then
  say "kit v$KIT_VERSION already installed; verifying files"
else
  say "installing kit v$KIT_VERSION (no previous record)"
fi

backup_file() {
  # backup_file <abs source path> <path relative to dest>
  local src="$1" rel="$2"
  if [[ "$DRY_RUN" -eq 1 ]]; then
    say "backup $src -> $BACKUP_DIR/$rel"
    return 0
  fi
  mkdir -p "$BACKUP_DIR/$(dirname "$rel")"
  cp -p "$src" "$BACKUP_DIR/$rel"
  say "backup $src -> $BACKUP_DIR/$rel"
}

update_file() {
  # update_file <src> <dst> <rel> — backup the destination, then copy.
  local src="$1" dst="$2" rel="$3"
  if [[ "$DRY_RUN" -eq 1 ]]; then
    say "update $dst"
    return 0
  fi
  backup_file "$dst" "$rel"
  mkdir -p "$(dirname "$dst")"
  cp -p "$src" "$dst"
  say "update $dst"
}

install_file() {
  # install_file <src> <relative path under dest>
  local src="$1" rel="$2" dst="$DEST/$2"
  if [[ ! -f "$src" ]]; then
    warn "missing source $src"
    return 0
  fi
  local src_hash dst_hash old_hash
  src_hash="$(hash_file "$src")"
  if [[ ! -e "$dst" ]]; then
    if [[ "$DRY_RUN" -eq 1 ]]; then
      say "install $dst"
    else
      mkdir -p "$(dirname "$dst")"
      cp -p "$src" "$dst"
      say "install $dst"
    fi
    record_file "$rel" "$src_hash"
    COPIED=$((COPIED + 1))
    return 0
  fi
  dst_hash="$(hash_file "$dst")"
  if [[ "$dst_hash" == "$src_hash" ]]; then
    say "current $dst"
    record_file "$rel" "$src_hash"
    CURRENT=$((CURRENT + 1))
    return 0
  fi
  if [[ "$FORCE" -eq 0 ]]; then
    old_hash="$(state_hash_for "$rel")"
    if [[ -n "$old_hash" && "$dst_hash" == "$old_hash" ]]; then
      # Unmodified since the recorded install: safe to update.
      update_file "$src" "$dst" "$rel"
      record_file "$rel" "$src_hash"
      UPDATED=$((UPDATED + 1))
      return 0
    fi
    if [[ -z "$old_hash" ]] && kit_owned "$rel"; then
      # Pre-version install: kit-owned files are replaced with a backup.
      update_file "$src" "$dst" "$rel"
      record_file "$rel" "$src_hash"
      UPDATED=$((UPDATED + 1))
      warn "pre-version install: updated $rel (backup kept)"
      return 0
    fi
    say "skip (modified) $dst"
    warn "kept local $rel — pass --force to overwrite (backup taken)"
    [[ -n "$old_hash" ]] && record_file "$rel" "$old_hash"
    SKIPPED=$((SKIPPED + 1))
    return 0
  fi
  backup_file "$dst" "$rel"
  if [[ "$DRY_RUN" -eq 1 ]]; then
    say "overwrite $dst"
  else
    mkdir -p "$(dirname "$dst")"
    cp -p "$src" "$dst"
    say "overwrite $dst"
  fi
  record_file "$rel" "$src_hash"
  OVERWRITTEN=$((OVERWRITTEN + 1))
}

# --- copy the kit files ------------------------------------------------------
install_file "$KIT_DIR/CLAUDE.md" "CLAUDE.md"

for f in "$KIT_DIR"/agents/*.md; do
  [[ -e "$f" ]] || continue
  install_file "$f" "agents/$(basename "$f")"
done

for d in "$KIT_DIR"/skills/*/; do
  [[ -d "$d" ]] || continue
  name="$(basename "$d")"
  install_file "$d/SKILL.md" "skills/$name/SKILL.md"
  # Adapted MIT skills ship their notice beside the skill.
  if [[ -f "$d/CREDITS.md" ]]; then
    install_file "$d/CREDITS.md" "skills/$name/CREDITS.md"
  fi
done

# Every template directory ships into ~/.claude/templates/<dir>/ (sdd,
# blueprint, ...); skills resolve them by directory name.
for f in "$KIT_DIR"/templates/*/*.md; do
  [[ -e "$f" ]] || continue
  template_dir="$(basename "$(dirname "$f")")"
  install_file "$f" "templates/$template_dir/$(basename "$f")"
done

# Always-loaded rules shipped by the kit (e.g. memory-ops: memory-first
# protocol, consulted before grep/read). install_file resolves to
# $TARGET/rules/<name>.md and skips user-owned existing copies.
for f in "$KIT_DIR"/rules/*.md; do
  [[ -e "$f" ]] || continue
  install_file "$f" "rules/$(basename "$f")"
done

# Router config for the claude-model-router-hook plugin: review and OCR
# prompts extend the debugging class (opus/high). Skipped when the machine
# already has one, so a local override survives.
install_file "$KIT_DIR/model-router.json" "model-router.json"

# PreToolUse helpers shipped by the kit: codegraph_gate.py routes source reads
# and symbol greps through the code graph. install-ai-tools.sh wires it into
# settings.json, and only on machines where codegraph is installed.
for f in "$KIT_DIR"/hooks/*; do
  [[ -e "$f" ]] || continue
  install_file "$f" "hooks/$(basename "$f")"
done

# The kit-audit skill and the kit-curator agent invoke this validator by path.
install_file "$SCRIPT_DIR/kit_check.py" "scripts/kit_check.py"

# The blueprint skill runs this structural checker before handing a blueprint
# to a builder.
install_file "$SCRIPT_DIR/blueprint-lint.py" "scripts/blueprint-lint.py"

# --- merge the settings fragments into settings.json --------------------------
if [[ "$MERGE_SETTINGS" -eq 1 ]]; then
  FRAGMENTS=("$KIT_DIR/settings.fragment.json")
  if [[ "$PROVIDER" == "ollama" ]]; then
    FRAGMENTS+=("$KIT_DIR/settings.ollama.json")
  fi
  for fragment in "${FRAGMENTS[@]}"; do
    if [[ ! -f "$fragment" ]]; then
      echo "install-user-kit: ERROR — $fragment not found" >&2
      exit 1
    fi
  done
  if ! command -v python3 >/dev/null 2>&1; then
    echo "install-user-kit: ERROR — python3 is required for the settings merge" >&2
    exit 1
  fi
  TARGET="$DEST/settings.json"
  if [[ "$DRY_RUN" -eq 1 ]]; then
    say "merge ${FRAGMENTS[*]} -> $TARGET"
  else
    mkdir -p "$DEST"
    RENDERED="$(mktemp)"
    python3 - "$TARGET" "$RENDERED" "${FRAGMENTS[@]}" <<'PY'
import json, sys

target_path, out_path, fragment_paths = sys.argv[1], sys.argv[2], sys.argv[3:]

try:
    with open(target_path) as fh:
        target = json.load(fh)
except FileNotFoundError:
    target = {}
except (OSError, ValueError) as exc:
    sys.exit("install-user-kit: ERROR — invalid settings.json: %s" % exc)

if not isinstance(target, dict):
    sys.exit("install-user-kit: ERROR — settings.json is not a JSON object")


def merge(base, frag):
    """Deep merge: existing user values win; deny lists are unioned."""
    for k, v in frag.items():
        if k not in base:
            base[k] = v
        elif isinstance(base[k], dict) and isinstance(v, dict):
            merge(base[k], v)
        elif k == "deny" and isinstance(v, list):
            if not isinstance(base[k], list):
                sys.stderr.write(
                    "install-user-kit: WARN — permissions.deny was not a list; replacing it\n")
                base[k] = []
            for rule in v:
                if rule not in base[k]:
                    base[k].append(rule)


# The last fragment that names a model wins; the base fragment always carries
# it. Existing values win, so a mismatch warns instead of forcing.
expected_model = None
for fragment_path in fragment_paths:
    try:
        with open(fragment_path) as fh:
            fragment = json.load(fh)
    except (OSError, ValueError) as exc:
        sys.exit("install-user-kit: ERROR — invalid fragment JSON in %s: %s"
                 % (fragment_path, exc))
    if "model" in fragment:
        expected_model = fragment["model"]
    merge(target, fragment)

if expected_model is not None and target.get("model") != expected_model:
    sys.stderr.write(
        "install-user-kit: WARN — settings.json model is %r, expected %r; "
        "a bare `claude` runs the escalation model until it is set\n"
        % (target.get("model"), expected_model))

with open(out_path, "w") as fh:
    json.dump(target, fh, indent=2, sort_keys=False)
    fh.write("\n")
PY
    if [[ -f "$TARGET" ]] && cmp -s "$TARGET" "$RENDERED"; then
      say "settings unchanged $TARGET"
      rm -f "$RENDERED"
    else
      if [[ -f "$TARGET" ]]; then
        backup_file "$TARGET" "settings.json"
      fi
      mv "$RENDERED" "$TARGET"
      say "merge ${FRAGMENTS[*]} -> $TARGET"
    fi
    chmod 600 "$TARGET" 2>/dev/null || true
  fi
else
  say "skip settings merge (--no-settings)"
fi

# --- state -------------------------------------------------------------------
# The state file is what makes the next run an update instead of a blind
# overwrite: version + one hash per installed file.
if [[ "$DRY_RUN" -eq 0 ]]; then
  mkdir -p "$DEST"
  {
    printf 'version=%s\n' "$KIT_VERSION"
    printf 'installed_at=%s\n' "$STAMP"
    cat "$NEW_STATE"
  } > "$STATE_FILE.tmp"
  mv "$STATE_FILE.tmp" "$STATE_FILE"
  say "state $STATE_FILE (v$KIT_VERSION)"
fi

# --- summary -----------------------------------------------------------------
say "done — installed=$COPIED updated=$UPDATED forced=$OVERWRITTEN current=$CURRENT skipped=$SKIPPED warnings=$WARNINGS"
exit 0
