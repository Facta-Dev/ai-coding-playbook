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
#        [--no-settings] [--provider=ollama|anthropic|both] [--dest=DIR]
#        [--bin-dir=DIR] [--self-test]
#     --dry-run      print the actions, change nothing
#     --force        overwrite existing destination files (backed up)
#     --no-settings  do not merge the settings fragments
#     --provider=    which settings env to merge (required unless
#                    --no-settings; never auto-detected):
#                      ollama     merge fragment.json + providers/ollama.json
#                                 (tier aliases, endpoint, subagent model)
#                      anthropic  merge fragment.json only; remove any Ollama
#                                 pins a previous install wrote
#                      both       anthropic behaviour, and both provider
#                                 overlays + both launcher commands are always
#                                 installed (bare `claude` stays on Anthropic)
#     --dest=DIR     destination root (default: $HOME/.claude)
#     --bin-dir=DIR  where the claude-* launcher symlinks go
#                    (default: $HOME/.local/bin)
#     --self-test    run the install matrix in a temporary directory and exit;
#                    no file outside the temporary directory is touched
#
# Both `--flag=value` and `--flag value` are accepted.
#
# Exit 0 = installed (or no-op), exit 1 = fatal (missing kit/, bad JSON).

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
KIT_DIR="$(cd "$SCRIPT_DIR/../../kit" && pwd)"

DEST="${HOME}/.claude"
BIN_DIR="${HOME}/.local/bin"
DRY_RUN=0
FORCE=0
MERGE_SETTINGS=1
PROVIDER=""
SELF_TEST=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dry-run)     DRY_RUN=1; shift;;
    --force)       FORCE=1; shift;;
    --no-settings) MERGE_SETTINGS=0; shift;;
    --provider=*)  PROVIDER="${1#--provider=}"; shift;;
    --provider)    PROVIDER="${2:-}"; shift 2;;
    --dest=*)      DEST="${1#--dest=}"; shift;;
    --dest)        DEST="${2:-}"; shift 2;;
    --bin-dir=*)   BIN_DIR="${1#--bin-dir=}"; shift;;
    --bin-dir)     BIN_DIR="${2:-}"; shift 2;;
    --self-test)   SELF_TEST=1; shift;;
    -h|--help)
      sed -n '2,/^$/p' "$0" | sed 's/^# \{0,1\}//'
      exit 0;;
    *) echo "install-user-kit: unknown arg '$1'" >&2; exit 1;;
  esac
done

# Symlink targets must be absolute; relative --dest values resolve from $PWD.
abs_path() {
  case "$1" in
    /*) printf '%s' "$1";;
    *)  printf '%s/%s' "$PWD" "$1";;
  esac
}
DEST="$(abs_path "$DEST")"
BIN_DIR="$(abs_path "$BIN_DIR")"

# --- self-test -----------------------------------------------------------------
# Exercises the install matrix in a temporary destination. Every assertion runs
# against the real code path: each scenario re-invokes this script as a child.
if [[ "$SELF_TEST" -eq 1 ]]; then
  if [[ "${KIT_SELF_TEST_CHILD:-0}" == "1" ]]; then
    echo "install-user-kit: --self-test cannot nest" >&2
    exit 1
  fi
  SELF="$0"
  case "$SELF" in /*) ;; *) SELF="$PWD/$SELF";; esac

  TMP="$(mktemp -d)"
  trap 'rm -rf "$TMP"' EXIT
  mkdir -p "$TMP/home"

  PASS=0
  FAIL=0
  pass() { PASS=$((PASS + 1)); printf 'PASS %s\n' "$*"; }
  fail() { FAIL=$((FAIL + 1)); printf 'FAIL %s\n' "$*" >&2; }
  check() {
    # check <AC> <description> <command...>
    local ac="$1" desc="$2"
    shift 2
    if "$@" >/dev/null 2>&1; then
      pass "$ac $desc"
    else
      fail "$ac $desc"
    fi
  }
  child() {
    # child <dest> <bin-dir> <provider> [flags...]
    local dest="$1" bin="$2" provider="$3"
    shift 3
    env HOME="$TMP/home" KIT_SELF_TEST_CHILD=1 bash "$SELF" \
      --dest="$dest" --bin-dir="$bin" --provider="$provider" "$@"
  }
  json_ok() {
    # json_ok <file> <python expression over d>
    python3 - "$1" "$2" <<'PY'
import json, sys
path, expr = sys.argv[1], sys.argv[2]
with open(path) as fh:
    d = json.load(fh)
sys.exit(0 if eval(expr, {"d": d}) else 1)
PY
  }
  link_ok() {
    [ -L "$1" ] && [ "$(readlink "$1")" = "$2" ]
  }
  not_created() { [ ! -e "$1" ]; }
  test_hash() {
    # Portable across Linux (sha256sum), macOS (shasum) and a bare fallback.
    if command -v sha256sum >/dev/null 2>&1; then sha256sum "$@"
    elif command -v shasum >/dev/null 2>&1; then shasum -a 256 "$@"
    else cksum "$@"; fi
  }

  # --- A. fresh dual install ---------------------------------------------------
  A="$TMP/a"
  ABIN="$TMP/a-bin"
  if child "$A" "$ABIN" both >"$TMP/a.log" 2>&1; then
    pass "AC-001 install --provider=both exits 0"
  else
    fail "AC-001 install --provider=both exits 0"
    sed 's/^/  | /' "$TMP/a.log"
  fi
  PROBE_KEYS='("ANTHROPIC_BASE_URL","ANTHROPIC_AUTH_TOKEN","ANTHROPIC_DEFAULT_OPUS_MODEL","ANTHROPIC_DEFAULT_SONNET_MODEL","ANTHROPIC_DEFAULT_HAIKU_MODEL","CLAUDE_CODE_SUBAGENT_MODEL","CLAUDE_CODE_AUTO_COMPACT_WINDOW")'
  check AC-001 "settings.json has no provider env" \
    json_ok "$A/settings.json" "not any(k in d.get('env', {}) for k in $PROBE_KEYS)"
  check AC-001 "settings.json keeps model=sonnet" \
    json_ok "$A/settings.json" "d.get('model') == 'sonnet'"
  check AC-001 "settings.json keeps permissions.deny" \
    json_ok "$A/settings.json" "isinstance(d.get('permissions', {}).get('deny'), list) and len(d['permissions']['deny']) > 0"
  check AC-002 "ollama overlay endpoint" \
    json_ok "$A/providers/ollama.json" "d['env']['ANTHROPIC_BASE_URL'] == 'http://127.0.0.1:11434'"
  check AC-002 "ollama overlay tier aliases" \
    json_ok "$A/providers/ollama.json" "all(d['env'].get(k) for k in ('ANTHROPIC_DEFAULT_OPUS_MODEL','ANTHROPIC_DEFAULT_SONNET_MODEL','ANTHROPIC_DEFAULT_HAIKU_MODEL'))"
  check AC-002 "anthropic overlay neutralizes model keys" \
    json_ok "$A/providers/anthropic.json" "all(d['env'].get(k) == '' for k in ('ANTHROPIC_DEFAULT_OPUS_MODEL','ANTHROPIC_DEFAULT_SONNET_MODEL','ANTHROPIC_DEFAULT_HAIKU_MODEL','CLAUDE_CODE_SUBAGENT_MODEL'))"
  check AC-002 "anthropic overlay leaves endpoint/token to the migration" \
    json_ok "$A/providers/anthropic.json" "'ANTHROPIC_BASE_URL' not in d['env'] and 'ANTHROPIC_AUTH_TOKEN' not in d['env']"
  check AC-003 "wrapper claude-ollama exists and is executable" \
    test -x "$A/bin/claude-ollama"
  check AC-003 "wrapper claude-anthropic exists and is executable" \
    test -x "$A/bin/claude-anthropic"
  check AC-003 "ollama wrapper passes --settings" \
    grep -q -- '--settings' "$A/bin/claude-ollama"
  check AC-003 "ollama wrapper names its overlay" \
    grep -q 'providers/ollama.json' "$A/bin/claude-ollama"
  check AC-003 "anthropic wrapper names its overlay" \
    grep -q 'providers/anthropic.json' "$A/bin/claude-anthropic"
  check AC-003 "bin symlink claude-ollama points at dest" \
    link_ok "$ABIN/claude-ollama" "$A/bin/claude-ollama"
  check AC-003 "bin symlink claude-anthropic points at dest" \
    link_ok "$ABIN/claude-anthropic" "$A/bin/claude-anthropic"

  run_child() {
    # run_child <AC> <dest> <bin> <provider> [flags...] — assert exit 0
    local ac="$1" dest="$2" bin="$3" provider="$4" log
    shift 4
    log="$TMP/$(basename "$dest").log"
    if child "$dest" "$bin" "$provider" "$@" >"$log" 2>&1; then
      pass "$ac install $provider $* exits 0"
    else
      fail "$ac install $provider $* exits 0"
      sed 's/^/  | /' "$log"
    fi
  }

  # --- B. legacy Ollama pins migrate out ---------------------------------------
  B="$TMP/b"
  mkdir -p "$B"
  cat >"$B/settings.json" <<'JSON'
{
  "model": "sonnet",
  "theme": "dark",
  "env": {
    "ANTHROPIC_BASE_URL": "http://127.0.0.1:11434",
    "ANTHROPIC_AUTH_TOKEN": "ollama",
    "ANTHROPIC_DEFAULT_OPUS_MODEL": "deepseek-v4-pro:cloud",
    "ANTHROPIC_DEFAULT_SONNET_MODEL": "glm-5.3-flash:cloud",
    "ANTHROPIC_DEFAULT_HAIKU_MODEL": "minimax-m3.1-flash:cloud",
    "CLAUDE_CODE_SUBAGENT_MODEL": "minimax-m3.1-flash:cloud",
    "CLAUDE_CODE_AUTO_COMPACT_WINDOW": "1000000",
    "KEEP_ME": "1"
  }
}
JSON
  run_child AC-005 "$B" "$TMP/b-bin" both
  check AC-005 "migration removes the Ollama pins" \
    json_ok "$B/settings.json" "not any(k in d.get('env', {}) for k in $PROBE_KEYS)"
  check AC-005 "migration keeps a user-owned env key" \
    json_ok "$B/settings.json" "d['env'].get('KEEP_ME') == '1'"
  check AC-005 "migration keeps a user-owned setting" \
    json_ok "$B/settings.json" "d.get('theme') == 'dark'"
  check AC-005 "backup holds the original pins" \
    grep -q 'http://127.0.0.1:11434' "$B"/backups/install-*/settings.json

  # --- B2. a hand-configured gateway survives migration -----------------------
  B2="$TMP/b2"
  mkdir -p "$B2"
  cat >"$B2/settings.json" <<'JSON'
{"env": {"ANTHROPIC_BASE_URL": "https://gateway.example/v1", "ANTHROPIC_AUTH_TOKEN": "corp"}}
JSON
  run_child AC-005 "$B2" "$TMP/b2-bin" anthropic
  check AC-005 "custom gateway endpoint survives" \
    json_ok "$B2/settings.json" "d['env'].get('ANTHROPIC_BASE_URL') == 'https://gateway.example/v1'"
  check AC-005 "custom gateway token survives" \
    json_ok "$B2/settings.json" "d['env'].get('ANTHROPIC_AUTH_TOKEN') == 'corp'"

  # --- C. ollama mode keeps today's behaviour ---------------------------------
  C="$TMP/c"
  run_child AC-004 "$C" "$TMP/c-bin" ollama
  check AC-004 "ollama mode pins the endpoint" \
    json_ok "$C/settings.json" "d['env'].get('ANTHROPIC_BASE_URL') == 'http://127.0.0.1:11434'"
  check AC-004 "ollama mode pins the tier aliases" \
    json_ok "$C/settings.json" "d['env'].get('ANTHROPIC_DEFAULT_SONNET_MODEL') == 'glm-5.3-flash:cloud'"

  # --- D. --no-settings leaves settings.json untouched ------------------------
  D="$TMP/d"
  mkdir -p "$D"
  printf '%s\n' '{"model":"opus","env":{"KEEP":"1"}}' >"$D/settings.json"
  cp "$D/settings.json" "$D/original.json"
  run_child AC-006 "$D" "$TMP/d-bin" both --no-settings
  check AC-006 "settings.json is byte-identical" cmp -s "$D/settings.json" "$D/original.json"
  check AC-006 "overlays are still installed" test -f "$D/providers/ollama.json"
  check AC-006 "wrappers are still installed" test -x "$D/bin/claude-ollama"

  # --- E. --dry-run writes nothing --------------------------------------------
  E="$TMP/e"
  run_child AC-007 "$E" "$TMP/e-bin" both --dry-run
  check AC-007 "dry-run creates no dest" not_created "$E"
  check AC-007 "dry-run creates no bin dir" not_created "$TMP/e-bin"

  # --- F. idempotent re-run ----------------------------------------------------
  F="$TMP/f"
  FBIN="$TMP/f-bin"
  run_child AC-010 "$F" "$FBIN" both
  F_HASH="$(test_hash "$F/settings.json" "$F/providers/ollama.json" "$F/bin/claude-ollama")"
  run_child AC-010 "$F" "$FBIN" both
  F_HASH2="$(test_hash "$F/settings.json" "$F/providers/ollama.json" "$F/bin/claude-ollama")"
  check AC-010 "installed files are unchanged" test "$F_HASH" = "$F_HASH2"
  check AC-010 "second run reports the overlays current" \
    grep -q "current $F/providers/ollama.json" "$TMP/f.log"
  check AC-010 "second run updates nothing" \
    grep -q 'updated=0 forced=0' "$TMP/f.log"

  # --- G. bootstrap/configure wiring (repo checkout only) --------------------
  if [[ -f "$SCRIPT_DIR/bootstrap.sh" && -f "$SCRIPT_DIR/configure-repo.sh" ]]; then
    G="$TMP/g"
    if bash "$SCRIPT_DIR/bootstrap.sh" --provider=both --dry-run --dir="$G/work" \
      >"$TMP/g-bootstrap.log" 2>&1; then
      pass "AC-011 bootstrap dry-run accepts both"
    else
      fail "AC-011 bootstrap dry-run accepts both"
      sed 's/^/  | /' "$TMP/g-bootstrap.log"
    fi
    check AC-011 "bootstrap plans the both provider" \
      grep -q -- '--provider=both' "$TMP/g-bootstrap.log"
    mkdir -p "$G/repo"
    git -C "$G/repo" init -q
    printf '# temp\n' >"$G/repo/CLAUDE.md"
    if bash "$SCRIPT_DIR/configure-repo.sh" "$G/repo" --provider=both --dry-run --no-index \
      >"$TMP/g-configure.log" 2>&1; then
      pass "AC-011 configure-repo dry-run accepts both"
    else
      fail "AC-011 configure-repo dry-run accepts both"
      sed 's/^/  | /' "$TMP/g-configure.log"
    fi
    check AC-011 "configure-repo plans the both marker" \
      grep -q 'model-routing:both' "$TMP/g-configure.log"
  else
    echo "SKIP AC-011 bootstrap/configure not next to the installed installer"
  fi

  echo "install-user-kit: self-test — $PASS passed, $FAIL failed"
  if [[ "$FAIL" -ne 0 ]]; then
    exit 1
  fi
  exit 0
fi

# The provider decides which env keys are merged into settings.json, and it is
# a decision, not a detection: an Ollama machine gets the tier aliases plus the
# endpoint env; an Anthropic (or gateway) machine gets the base fragment only,
# so its settings carry no endpoint pinning that would break its own traffic.
if [[ "$MERGE_SETTINGS" -eq 1 ]]; then
  case "$PROVIDER" in
    ollama|anthropic|both) ;;
    "")
      echo "install-user-kit: ERROR — choose --provider=ollama, --provider=anthropic or --provider=both (or pass --no-settings); there is no auto-detection." >&2
      exit 1;;
    auto)
      echo "install-user-kit: ERROR — --provider=auto is not supported; pick ollama, anthropic or both explicitly." >&2
      exit 1;;
    *) echo "install-user-kit: unknown provider '$PROVIDER' (ollama|anthropic|both)" >&2; exit 1;;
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

# Provider overlays: one per provider, selected per session by the launchers
# below. The base settings stay neutral so one config dir serves both
# providers (same kit, memory, history and login).
for f in "$KIT_DIR"/providers/*.json; do
  [[ -e "$f" ]] || continue
  install_file "$f" "providers/$(basename "$f")"
done

# Launcher wrappers: `claude-ollama` / `claude-anthropic` exec `claude
# --settings <overlay>`. Installed under <dest>/bin so the state file tracks
# them, then symlinked into BIN_DIR (default ~/.local/bin).
for f in "$KIT_DIR"/bin/claude-*; do
  [[ -e "$f" ]] || continue
  install_file "$f" "bin/$(basename "$f")"
done
if [[ "$DRY_RUN" -eq 0 ]]; then
  for f in "$DEST"/bin/claude-*; do
    [[ -e "$f" ]] || continue
    chmod 755 "$f" 2>/dev/null || true
  done
fi

link_launcher() {
  # link_launcher <name> — link $DEST/bin/<name> into $BIN_DIR/<name>.
  # Never replaces a user-owned path: only an absent path or our own link.
  local name="$1"
  local target="$DEST/bin/$name" link="$BIN_DIR/$name"
  [[ -e "$target" ]] || return 0
  if [[ -L "$link" ]]; then
    if [[ "$(readlink "$link")" == "$target" ]]; then
      say "current $link"
    else
      warn "kept $link -> $(readlink "$link") (not the kit link; not overwritten)"
    fi
    return 0
  fi
  if [[ -e "$link" ]]; then
    warn "kept $link (not a kit link; not overwritten)"
    return 0
  fi
  if [[ "$DRY_RUN" -eq 1 ]]; then
    say "link $link -> $target"
  else
    mkdir -p "$BIN_DIR"
    ln -s "$target" "$link"
    say "link $link -> $target"
  fi
}
for f in "$KIT_DIR"/bin/claude-*; do
  [[ -e "$f" ]] || continue
  link_launcher "$(basename "$f")"
done
case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *) warn "$BIN_DIR is not on PATH; run $DEST/bin/claude-ollama directly or add the directory to PATH" ;;
esac

# The kit-audit skill and the kit-curator agent invoke this validator by path.
install_file "$SCRIPT_DIR/kit_check.py" "scripts/kit_check.py"

# The blueprint skill runs this structural checker before handing a blueprint
# to a builder.
install_file "$SCRIPT_DIR/blueprint-lint.py" "scripts/blueprint-lint.py"

# --- merge the settings fragments into settings.json --------------------------
if [[ "$MERGE_SETTINGS" -eq 1 ]]; then
  FRAGMENTS=("$KIT_DIR/settings.fragment.json")
  if [[ "$PROVIDER" == "ollama" ]]; then
    FRAGMENTS+=("$KIT_DIR/providers/ollama.json")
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
  # A previous --provider=ollama install pinned the provider env in the user
  # settings. On anthropic|both those pins move to the overlays: remove only
  # the entries whose value still equals the shipped Ollama overlay, so a
  # hand-edited endpoint or token survives the migration.
  REMOVE_PINS=""
  if [[ "$PROVIDER" == "anthropic" || "$PROVIDER" == "both" ]]; then
    REMOVE_PINS="$KIT_DIR/providers/ollama.json"
  fi
  if [[ "$DRY_RUN" -eq 1 ]]; then
    say "merge ${FRAGMENTS[*]} -> $TARGET"
  else
    mkdir -p "$DEST"
    RENDERED="$(mktemp)"
    python3 - "$TARGET" "$RENDERED" "$REMOVE_PINS" "${FRAGMENTS[@]}" <<'PY'
import json, sys

target_path, out_path, pins_path = sys.argv[1], sys.argv[2], sys.argv[3]
fragment_paths = sys.argv[4:]

try:
    with open(target_path) as fh:
        target = json.load(fh)
except FileNotFoundError:
    target = {}
except (OSError, ValueError) as exc:
    sys.exit("install-user-kit: ERROR — invalid settings.json: %s" % exc)

if not isinstance(target, dict):
    sys.exit("install-user-kit: ERROR — settings.json is not a JSON object")

# Exact-match migration: drop only the provider env the installer pinned.
if pins_path:
    try:
        with open(pins_path) as fh:
            pins = json.load(fh).get("env", {})
    except (OSError, ValueError) as exc:
        sys.exit("install-user-kit: ERROR — invalid pins JSON in %s: %s"
                 % (pins_path, exc))
    env = target.get("env")
    if isinstance(env, dict):
        for key, value in pins.items():
            if env.get(key) == value:
                del env[key]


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
