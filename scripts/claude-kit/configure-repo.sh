#!/usr/bin/env bash
#
# configure-repo.sh — wire one repository to the playbook (idempotent).
#
# It never deletes and never overwrites a user-owned file: every write is
# additive and marker-guarded, and the only file it rewrites (settings.json)
# is backed up first. --check verifies a repo without writing; --dry-run
# prints the diff it would apply.
#
# Usage:
#   bash scripts/claude-kit/configure-repo.sh <repo-path>
#        [--provider=ollama|anthropic|both] [--check] [--dry-run] [--no-index]
#     <repo-path   repository root (must be a git work tree)
#     --provider=P routing block variant: ollama|anthropic|both (required; the
#                  provider is never auto-detected)
#     --check      verify the repo, write nothing; exit 1 on drift
#     --dry-run    print the diff it would apply, write nothing
#     --no-index   do not build the initial .codegraph/ and graphify-out/
#                  indexes (the knowledge-sync hook only updates existing ones)
#
# Stack kits are templates, not installers: the kit's .claude plane carries
# <app>/<APP>/<scope> placeholders and template-specific architecture paths,
# so copying it into an existing repo would replace that repo's architecture
# with the template's. To create an app, copy <kit>/ and run its
# scripts/rename.sh <slug> <scope>; an existing repo gets this wiring plus the
# Beautiful skill pack. `--kit` is therefore rejected with that split.
#
# Both `--flag=value` and `--flag value` are accepted.
#
# Exit 0 = configured (or already configured), 1 = drift, bad usage or a
# failed write.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"
# knowledge-sync: the generic memory-first rule ships at kit/rules/ and the
# PostToolUse sync hook at <kit>/scripts/hooks/ (copied into every repo by the
# kit installer). $CLAUDE_PROJECT_DIR is expanded by Claude Code at runtime.
SYNC_HOOK_CMD='bash "$CLAUDE_PROJECT_DIR/scripts/hooks/knowledge-sync.sh"'
# cost-sync: Stop hook — per-model token sums for this repo in .claude/costs.json
# (the claude-code-cli-cost-tracker billing core; advisor/subagent/workflow
# turns included). Wired at Stop beside knowledge-sync so every response ends
# with fresh indexes and a fresh cost file.
COST_HOOK_CMD='bash "$CLAUDE_PROJECT_DIR/scripts/hooks/cost-sync.sh"'
# rtk: PreToolUse output compression — wired per repo only when a WORKING rtk
# binary is on PATH (the npm shim exits 1 without a prebuilt platform binary;
# a dead hook would error on every Bash call, the exact failure we guard).
RTK_HOOK_CMD=""
if command -v rtk >/dev/null 2>&1 && rtk --version >/dev/null 2>&1; then
  RTK_HOOK_CMD="rtk hook claude"
fi
ROUTING_DOC="$ROOT_DIR/CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md"

REPO=""
KIT=""
PROVIDER=""
CHECK=0
DRY_RUN=0
INDEX=1

while [[ $# -gt 0 ]]; do
  case "$1" in
    --kit=*)   KIT="${1#--kit=}"; shift;;
    --kit)     KIT="${2:-}"; shift 2;;
    --provider=*) PROVIDER="${1#--provider=}"; shift;;
    --provider)   PROVIDER="${2:-}"; shift 2;;
    --check)   CHECK=1; shift;;
    --dry-run) DRY_RUN=1; shift;;
    --no-index) INDEX=0; shift;;
    -h|--help) sed -n '2,/^$/p' "$0" | sed 's/^# \{0,1\}//'; exit 0;;
    -*)        echo "configure-repo: unknown arg '$1'" >&2; exit 1;;
    *)         REPO="$1"; shift;;
  esac
done

say() { echo "configure-repo: $*"; }
die() { echo "configure-repo: ERROR — $*" >&2; exit 1; }

# bounded <seconds> <cmd...>: GNU timeout when present, plain run otherwise.
bounded() {
  local secs="$1"; shift
  if command -v timeout >/dev/null 2>&1; then
    timeout "$secs" "$@"
  else
    "$@"
  fi
}

[[ -n "$REPO" ]] || die "repo path required"
[[ -d "$REPO" ]] || die "no such directory: $REPO"
if [[ -n "$KIT" ]]; then
  die "--kit is not an installer: a stack kit is a runnable template skeleton whose .claude plane carries <app>/<APP>/<scope> placeholders.
  new app:       cp -R $ROOT_DIR/$KIT <new-repo> && bash <new-repo>/scripts/rename.sh <slug> <org-scope>
  existing repo: rerun without --kit, then bash scripts/claude-kit/install-skill-packs.sh --only=beautiful-<type> (packs are registered at user scope)"
fi

# The repo root is the git work tree root, not the path as typed.
REPO_ROOT="$(git -C "$REPO" rev-parse --show-toplevel 2>/dev/null)" \
  || die "not a git repository: $REPO"
REPO="$REPO_ROOT"

CLAUDE_MD="$REPO/CLAUDE.md"
DOTCLAUDE="$REPO/.claude"
SETTINGS="$DOTCLAUDE/settings.json"
MEMORY_MD="$REPO/MEMORY.md"
GITIGNORE="$REPO/.gitignore"
BACKUP_DIR="$DOTCLAUDE/backups/configure-$(date -u +%Y-%m-%d)"

# Routing block variant: the caller chooses, never a probe.
case "$PROVIDER" in
  ollama|anthropic|both) ;;
  "") die "--provider is required: choose ollama, anthropic or both (no auto-detection)";;
  auto) die "--provider=auto is not supported; choose ollama, anthropic or both";;
  *) die "unknown provider '$PROVIDER' (ollama|anthropic|both)";;
esac
MARKER="<!-- model-routing:$PROVIDER -->"
# A repo already carrying either variant counts as configured.
MARKER_ANY='<!-- model-routing:'

# The routing block, verbatim from the runbook (section 6). Extracted at run
# time so the two files can never drift apart.
[[ -f "$ROUTING_DOC" ]] || die "routing runbook not found: $ROUTING_DOC"
ROUTING_BLOCK="$(awk -v m="$MARKER" '$0==m{f=1;print;next} f&&/^```$/{exit} f{print}' "$ROUTING_DOC")"
[[ -n "$ROUTING_BLOCK" ]] || die "no $MARKER block in $ROUTING_DOC"

# Project-scope deny list. User-scope rules anchor // or ~; a project
# settings.json resolves them from the repo root (PLAYBOOK_CLAUDE_CODE A.6).
DENY_RULES=(
  'Read(./.env)'
  'Read(./.env.*)'
  'Read(./secrets/**)'
  'Read(**/*.pem)'
  'Read(**/*.key)'
  'Read(~/.ssh/**)'
  'Read(~/.aws/**)'
  'Read(~/.claude/.credentials.json)'
  'Bash(git push --force*)'
  'Bash(git reset --hard*)'
  'Bash(rm -rf *)'
)

GITIGNORE_ENTRIES=(
  'CLAUDE.local.md'
  '.claude/settings.local.json'
  '.claude/install-state.json'
  '.claude/backups/'
  '.claude/logs/'
  '.claude/costs.json'
  '.claude/.costs.json.*'
  '.codegraph/'
  'graphify-out/'
)

# bash 3.2 (macOS) misparses quotes inside a heredoc nested in "$( ... )";
# a plain `read -d ''` assignment avoids the bug.
IFS= read -r -d '' DOTCLAUDE_README <<'EOF' || true
# .claude — this repo's Claude Code kit

The playbooks live in the playbook repo, not here. Read them there; do not
restate or import them into this file.

| Playbook | Governs |
| --- | --- |
| [PLAYBOOK_CLAUDE_CODE.md](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_CLAUDE_CODE.md) | the kit this repo must have |
| [PLAYBOOK_TESTS.md](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_TESTS.md) | testing contract and gates |
| [PLAYBOOK_SECURITY.md](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_SECURITY.md) | security contract, per-language profiles |

Runbook: [CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md)
— model tiers, the routing block, `~/.claude/settings.json`.

`configure-repo.sh` writes `settings.json`, `rules/memory-ops.md` and the Stop
hooks in `scripts/hooks/`; the repo's own `agents/`, `skills/` and `commands/`
live here too. Verify the wiring with:

```bash
bash ~/ai-coding-playbook/scripts/claude-kit/configure-repo.sh <repo> --check
```
EOF

TOUCHED=()
SKIPPED=()
DRIFT=()

note_touched() { TOUCHED+=("$1"); }
note_skipped() { SKIPPED+=("$1"); }
note_drift()   { DRIFT+=("$1"); }

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# --- plan --------------------------------------------------------------------
# Every planned write lands in $WORK first. The plan is identical in apply,
# --dry-run and --check mode; only the last step differs.

# 1. CLAUDE.md: the routing block, only when the marker is absent.
PLAN_CLAUDE_MD=""
if [[ -f "$CLAUDE_MD" ]] && grep -qF "$MARKER_ANY" "$CLAUDE_MD"; then
  PLAN_CLAUDE_MD="skip"
else
  if [[ -f "$CLAUDE_MD" ]]; then
    { cat "$CLAUDE_MD"; printf '\n%s\n' "$ROUTING_BLOCK"; } > "$WORK/claude.md"
  else
    { printf '# %s — agent instructions\n\n' "$(basename "$REPO")"
      printf '%s\n' "$ROUTING_BLOCK"; } > "$WORK/claude.md"
  fi
  PLAN_CLAUDE_MD="$WORK/claude.md"
fi

# 2. .claude/README.md: only when absent.
PLAN_DOTREADME=""
if [[ -f "$DOTCLAUDE/README.md" ]]; then
  PLAN_DOTREADME="skip"
else
  printf '%s\n' "$DOTCLAUDE_README" > "$WORK/dotclaude-readme.md"
  PLAN_DOTREADME="$WORK/dotclaude-readme.md"
fi

# 3. MEMORY.md: seed the repo's durable memory when absent. User-owned once
#     created — never overwritten, so a premise written by hand stays intact.
PLAN_MEMORY=""
if [[ -f "$MEMORY_MD" ]]; then
  PLAN_MEMORY="skip"
else
  printf '%s\n' \
    "# MEMORY.md — $(basename "$REPO")" \
    "" \
    "Durable operational memory for this repo: decisions, constraints and" \
    "pointers. One fact per line under the right heading; no transcripts, no" \
    "secrets." \
    "" \
    "## Protocol" \
    "" \
    'This repo follows the memory-ops rule (`.claude/rules/memory-ops.md`):' \
    'for structural questions consult the indexes before grep/read — CodeGraph' \
    '(`.codegraph/`, `codegraph explore "<question>"`) and Graphify' \
    '(`graphify-out/graph.json`, `graphify query "<question>"`). The' \
    "knowledge-sync hook keeps both fresh after edits." \
    "" \
    "## Decisions" \
    "" \
    "## Constraints" \
    "" \
    "## Pointers" \
    > "$WORK/memory.md"
  PLAN_MEMORY="$WORK/memory.md"
fi

# 4. permissions.deny + the knowledge-sync PostToolUse hook merged into
#    .claude/settings.json. Deny only: allow, env, model keys are left
#    untouched; hooks get NO entries removed and the knowledge-sync entry
#    is appended only when its exact command string is absent (idempotent).
#    $1 = file to merge into (defaults to the repo's settings.json).
merge_deny() {
  python3 - "${1:-$SETTINGS}" "$WORK/settings.json" "$(printf '%s\n' "${DENY_RULES[@]}")" "$SYNC_HOOK_CMD" "$RTK_HOOK_CMD" "$COST_HOOK_CMD" "$HOME/.claude/settings.json" <<'PY'
import json, sys
from collections import OrderedDict

target, planned = sys.argv[1], sys.argv[2]
rules = sys.argv[3].split("\n")  # deny rules travel as ONE newline-joined arg
hook_cmd = sys.argv[4]
rtk_cmd = sys.argv[5]
cost_cmd = sys.argv[6]
user_settings_path = sys.argv[7] if len(sys.argv) > 7 else ""

# Cross-scope dedup (P1-7): when the USER scope already wires a hook, the
# repo copy is a duplicate process on every event. A command is covered when
# it matches exactly, or when the user scope runs a script with the same
# basename (the repo command uses $CLAUDE_PROJECT_DIR; the user one is
# absolute — same script, two scopes).
_user_commands = set()
try:
    with open(user_settings_path) as fh:
        _us = json.load(fh, object_pairs_hook=OrderedDict)
    for _arr in (_us.get("hooks") or {}).values():
        for _entry in _arr or []:
            for _h in _entry.get("hooks", []) if isinstance(_entry, dict) else []:
                _c = _h.get("command")
                if _c:
                    _user_commands.add(_c)
except (OSError, ValueError):
    pass


def _covered(cmd):
    if not cmd:
        return False
    if cmd in _user_commands:
        return True
    import re as _re
    m = _re.search(r"([\w.-]+\.sh)", cmd)
    if not m:
        return False
    return any(m.group(1) in u for u in _user_commands)

try:
    with open(target) as fh:
        settings = json.load(fh, object_pairs_hook=OrderedDict)
except FileNotFoundError:
    settings = OrderedDict()
except (OSError, ValueError) as exc:
    sys.exit("configure-repo: ERROR — invalid settings.json: %s" % exc)

if not isinstance(settings, dict):
    sys.exit("configure-repo: ERROR — settings.json is not a JSON object")

perms = settings.get("permissions")
if not isinstance(perms, dict):
    perms = OrderedDict()
    settings["permissions"] = perms
deny = perms.get("deny")
if not isinstance(deny, list):
    deny = []
    perms["deny"] = deny

changed = False
for rule in rules:
    if rule not in deny:
        deny.append(rule)
        changed = True

if hook_cmd:
    hooks = settings.get("hooks")
    if not isinstance(hooks, dict):
        hooks = OrderedDict()
        settings["hooks"] = hooks
    post = hooks.get("PostToolUse")
    if not isinstance(post, list):
        post = []
    present = any(
        isinstance(hook, dict) and hook.get("command") == hook_cmd
        for entry in post
        if isinstance(entry, dict)
        for hook in entry.get("hooks", [])
    )
    if not present and not _covered(hook_cmd):
        post.append(
            OrderedDict(
                [
                    ("matcher", "Write|Edit|MultiEdit|NotebookEdit"),
                    (
                        "hooks",
                        [{"type": "command", "command": hook_cmd}],
                    ),
                ]
            )
        )
        hooks["PostToolUse"] = post
        changed = True

# Stop hooks: refresh the indexes and persist the repo's per-model token sums
# after every response. Same idempotency rule (exact command string).
if hook_cmd or cost_cmd:
    stop = hooks.get("Stop")
    if not isinstance(stop, list):
        stop = []
    present = {
        entry.get("hooks", [{}])[0].get("command")
        for entry in stop
        if isinstance(entry, dict) and entry.get("hooks")
    }
    for command in (hook_cmd, cost_cmd):
        if command and command not in present and not _covered(command):
            stop.append(OrderedDict([("hooks", [OrderedDict([("type", "command"),
                                                             ("command", command)])])]))
            changed = True
    if stop:
        hooks["Stop"] = stop

# rtk PreToolUse output compression (same idempotency rule; only when the
# caller passes a working binary).
if rtk_cmd:
    hooks = settings.get("hooks")
    if not isinstance(hooks, dict):
        hooks = OrderedDict()
        settings["hooks"] = hooks
    pre = hooks.get("PreToolUse")
    if not isinstance(pre, list):
        pre = []
    present = any(
        isinstance(hook, dict) and hook.get("command") == rtk_cmd
        for entry in pre
        if isinstance(entry, dict)
        for hook in entry.get("hooks", [])
    )
    if not present and not _covered(rtk_cmd):
        pre.append(
            OrderedDict(
                [
                    ("matcher", "Bash"),
                    (
                        "hooks",
                        [{"type": "command", "command": rtk_cmd}],
                    ),
                ]
            )
        )
        hooks["PreToolUse"] = pre
        changed = True

with open(planned, "w") as fh:
    json.dump(settings, fh, indent=2)
    fh.write("\n")

print("changed" if changed else "unchanged")
PY
}

plan_settings() {
  MERGE_STATUS="$(merge_deny "$SETTINGS")" || die "settings.json is not valid JSON"
}

# 5. .gitignore entries, one per line, each only when missing.
{
  if [[ -f "$GITIGNORE" && -s "$GITIGNORE" ]]; then
    cat "$GITIGNORE"
    # A file without a trailing newline would glue the first new entry onto
    # the last existing line; add the separator only when it is missing.
    if [[ "$(tail -c 1 "$GITIGNORE" | wc -l)" -eq 0 ]]; then
      printf '\n'
    fi
  fi
  for entry in "${GITIGNORE_ENTRIES[@]}"; do
    if [[ -f "$GITIGNORE" ]]; then
      grep -qxF "$entry" "$GITIGNORE" || printf '%s\n' "$entry"
    else
      printf '%s\n' "$entry"
    fi
  done
} > "$WORK/gitignore"

# --- diffs -------------------------------------------------------------------
print_diff() {
  # print_diff <label> <current-file> <planned-file>
  local label="$1" cur="$2" new="$3"
  if [[ -f "$cur" ]]; then
    diff -u --label "$label" --label "$label" "$cur" "$new" || true
  else
    diff -u --label /dev/null --label "$label" /dev/null "$new" || true
  fi
}

# --- apply -------------------------------------------------------------------
plan_settings

# --- --check: verify, write nothing -----------------------------------------
if [[ "$CHECK" -eq 1 ]]; then
  if [[ "$PLAN_CLAUDE_MD" == "skip" ]]; then
    say "ok   routing block in CLAUDE.md"
  else
    note_drift "routing block missing from CLAUDE.md"
  fi
  if [[ "$PLAN_DOTREADME" == "skip" ]]; then
    say "ok   .claude/README.md"
  else
    note_drift ".claude/README.md missing"
  fi
  if [[ "$PLAN_MEMORY" == "skip" ]]; then
    say "ok   MEMORY.md"
  else
    note_drift "MEMORY.md missing (memory-ops seed)"
  fi
  if [[ "$MERGE_STATUS" == "unchanged" && -f "$SETTINGS" ]]; then
    say "ok   permissions.deny + knowledge-sync/rtk hooks in .claude/settings.json"
  else
    note_drift "permissions.deny / knowledge-sync hook incomplete in .claude/settings.json"
  fi
  KIT_RULE="$ROOT_DIR/kit/rules/memory-ops.md"
  if [[ -f "$KIT_RULE" && -f "$DOTCLAUDE/rules/memory-ops.md" ]] && diff -q "$KIT_RULE" "$DOTCLAUDE/rules/memory-ops.md" >/dev/null; then
    say "ok   .claude/rules/memory-ops.md"
  else
    note_drift ".claude/rules/memory-ops.md missing"
  fi
  KIT_HOOK="$ROOT_DIR/scripts/hooks/knowledge-sync.sh"
  if [[ -f "$KIT_HOOK" && -f "$REPO/scripts/hooks/knowledge-sync.sh" ]] && cmp -s "$KIT_HOOK" "$REPO/scripts/hooks/knowledge-sync.sh"; then
    say "ok   scripts/hooks/knowledge-sync.sh"
  else
    note_drift "scripts/hooks/knowledge-sync.sh missing"
  fi
  KIT_COST_HOOK="$ROOT_DIR/scripts/hooks/cost-sync.sh"
  if [[ -f "$KIT_COST_HOOK" && -f "$REPO/scripts/hooks/cost-sync.sh" ]] && cmp -s "$KIT_COST_HOOK" "$REPO/scripts/hooks/cost-sync.sh"; then
    say "ok   scripts/hooks/cost-sync.sh"
  else
    note_drift "scripts/hooks/cost-sync.sh missing"
  fi
  if [[ -f "$GITIGNORE" ]] && diff -q "$GITIGNORE" "$WORK/gitignore" >/dev/null; then
    say "ok   .gitignore entries"
  else
    note_drift ".gitignore entries missing"
  fi
  if [[ -d "$REPO/.codegraph" ]]; then
    say "ok   .codegraph index"
  else
    say "warn .codegraph index missing (run without --check to build it)"
  fi
  if [[ -f "$REPO/graphify-out/graph.json" ]]; then
    say "ok   graphify index"
  else
    say "warn graphify index missing (run without --check to build it)"
  fi
  if [[ ${#DRIFT[@]} -eq 0 ]]; then
    say "done — no drift"
    exit 0
  fi
  for d in "${DRIFT[@]}"; do say "DRIFT $d"; done
  say "done — drift=${#DRIFT[@]}"
  exit 1
fi

# --- --dry-run: print the diff, write nothing -------------------------------
if [[ "$DRY_RUN" -eq 1 ]]; then
  [[ "$PLAN_CLAUDE_MD" != "skip" ]] && print_diff "CLAUDE.md" "$CLAUDE_MD" "$PLAN_CLAUDE_MD"
  [[ "$PLAN_DOTREADME" != "skip" ]] && print_diff ".claude/README.md" "$DOTCLAUDE/README.md" "$PLAN_DOTREADME"
  [[ "$PLAN_MEMORY" != "skip" ]] && print_diff "MEMORY.md" "$MEMORY_MD" "$PLAN_MEMORY"
  print_diff ".claude/settings.json" "$SETTINGS" "$WORK/settings.json"
  print_diff ".gitignore" "$GITIGNORE" "$WORK/gitignore"
  say "done — dry run, nothing written"
  exit 0
fi

if [[ "$PLAN_CLAUDE_MD" == "skip" ]]; then
  note_skipped "CLAUDE.md (routing block present)"
else
  cp "$PLAN_CLAUDE_MD" "$CLAUDE_MD"
  note_touched "CLAUDE.md (routing block)"
fi

if [[ "$PLAN_DOTREADME" == "skip" ]]; then
  note_skipped ".claude/README.md (exists)"
else
  mkdir -p "$DOTCLAUDE"
  cp "$PLAN_DOTREADME" "$DOTCLAUDE/README.md"
  note_touched ".claude/README.md"
fi

if [[ "$PLAN_MEMORY" == "skip" ]]; then
  note_skipped "MEMORY.md (exists)"
else
  cp "$PLAN_MEMORY" "$MEMORY_MD"
  note_touched "MEMORY.md (memory-ops seed)"
fi

if [[ "$MERGE_STATUS" == "changed" ]]; then
  if [[ -f "$SETTINGS" ]]; then
    mkdir -p "$BACKUP_DIR"
    cp -p "$SETTINGS" "$BACKUP_DIR/settings.json"
    note_touched ".claude/settings.json (backed up to ${BACKUP_DIR#"$REPO"/})"
  fi
  mkdir -p "$DOTCLAUDE"
  cp "$WORK/settings.json" "$SETTINGS"
  note_touched ".claude/settings.json (permissions.deny / knowledge-sync hook)"
else
  note_skipped ".claude/settings.json (deny + hook present)"
fi

# knowledge-sync rule -> repo .claude/rules/ (generic; kit-owned copy).
KIT_RULE="$ROOT_DIR/kit/rules/memory-ops.md"
if [[ -f "$KIT_RULE" ]]; then
  if [[ -f "$DOTCLAUDE/rules/memory-ops.md" ]] && diff -q "$KIT_RULE" "$DOTCLAUDE/rules/memory-ops.md" >/dev/null; then
    note_skipped ".claude/rules/memory-ops.md (present)"
  else
    mkdir -p "$DOTCLAUDE/rules"
    cp -f "$KIT_RULE" "$DOTCLAUDE/rules/memory-ops.md"
    note_touched ".claude/rules/memory-ops.md"
  fi
fi

# knowledge-sync hook script -> repo scripts/hooks/ (kit-owned; refreshed with
# the kit version, unlike guard-bash which is user-owned after first install).
KIT_HOOK="$ROOT_DIR/scripts/hooks/knowledge-sync.sh"
if [[ -f "$KIT_HOOK" ]]; then
  REPO_HOOK="$REPO/scripts/hooks/knowledge-sync.sh"
  if [[ -f "$REPO_HOOK" ]] && cmp -s "$KIT_HOOK" "$REPO_HOOK"; then
    note_skipped "scripts/hooks/knowledge-sync.sh (present)"
  else
    mkdir -p "$REPO/scripts/hooks"
    cp -f "$KIT_HOOK" "$REPO_HOOK"
    chmod +x "$REPO_HOOK"
    note_touched "scripts/hooks/knowledge-sync.sh"
  fi
fi

KIT_COST_HOOK="$ROOT_DIR/scripts/hooks/cost-sync.sh"
if [[ -f "$KIT_COST_HOOK" ]]; then
  REPO_COST_HOOK="$REPO/scripts/hooks/cost-sync.sh"
  if [[ -f "$REPO_COST_HOOK" ]] && cmp -s "$KIT_COST_HOOK" "$REPO_COST_HOOK"; then
    note_skipped "scripts/hooks/cost-sync.sh (present)"
  else
    mkdir -p "$REPO/scripts/hooks"
    cp -f "$KIT_COST_HOOK" "$REPO_COST_HOOK"
    chmod +x "$REPO_COST_HOOK"
    note_touched "scripts/hooks/cost-sync.sh"
  fi
fi

if [[ -f "$GITIGNORE" ]] && diff -q "$GITIGNORE" "$WORK/gitignore" >/dev/null; then
  note_skipped ".gitignore (entries present)"
else
  cp "$WORK/gitignore" "$GITIGNORE"
  note_touched ".gitignore"
fi

# --- initial indexes ---------------------------------------------------------
# The knowledge-sync hook only updates an index that already exists, so a fresh
# repo would never get one. Build both here once; --no-index skips the wait.
if [[ "$INDEX" -eq 1 ]]; then
  if [[ -d "$REPO/.codegraph" ]]; then
    say "ok   .codegraph index"
  elif command -v codegraph >/dev/null 2>&1; then
    say "building the CodeGraph index (first run; usually under a minute)"
    if bounded 900 codegraph init "$REPO" >/dev/null 2>&1; then
      note_touched ".codegraph/ (index)"
    else
      say "warn codegraph init failed; run: codegraph init $REPO"
    fi
  else
    say "warn codegraph not installed; .codegraph index not built"
  fi
  if [[ -f "$REPO/graphify-out/graph.json" ]]; then
    say "ok   graphify index"
  elif command -v graphify >/dev/null 2>&1; then
    say "building the Graphify index (first run; can take 10+ minutes)"
    if bounded 1800 graphify update "$REPO" >/dev/null 2>&1; then
      note_touched "graphify-out/ (index)"
    else
      say "warn graphify update failed; run: graphify update $REPO"
    fi
  else
    say "warn graphify not installed; graphify-out index not built"
  fi
else
  say "skip index build (--no-index)"
fi

# --- summary -----------------------------------------------------------------
say "done — touched=${#TOUCHED[@]} skipped=${#SKIPPED[@]} drift=${#DRIFT[@]}"
for f in "${TOUCHED[@]:-}"; do [[ -n "$f" ]] && say "  touched $f"; done
for f in "${SKIPPED[@]:-}"; do [[ -n "$f" ]] && say "  skipped $f"; done
for f in "${DRIFT[@]:-}"; do [[ -n "$f" ]] && say "  drift  $f"; done
exit 0
