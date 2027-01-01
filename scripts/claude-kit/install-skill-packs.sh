#!/usr/bin/env bash
#
# install-skill-packs.sh — register and install the skill-pack plugins.
#
# Shell only (no model tokens). Idempotent: an installed plugin is skipped.
# The marketplace source is `Facta-Dev/<repo>` on GitHub by default;
# `--local` resolves it from the local clone instead, so `git pull` in the
# clone updates the plugin. GitHub is the default because a `directory`-sourced
# marketplace is user-local config, not the form the runbook documents.
#
# Usage:
#   bash scripts/claude-kit/install-skill-packs.sh [--dir=DIR] [--local]
#        [--remote] [--only=NAME[,NAME]] [--dry-run] [--self-test]
#     --dir=DIR    working-set root (default ~/work)
#     --local      register the local clone as the marketplace source
#     --remote     GitHub source (the default; kept for old invocations)
#     --only=...   run only these marketplace names
#     --dry-run    print the install commands, change nothing
#     --self-test  check the table against the local marketplace.json files
#
# Exit 0 = all installed or skipped, 1 = at least one install failed.
#
# ponytail: `ponytail` is deliberately absent -- the baseline already enables
# ponytail@ponytail from upstream DietrichGebert/ponytail, and the Facta-Dev
# fork shares the marketplace name. `awesome-claude-skills` has no
# .claude-plugin/marketplace.json, so it is clone-only.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
DIR="$HOME/work"
REMOTE=1
DRY_RUN=0
ONLY=""
SELF_TEST=0
ORG="${FACTA_ORG:-Facta-Dev}"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dir=*)   DIR="${1#--dir=}"; shift;;
    --dir)     DIR="${2:-}"; shift 2;;
    --remote)  REMOTE=1; shift;;
    --local)   REMOTE=0; shift;;
    --only=*)  ONLY="${1#--only=}"; shift;;
    --only)    ONLY="${2:-}"; shift 2;;
    --dry-run) DRY_RUN=1; shift;;
    --self-test) SELF_TEST=1; shift;;
    -h|--help) sed -n '2,/^$/p' "$0" | sed 's/^# \{0,1\}//'; exit 0;;
    *) echo "install-skill-packs: unknown arg '$1'" >&2; exit 1;;
  esac
done

# repo|marketplace|comma-separated plugins (verified against marketplace.json)
PACKS=(
  "beautiful-python|beautiful-python|beautiful-python"
  "beautiful-rust|beautiful-rust|beautiful-rust"
  "beautiful-go|beautiful-go|beautiful-go"
  "beautiful-nodejs|beautiful-nodejs|beautiful-nodejs"
  "beautiful-j2ee|beautiful-j2ee|beautiful-j2ee"
  "beautiful-extension|beautiful-extension|beautiful-extension"
  "beautiful-qt|beautiful-qt|beautiful-qt"
  "beautiful-electron|beautiful-electron|beautiful-electron"
  "beautiful-react-native|beautiful-reactnative|beautiful-reactnative"
  "beautiful-android|beautiful-android|beautiful-android"
  "beautiful-ios|beautiful-ios|beautiful-ios"
  "beautiful-react|beautiful-react|beautiful-react"
  "beautiful-cli|beautiful-cli|beautiful-cli"
  "beautiful-mcp|beautiful-mcp|beautiful-mcp"
  "beautiful-devops|beautiful-devops|beautiful-devops"
  "beautiful-cli-rust|beautiful-cli-rust|beautiful-cli-rust"
  "beautiful-devops-frontend|beautiful-devops-frontend|beautiful-devops-frontend"
  "beautiful-devops-cli|beautiful-devops-cli|beautiful-devops-cli"
  "beautiful-devops-mobile|beautiful-devops-mobile|beautiful-devops-mobile"
  "beautiful-devops-extension|beautiful-devops-extension|beautiful-devops-extension"
  "beautiful-desktop-gpui|beautiful-desktop-gpui|beautiful-desktop-gpui"
  "skills|mattpocock|mattpocock-skills"
  "marketingskills|marketingskills|marketing-skills"
  "frontend-slides|frontend-slides|frontend-slides"
  "claude-skill|motionsites|motionsites-web-builder"
  "garden-skills|garden-skills|presentation-skills,web-design-skills,knowledge-base-skills,image-generation-skills,motion-showreel-skills,beautiful-article-skills"
  "ui-ux-pro-max-skill|ui-ux-pro-max-skill|ui-ux-pro-max"
  "superpowers|superpowers-dev|superpowers"
)

if [[ "$SELF_TEST" -eq 1 ]]; then
  python3 - "$DIR" "$SCRIPT_DIR/../../install/repos.txt" "${PACKS[@]}" <<'PY'
import json, os, sys
root, inventory, rows = sys.argv[1], sys.argv[2], sys.argv[3:]
bad = checked = missing = 0
for row in rows:
    repo, market, plugins = row.split("|")
    path = os.path.join(root, repo, ".claude-plugin", "marketplace.json")
    if not os.path.isfile(path):
        continue  # not cloned here: nothing to compare
    checked += 1
    data = json.load(open(path))
    names = {p.get("name") for p in data.get("plugins", [])}
    if data.get("name") != market:
        print(f"FAIL {repo}: marketplace {data.get('name')} != {market}")
        bad = 1
    for plugin in plugins.split(","):
        if plugin not in names:
            print(f"FAIL {repo}: plugin {plugin} not in marketplace.json")
            bad = 1

# Reverse drift: a cloned inventory repo shipping a marketplace manifest must
# have a row. Documented exceptions: `ponytail` is enabled by the baseline;
# `repomix` and `codebase-memory-mcp` are tool clones (MCP servers + commands),
# not skills packs; the scenario media collection is installed on demand and
# ships 23 plugins; `open-code-review` is the `ocr` CLI tool clone (installed
# by install-ai-tools.sh --only=ocr), not a skills pack; `archify` and
# `the-architect` are reference clones installed on demand (archify as a
# user-scope skill, the-architect via its own two plugin commands) — cloned
# for study, not machine defaults.
UNPACKED = {"ponytail", "repomix", "codebase-memory-mcp", "skills-images-video-audio-3d", "open-code-review", "archify", "the-architect"}
listed = {row.split("|")[0] for row in rows}
inventory_repos = set()
try:
    for line in open(inventory):
        line = line.strip()
        parts = line.split("|")
        if line and not line.startswith("#") and len(parts) >= 2:
            inventory_repos.add(parts[1].split("/")[-1])
except OSError:
    pass
for repo in sorted(inventory_repos):
    path = os.path.join(root, repo, ".claude-plugin", "marketplace.json")
    if not os.path.isfile(path) or repo in listed or repo in UNPACKED:
        continue
    print(f"FAIL {repo}: marketplace.json present but no PACKS row")
    bad = missing = 1
if not missing:
    print("self-test: every cloned pack with a marketplace has a PACKS row")
print(f"self-test: {checked} marketplace(s) checked")
sys.exit(bad)
PY
  exit $?
fi

command -v claude >/dev/null || { echo "install-skill-packs: claude not on PATH" >&2; exit 2; }

INSTALLED="$(claude plugin list --json 2>/dev/null \
  | python3 -c 'import json,sys;print("\n".join(p["id"] for p in json.load(sys.stdin)))' || true)"
MARKETS="$(claude plugin marketplace list --json 2>/dev/null \
  | python3 -c 'import json,sys;print("\n".join(m["name"] for m in json.load(sys.stdin)))' || true)"

install=0
skip=0
fail=0

for row in "${PACKS[@]}"; do
  IFS='|' read -r repo market plugins <<<"$row"
  if [[ -n "$ONLY" && ",$ONLY," != *",$market,"* ]]; then continue; fi
  src="$repo"
  if [[ "$REMOTE" -eq 1 ]]; then src="$ORG/$repo"; fi
  if [[ "$REMOTE" -eq 0 && -d "$DIR/$repo/.claude-plugin" ]]; then src="$DIR/$repo"; fi
  # The marketplace name comes from the repo's marketplace.json, not the repo
  # name (skills -> mattpocock, beautiful-go -> beautiful-go). Add the source
  # once per row; the registration, not the install call, owns the source.
  if ! grep -qxE "$market" <<<"$MARKETS"; then
    add=(claude plugin marketplace add "$src")
    if [[ "$DRY_RUN" -eq 1 ]]; then
      printf 'would run'; printf ' %q' "${add[@]}"; printf '\n'
    else
      if out="$("${add[@]}" 2>&1)"; then
        echo "market   $market <- $src"
      else
        echo "FAIL     market $market <- $src: $(printf '%s' "$out" | tail -1)" >&2
        fail=$((fail + 1))
        continue
      fi
    fi
  fi
  IFS=',' read -r -a list <<<"$plugins"
  for plugin in "${list[@]}"; do
    id="$plugin@$market"
    if grep -qxF "$id" <<<"$INSTALLED"; then
      echo "skip     $id (installed)"
      skip=$((skip + 1))
      continue
    fi
    cmd=(claude plugin install "$id" --scope user -y --json)
    if [[ "$DRY_RUN" -eq 1 ]]; then
      printf 'would run'; printf ' %q' "${cmd[@]}"; printf '\n'
      install=$((install + 1))
      continue
    fi
    if out="$("${cmd[@]}" 2>&1)"; then
      echo "install  $id"
      install=$((install + 1))
    else
      echo "FAIL     $id: $(printf '%s' "$out" | tail -1)" >&2
      fail=$((fail + 1))
    fi
  done
done

echo "done — install=$install skipped=$skip failed=$fail"
[[ "$fail" -eq 0 ]]
