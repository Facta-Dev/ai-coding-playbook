#!/usr/bin/env bash
#
# install-ai-tools.sh — install the code-intelligence and token-saving tools.
#
# Shell only (no model tokens). Idempotent: a tool already installed is
# verified, not reinstalled, and a configured hook is left alone.
#
#   rtk                  shell output compression (hook + RTK.md)
#   graphify             knowledge graph skill (/graphify)
#   understand-anything  Claude Code plugin (/understand)
#   codegraph            MCP code graph (codegraph_explore)
#   claudectx            context/token audit CLI
#   codebase-memory      local code-memory MCP (overlaps CodeGraph; plugin route)
#   ocr                  Open Code Review: deterministic file/rule selection + agent review
#   cost-sync            Stop hook: per-session token/cost accounting into .claude/costs.json
#
# Order matters: `graphify install` rewrites ~/.claude/CLAUDE.md and drops
# blocks it does not own, so Graphify runs before CodeGraph and only while its
# skill is missing. CodeGraph then appends its marker-guarded section last.
#
# Usage:
#   bash scripts/claude-kit/install-ai-tools.sh [--only=LIST] [--dry-run]
#     --binaries-only  install shared CLI tools without any harness integration
#     --only=    comma list of rtk,graphify,understand-anything,codegraph,
#                claudectx,codebase-memory,knowledge-sync,cost-sync,ocr
#                (default: all of them)
#     --dry-run  print the commands, change nothing
#
# Exit 0 = installed/verified, 1 = an install or the settings merge failed.

set -euo pipefail

CLAUDE_DIR="${CLAUDE_CONFIG_DIR:-$HOME/.claude}"
SETTINGS="$CLAUDE_DIR/settings.json"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
ONLY="rtk,graphify,understand-anything,codegraph,claudectx,codebase-memory,knowledge-sync,cost-sync,ocr"
DRY_RUN=0
BINARIES_ONLY=0
FAILED=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --only=*)   ONLY="${1#--only=}"; shift;;
    --only)     ONLY="${2:-}"; shift 2;;
    --dry-run)  DRY_RUN=1; shift;;
    --binaries-only) BINARIES_ONLY=1; shift;;
    -h|--help)  sed -n '2,/^$/p' "$0" | sed 's/^# \{0,1\}//'; exit 0;;
    *) echo "install-ai-tools: unknown arg '$1'" >&2; exit 1;;
  esac
done

say()  { echo "install-ai-tools: $*"; }
warn() { echo "install-ai-tools: WARN — $*" >&2; }
want() { [[ ",$ONLY," == *",$1,"* ]]; }

run() {
  if [[ "$DRY_RUN" -eq 1 ]]; then
    echo "+ $*"
  else
    say "run: $*"
    "$@" || FAILED=1
  fi
}

merge_rtk_hook() {
  # RTK's non-interactive `init` prints the hook instead of writing it.
  python3 - "$SETTINGS" <<'PY' || FAILED=1
import json, os, shutil, sys, datetime
path = sys.argv[1]
try:
    with open(path) as fh:
        target = json.load(fh)
except FileNotFoundError:
    target = {}
except (OSError, ValueError) as exc:
    sys.exit("install-ai-tools: ERROR — invalid settings.json: %s" % exc)

groups = target.setdefault("hooks", {}).setdefault("PreToolUse", [])
if any(entry.get("command") == "rtk hook claude"
       for group in groups if isinstance(group, dict)
       for entry in group.get("hooks", []) if isinstance(entry, dict)):
    print("install-ai-tools: rtk hook already configured")
    sys.exit(0)

groups.append({"matcher": "Bash",
               "hooks": [{"type": "command", "command": "rtk hook claude"}]})
if os.path.exists(path):
    stamp = datetime.datetime.now(datetime.UTC).strftime("%Y%m%d-%H%M%SZ")
    backup = os.path.join(os.path.dirname(path), "backups",
                          "install-" + stamp, "settings.json")
    os.makedirs(os.path.dirname(backup), exist_ok=True)
    shutil.copy2(path, backup)
with open(path, "w") as fh:
    json.dump(target, fh, indent=2)
    fh.write("\n")
print("install-ai-tools: merged the rtk hook into %s" % path)
PY
  [[ -f "$SETTINGS" ]] && chmod 600 "$SETTINGS" 2>/dev/null || true
}

ensure_rg_shim() {
  # Claude Code ships ripgrep as a shell function (exec -a rg <claude>), so
  # process-spawning tools (rtk rg) find no `rg` on PATH and die with ENOENT.
  # Install a shim only when no real binary resolves; a packaged ripgrep wins.
  if type -P rg >/dev/null 2>&1; then
    return 0
  fi
  if [[ "$DRY_RUN" -eq 1 ]]; then
    echo "+ install rg shim at ~/.local/bin/rg (no ripgrep binary on PATH)"
    return 0
  fi
  local shim="$HOME/.local/bin/rg"
  if [[ -e "$shim" ]]; then
    say "rg shim already present"
    return 0
  fi
  mkdir -p "$HOME/.local/bin"
  cat > "$shim" <<'SH'
#!/bin/bash
# rg shim: Claude Code ships ripgrep as a shell function (exec -a rg <claude>),
# so process-spawning tools (rtk) see no `rg` on PATH. Mirror that fallback.
versions="$HOME/.local/share/claude/versions"
if [[ -d "$versions" ]]; then
  latest="$(ls -1 "$versions" | sort -V | tail -1)"
  if [[ -x "$versions/$latest" ]]; then
    exec -a rg "$versions/$latest" "$@"
  fi
fi
if [[ -x "$HOME/.local/bin/claude" ]]; then
  exec -a rg "$HOME/.local/bin/claude" "$@"
fi
echo "rg shim: no claude binary found to provide ripgrep" >&2
exit 127
SH
  chmod +x "$shim"
  say "rg shim installed at $shim (rtk needs a spawnable rg)"
}

install_rtk() {
  if command -v rtk >/dev/null 2>&1 && rtk --version >/dev/null 2>&1; then
    say "rtk $(rtk --version 2>/dev/null | awk '{print $2}') on PATH (working)"
  else
    # The npm wrapper is only a shim: it looks up a prebuilt platform package
    # (@terrain-ai/rtk-<os>-<arch>). Upstream publishes none for linux, so on
    # a Linux box the wrapper exits 1 with "no prebuilt binary" on every call
    # and the PreToolUse hook dies silently. The REAL upstream ships musl/gnu
    # tarballs — install the binary directly on linux, npm wrapper elsewhere.
    local arch="" asset=""
    case "$(uname -m)" in x86_64) arch=x86_64 ;; aarch64|arm64) arch=aarch64 ;; esac
    if [[ "$(uname -s)" == "Linux" && -n "$arch" ]] && ! command -v rtk >/dev/null 2>&1; then
      if command -v gh >/dev/null 2>&1; then
        local rel tag tmp_dir tmp
        rel=$(gh api repos/rtk-ai/rtk/releases/latest --jq .tag_name 2>/dev/null || true)
        tag="${rel:-v1.2.1}"
        tmp_dir="$(mktemp -d)"
        tmp="$tmp_dir/rtk.tar.gz"
        # --dry-run must not install: the preview prints the commands and the
        # temp dir is cleaned in every path (2026-12-18: a preview run left
        # rtk 1.4.0 installed for real).
        if [[ "$DRY_RUN" -eq 1 ]]; then
          rm -rf "$tmp_dir"
          echo "+ gh release download $tag --repo rtk-ai/rtk --pattern rtk-${arch}-unknown-linux-musl.tar.gz --dir <tmp>"
          echo "+ tar -xzf <tmp>/rtk-${arch}-unknown-linux-musl.tar.gz -C <tmp> rtk"
          echo "+ install -m 755 <tmp>/rtk $HOME/.local/bin/rtk"
        else
          if gh release download "$tag" --repo rtk-ai/rtk \
               --pattern "rtk-${arch}-unknown-linux-musl.tar.gz" \
               --dir "$tmp_dir" >/dev/null 2>&1 \
             && tar -xzf "$tmp" -C "$tmp_dir" rtk 2>/dev/null; then
            install -m 755 "$tmp_dir/rtk" "$HOME/.local/bin/rtk"
            say "rtk $(rtk --version 2>/dev/null | awk '{print $2}') installed from rtk-ai/rtk release (linux musl)"
          else
            warn "could not download rtk linux binary — falling back to the npm wrapper"
          fi
          rm -rf "$tmp_dir"
        fi
      fi
    fi
    if ! command -v npm >/dev/null 2>&1; then
      if command -v apt-get >/dev/null 2>&1 && sudo -n true 2>/dev/null; then
        run sudo env DEBIAN_FRONTEND=noninteractive apt-get install -y npm
      elif command -v brew >/dev/null 2>&1; then
        run brew install node
      else
        warn "rtk missing and npm unavailable — install Node.js/npm, then re-run"
        return
      fi
    fi
    if ! command -v npm >/dev/null 2>&1; then
      warn "npm still missing after install — rtk not installed"
      return
    fi
    if ! command -v rtk >/dev/null 2>&1; then
      run npm install -g @terrain-ai/rtk
    fi
    if ! rtk --version >/dev/null 2>&1; then
      warn "rtk on PATH is a non-working platform shim (no prebuilt binary for $(uname -s)-$(uname -m)) — rtk hook NOT wired"
      return
    fi
  fi

  if [[ "$BINARIES_ONLY" -eq 1 ]]; then return; fi
  if grep -q '"rtk hook claude"' "$SETTINGS" 2>/dev/null; then
    say "rtk hook configured"
    return
  fi
  if [[ ! -f "$CLAUDE_DIR/RTK.md" ]] && command -v rtk >/dev/null 2>&1; then
    run rtk init -g   # writes RTK.md and the @RTK.md import
  fi
  if [[ "$DRY_RUN" -eq 1 ]]; then
    echo "+ merge the rtk hook into $SETTINGS"
  else
    merge_rtk_hook
  fi
}

graphify_has_sql() {
  # The shim's shebang names the interpreter that owns the tool, so the check
  # works for pipx and `uv tool install` alike.
  local py
  py="$(head -1 "$(command -v graphify)" 2>/dev/null | sed 's/^#!//' | awk '{print $1}')"
  [ -n "$py" ] && [ -x "$py" ] && "$py" -c 'import tree_sitter_sql' 2>/dev/null
}

repair_graphify_sql() {
  if command -v pipx >/dev/null 2>&1 && pipx list 2>/dev/null | grep -q 'graphifyy'; then
    run pipx install --force "graphifyy[sql]"
  elif command -v uv >/dev/null 2>&1 && uv tool list 2>/dev/null | grep -q '^graphifyy'; then
    run uv tool install --force "graphifyy[sql]"
  else
    warn 'graphify lacks the SQL grammar and its installer is unknown; reinstall it with the sql extra (pipx or uv tool)'
  fi
}

install_graphify() {
  if ! command -v graphify >/dev/null 2>&1; then
    if ! command -v pipx >/dev/null 2>&1; then
      if command -v apt-get >/dev/null 2>&1 && sudo -n true 2>/dev/null; then
        run sudo env DEBIAN_FRONTEND=noninteractive apt-get install -y pipx
      elif command -v brew >/dev/null 2>&1; then
        run brew install pipx
      else
        warn "graphify needs pipx — install pipx (apt/brew) and re-run"
        return
      fi
    fi
    # The SQL grammar is an extra: without it every .sql file contributes
    # nothing to the graph (tree_sitter_sql missing).
    run pipx install "graphifyy[sql]"
  fi
  if ! command -v graphify >/dev/null 2>&1; then
    warn "graphify not on PATH — run: pipx ensurepath, then open a new shell"
    return
  fi
  if ! graphify_has_sql; then
    repair_graphify_sql
    graphify_has_sql || warn 'graphify still lacks the SQL grammar (SQL files index as empty otherwise)'
  fi
  if [[ "$BINARIES_ONLY" -eq 1 ]]; then return; fi
  if [[ -f "$CLAUDE_DIR/skills/graphify/SKILL.md" ]]; then
    say "graphify skill registered"
  else
    run graphify install
  fi
}

install_understand_anything() {
  local installed
  installed="$(claude plugin list --json 2>/dev/null \
    | python3 -c 'import json,sys; print("yes" if any(p["id"]=="understand-anything@understand-anything" for p in json.load(sys.stdin)) else "no")' \
    2>/dev/null || echo no)"
  if [[ "$installed" == "yes" ]]; then
    say "understand-anything plugin installed"
    return
  fi
  if ! claude plugin marketplace list --json 2>/dev/null | grep -q 'understand-anything'; then
    run claude plugin marketplace add Egonex-AI/Understand-Anything
  fi
  run claude plugin install understand-anything@understand-anything --scope user -y
}

install_claudectx() {
  # Context audit. Install only: `claudectx optimize --apply` rewrites
  # CLAUDE.md, .claudeignore and hooks — a human runs that, never the bootstrap.
  if command -v claudectx >/dev/null 2>&1; then
    say "claudectx $(claudectx --version 2>/dev/null | awk '{print $NF}') on PATH (working)"
    return
  fi
  if ! command -v npm >/dev/null 2>&1; then
    warn "claudectx needs npm — install Node.js/npm, then re-run"
    return
  fi
  run npm install -g claudectx
  [[ "$DRY_RUN" -eq 1 ]] && return
  command -v claudectx >/dev/null 2>&1 \
    || warn "claudectx not on PATH after install — check the npm global prefix"
}

install_ocr() {
  # `ocr`: deterministic file/rule selection (`ocr delegate`, LLM-free) plus
  # the agent review pipeline. Native review resolves its endpoint from the
  # Claude Code env (ANTHROPIC_BASE_URL/ANTHROPIC_AUTH_TOKEN) plus `--model`,
  # so it runs against the Ollama endpoint with no config file.
  if command -v ocr >/dev/null 2>&1; then
    local version
    # `ocr` is a generic name (Tesseract wrappers use it too): verify identity.
    # `|| true` keeps a foreign binary that rejects --version from aborting
    # the script under errexit/pipefail.
    version="$(ocr --version 2>&1 | head -1 || true)"
    [[ -n "$version" ]] || version="unrecognized --version output"
    if [[ "$version" == open-code-review* ]]; then
      say "ocr on PATH: $version"
      return
    fi
    warn "a different 'ocr' is on PATH ($version) — move it aside so Open Code Review wins"
    FAILED=1
    return
  fi
  # Source of truth is the Facta-Dev fork. Build it when a clone is present:
  # OCR_SRC, or the working-set layout beside this repo.
  local src candidate
  for candidate in "${OCR_SRC:-}" "$ROOT_DIR/../work/open-code-review" "$HOME/work/open-code-review"; do
    [[ -n "$candidate" && -f "$candidate/cmd/opencodereview/main.go" ]] && { src="$candidate"; break; }
  done
  if [[ -n "${src:-}" ]] && command -v go >/dev/null 2>&1; then
    run make -C "$src" build
    if [[ "$DRY_RUN" -eq 1 ]]; then
      echo "+ install -m 755 $src/dist/opencodereview \$HOME/.local/bin/ocr"
      return
    fi
    if [[ -x "$src/dist/opencodereview" ]]; then
      mkdir -p "$HOME/.local/bin"
      install -m 755 "$src/dist/opencodereview" "$HOME/.local/bin/ocr"
      if command -v ocr >/dev/null 2>&1; then
        say "ocr built from $src and installed to ~/.local/bin/ocr"
      else
        warn "ocr installed to ~/.local/bin but not on PATH — add ~/.local/bin to PATH"
        FAILED=1
      fi
      return
    fi
    warn "ocr: build produced no binary at $src/dist/opencodereview"
    FAILED=1
    return
  fi
  if [[ -n "${src:-}" ]]; then
    warn "ocr: $src needs Go — falling back to npm"
  fi
  # Fallback: the fork mirrors upstream 1:1, so the upstream npm package ships
  # the same CLI. Prefer a clone so the installed binary matches the source.
  if ! command -v npm >/dev/null 2>&1; then
    warn "ocr: no buildable clone and no npm — clone Facta-Dev/open-code-review and install Go or Node"
    return
  fi
  run npm install -g @alibaba-group/open-code-review
  [[ "$DRY_RUN" -eq 1 ]] && return
  # package.json declares {"bin":{"ocr":"bin/ocr.js"}}; verify, don't assume.
  if command -v ocr >/dev/null 2>&1; then
    say "ocr installed via npm"
  else
    warn "ocr not on PATH after install — check the npm global prefix"
    FAILED=1
  fi
}

install_codebase_memory() {
  # Overlaps CodeGraph (both build a code graph). Native release + one
  # mcpServers entry only: the plugin route clones the vendor's ~380 MB repo
  # (the marketplace clone times out on a first install), and the vendor's own
  # `install` wires hooks and instructions beyond the MCP server.
  if ! command -v codebase-memory-mcp >/dev/null 2>&1; then
    # Pinned: 0.13.0's -portable Linux builds are static (no glibc floor), so a
    # fresh Ubuntu 24.04 (glibc 2.39) boots them — the rolling non-portable
    # assets stopped at glibc 2.43 and silently failed to start. "latest" is
    # out: the version-echo below discarded stderr, so a dead binary printed
    # an empty version and the bootstrap stayed green.
    local cbm_version="0.13.0"
    local asset
    case "$(uname -s)-$(uname -m)" in
      Linux-x86_64)  asset="codebase-memory-mcp-linux-amd64-portable.tar.gz" ;;
      Linux-aarch64) asset="codebase-memory-mcp-linux-arm64-portable.tar.gz" ;;
      Darwin-x86_64) asset="codebase-memory-mcp-darwin-amd64.tar.gz" ;;
      Darwin-arm64)  asset="codebase-memory-mcp-darwin-arm64.tar.gz" ;;
      *) warn "codebase-memory: no prebuilt release for $(uname -s)-$(uname -m)"; return;;
    esac
    if [[ "$DRY_RUN" -eq 1 ]]; then
      echo "+ curl -fsSL https://github.com/DeusData/codebase-memory-mcp/releases/download/v$cbm_version/$asset | tar -xz -C \$HOME/.local/bin codebase-memory-mcp"
      echo "+ codebase-memory-mcp --version   # must answer, or the step fails"
      if [[ "$BINARIES_ONLY" -eq 1 ]]; then return; fi
      echo "+ merge mcpServers.codebase-memory-mcp (env CBM_STARTUP_TIMEOUT_MS=90000) into \$HOME/.claude.json"
      echo "+ set env.MCP_TIMEOUT=180000 in \$HOME/.claude/settings.json when absent"
      return
    fi
    local tmp_dir; tmp_dir="$(mktemp -d)"
    if curl -fsSL --max-time 600 \
         "https://github.com/DeusData/codebase-memory-mcp/releases/download/v$cbm_version/$asset" \
         -o "$tmp_dir/$asset" \
       && tar -xzf "$tmp_dir/$asset" -C "$tmp_dir" codebase-memory-mcp; then
      mkdir -p "$HOME/.local/bin"
      install -m 755 "$tmp_dir/codebase-memory-mcp" "$HOME/.local/bin/codebase-memory-mcp"
      rm -rf "$tmp_dir"
      local shown; shown="$(codebase-memory-mcp --version 2>/dev/null || true)"
      if [[ -n "$shown" ]]; then
        say "codebase-memory-mcp $shown installed"
      else
        warn "codebase-memory-mcp installed but does not answer --version — the MCP will not connect; failing the step"
        FAILED=1
      fi
    else
      rm -rf "$tmp_dir"
      warn "codebase-memory: release download failed (v$cbm_version $asset)"
      FAILED=1
      return
    fi
  fi
  if [[ "$BINARIES_ONLY" -eq 1 ]]; then return; fi
  local binpath
  binpath="$(command -v codebase-memory-mcp 2>/dev/null || true)"
  [[ -n "$binpath" ]] || binpath="$HOME/.local/bin/codebase-memory-mcp"
  if [[ ! -x "$binpath" ]]; then
    warn "codebase-memory: binary not executable at $binpath"
    FAILED=1
    return
  fi
  if [[ "$DRY_RUN" -eq 1 ]]; then
    echo "+ merge mcpServers.codebase-memory-mcp (env CBM_STARTUP_TIMEOUT_MS=90000) into \$HOME/.claude.json"
    echo "+ set env.MCP_TIMEOUT=180000 in \$HOME/.claude/settings.json when absent"
    return
  fi
  # The vendor release SHA-256-hashes its own 331 MB executable image on every
  # start before it opens the daemon socket (~8 s warm, ~25 s cold on a CPU
  # without SHA-NI), so Claude Code's default 30 s MCP deadline loses the race
  # (upstream: persist the fingerprint cache keyed by stat identity). Widen
  # both deadlines; the server's stays below Claude Code's so it never gives up
  # first. Existing MCP_TIMEOUT values are left alone.
  python3 - "$HOME/.claude.json" "$binpath" "$SETTINGS" <<'PY' || FAILED=1
import json, os, shutil, sys, time

cfg_path, binpath, settings_path = sys.argv[1], sys.argv[2], sys.argv[3]


def load(path):
    try:
        with open(path) as fh:
            return json.load(fh)
    except FileNotFoundError:
        return {}
    except (OSError, ValueError) as exc:
        sys.exit("install-ai-tools: ERROR — invalid %s: %s" % (path, exc))


def save(path, data):
    if os.path.exists(path):
        stamp = time.strftime("%Y%m%d-%H%M%SZ", time.gmtime())
        backup = os.path.join(os.path.expanduser("~/.claude/backups"),
                              "install-" + stamp, os.path.basename(path))
        os.makedirs(os.path.dirname(backup), exist_ok=True)
        shutil.copy2(path, backup)
    with open(path, "w") as fh:
        json.dump(data, fh, indent=2)
        fh.write("\n")


# MCP registration + the server's own admission deadline.
data = load(cfg_path)
servers = data.setdefault("mcpServers", {})
entry = servers.setdefault("codebase-memory-mcp", {})
if not isinstance(entry, dict):
    entry = {}
    servers["codebase-memory-mcp"] = entry
env = entry.get("env")
if not isinstance(env, dict):
    env = {}
    entry["env"] = env
changed = False
if entry.get("command") != binpath:
    entry["command"] = binpath
    changed = True
if not isinstance(entry.get("args"), list):
    entry["args"] = []
    changed = True
if env.get("CBM_STARTUP_TIMEOUT_MS") != "90000":
    env["CBM_STARTUP_TIMEOUT_MS"] = "90000"
    changed = True
if changed:
    save(cfg_path, data)
    print("install-ai-tools: registered mcpServers.codebase-memory-mcp (CBM_STARTUP_TIMEOUT_MS=90000)")
else:
    print("install-ai-tools: codebase-memory MCP already registered")

# Claude Code's MCP connect deadline (default 30000 ms).
settings = load(settings_path)
senv = settings.get("env")
if not isinstance(senv, dict):
    senv = {}
    settings["env"] = senv
if "MCP_TIMEOUT" not in senv:
    senv["MCP_TIMEOUT"] = "180000"
    save(settings_path, settings)
    os.chmod(settings_path, 0o600)
    print("install-ai-tools: env.MCP_TIMEOUT=180000 merged into %s" % settings_path)
elif senv.get("MCP_TIMEOUT") != "180000":
    print("install-ai-tools: MCP_TIMEOUT already %s (left as is)" % senv.get("MCP_TIMEOUT"))
else:
    print("install-ai-tools: MCP_TIMEOUT already 180000")
PY
  say "codebase-memory-mcp registered (MCP loads on the next session)"
}

install_codegraph() {
  if ! command -v codegraph >/dev/null 2>&1; then
    if [[ "$DRY_RUN" -eq 1 ]]; then
      echo "+ curl -fsSL https://raw.githubusercontent.com/colbymchenry/codegraph/main/install.sh | sh"
    else
      local tmp; tmp="$(mktemp)"
      if curl -fsSL --max-time 60 \
           https://raw.githubusercontent.com/colbymchenry/codegraph/main/install.sh \
           -o "$tmp" && sh "$tmp"; then
        rm -f "$tmp"
      else
        rm -f "$tmp"
        warn "codegraph: installer script download failed"
        FAILED=1
        return
      fi
    fi
  fi
  if ! command -v codegraph >/dev/null 2>&1; then
    [[ "$DRY_RUN" -eq 1 ]] || warn "codegraph not on PATH — add ~/.local/bin and re-run"
    return
  fi
  if [[ "$BINARIES_ONLY" -eq 1 ]]; then return; fi
  if python3 -c "import json,sys; d=json.load(open('$HOME/.claude.json')); sys.exit(0 if 'codegraph' in d.get('mcpServers',{}) else 1)" 2>/dev/null; then
    say "codegraph MCP wired"
  else
    run codegraph install --target=claude --location=global --yes
  fi
  # Gate: route source reads and symbol greps through the graph instead of
  # reading whole files. Shipped in kit/hooks, wired only where codegraph runs.
  if [[ "$DRY_RUN" -eq 1 ]]; then
    echo "+ cp -f $ROOT_DIR/kit/hooks/codegraph_gate.py $CLAUDE_DIR/hooks/"
    echo "+ merge the codegraph gate hook into $SETTINGS"
    return
  fi
  mkdir -p "$CLAUDE_DIR/hooks"
  if [[ -f "$ROOT_DIR/kit/hooks/codegraph_gate.py" ]]; then
    cp -f "$ROOT_DIR/kit/hooks/codegraph_gate.py" "$CLAUDE_DIR/hooks/codegraph_gate.py"
    chmod +x "$CLAUDE_DIR/hooks/codegraph_gate.py"
    say "install-codegraph: gate installed"
  else
    warn "install-codegraph: kit/hooks/codegraph_gate.py missing — gate not installed"
    FAILED=1
    return
  fi
  if grep -q 'codegraph_gate.py' "$SETTINGS" 2>/dev/null; then
    say "install-codegraph: gate hook already wired"
  else
    merge_codegraph_gate_hook
    say "install-codegraph: gate hook wired"
  fi
}

merge_hook() {
  # merge_hook <event> <matcher> <command> <script> <label>
  # Append a hook to settings.json; idempotent on the exact command string.
  # The hook script must exist before this runs — kit_check flags settings
  # hook commands that point at a missing file.
  local event="$1" matcher="$2" cmd="$3" script="$4" label="$5"
  python3 - "$SETTINGS" "$event" "$matcher" "$cmd" "$script" "$label" <<'PY' || FAILED=1
import json, os, shutil, sys, datetime, time
path, event, matcher, cmd, script, label = sys.argv[1:7]
try:
    with open(path) as fh:
        target = json.load(fh)
except FileNotFoundError:
    target = {}
except (OSError, ValueError) as exc:
    sys.exit("install-ai-tools: ERROR — invalid settings.json: %s" % exc)

groups = target.setdefault("hooks", {}).setdefault(event, [])
if any(entry.get("command") == cmd
       for group in groups if isinstance(group, dict)
       for entry in group.get("hooks", []) if isinstance(entry, dict)):
    print("install-ai-tools: %s hook already configured" % label)
    sys.exit(0)

if not os.path.exists(os.path.expanduser(script)):
    sys.exit("install-ai-tools: ERROR — %s missing; install the hook script "
             "before merging settings" % script)

group = {"hooks": [{"type": "command", "command": cmd}]}
if matcher:
    group["matcher"] = matcher
groups.append(group)
if os.path.exists(path):
    stamp = datetime.datetime.now(datetime.UTC).strftime("%Y%m%d-%H%M%SZ")
    backup = os.path.join(os.path.expanduser("~/.claude"), "backups",
                          "settings-pre-%s-%d.json" % (label, int(time.time())))
    os.makedirs(os.path.dirname(backup), exist_ok=True)
    shutil.copy2(path, backup)
    os.chmod(backup, 0o600)
with open(path, "w") as fh:
    json.dump(target, fh, indent=2)
    fh.write("\n")
print("install-ai-tools: merged the %s hook into %s" % (label, path))
PY
  [[ -f "$SETTINGS" ]] && chmod 600 "$SETTINGS" 2>/dev/null || true
}

merge_codegraph_gate_hook() {
  # Wire the codegraph gate: denies the first Read of an indexed file and the
  # first grep for an indexed symbol, pointing at `codegraph node`/`explore`.
  # Idempotent on the exact command; the script fails open when the index or
  # python3 is absent, so the hook is safe on any machine.
  python3 - "$SETTINGS" <<'PY' || FAILED=1
import json, os, shutil, sys, datetime, time
path = sys.argv[1]
cmd = "python3 " + os.path.expanduser("~/.claude/hooks/codegraph_gate.py")
try:
    with open(path) as fh:
        target = json.load(fh)
except FileNotFoundError:
    target = {}
except (OSError, ValueError) as exc:
    sys.exit("install-ai-tools: ERROR — invalid settings.json: %s" % exc)

groups = target.setdefault("hooks", {}).setdefault("PreToolUse", [])
if any(entry.get("command") == cmd
       for group in groups if isinstance(group, dict)
       for entry in group.get("hooks", []) if isinstance(entry, dict)):
    print("install-ai-tools: codegraph gate hook already configured")
    sys.exit(0)

if not os.path.exists(os.path.expanduser("~/.claude/hooks/codegraph_gate.py")):
    sys.exit("install-ai-tools: ERROR — ~/.claude/hooks/codegraph_gate.py missing; "
             "install the hook script before merging settings")

groups.append({"matcher": "Read|Bash",
               "hooks": [{"type": "command", "command": cmd}]})
if os.path.exists(path):
    stamp = datetime.datetime.now(datetime.UTC).strftime("%Y%m%d-%H%M%SZ")
    backup = os.path.join(os.path.expanduser("~/.claude"), "backups",
                          "settings-pre-codegraph-gate-%d.json" % int(time.time()))
    os.makedirs(os.path.dirname(backup), exist_ok=True)
    shutil.copy2(path, backup)
    os.chmod(backup, 0o600)
with open(path, "w") as fh:
    json.dump(target, fh, indent=2)
    fh.write("\n")
print("install-ai-tools: merged the codegraph gate hook into %s" % path)
PY
  [[ -f "$SETTINGS" ]] && chmod 600 "$SETTINGS" 2>/dev/null || true
}

# install_knowledge_sync — memory-first rule + post-edit codegraph/graphify sync hook.
install_knowledge_sync() {
  if [[ "$DRY_RUN" -eq 1 ]]; then
    echo "+ mkdir -p $CLAUDE_DIR/rules $CLAUDE_DIR/hooks"
    echo "+ cp -f $ROOT_DIR/kit/rules/memory-ops.md $CLAUDE_DIR/rules/"
    echo "+ cp -f $ROOT_DIR/scripts/hooks/knowledge-sync.sh $CLAUDE_DIR/hooks/"
    echo "+ merge the knowledge-sync hook into $SETTINGS"
    return
  fi
  mkdir -p "$CLAUDE_DIR/rules" "$CLAUDE_DIR/hooks"
  if [[ -f "$ROOT_DIR/kit/rules/memory-ops.md" ]]; then
    cp -f "$ROOT_DIR/kit/rules/memory-ops.md" "$CLAUDE_DIR/rules/memory-ops.md"
    say "install-knowledge-sync: rule installed"
  else
    warn "install-knowledge-sync: kit/rules/memory-ops.md missing — rule not installed"
    FAILED=1
  fi
  if [[ -f "$ROOT_DIR/scripts/hooks/knowledge-sync.sh" ]]; then
    cp -f "$ROOT_DIR/scripts/hooks/knowledge-sync.sh" "$CLAUDE_DIR/hooks/knowledge-sync.sh"
    chmod +x "$CLAUDE_DIR/hooks/knowledge-sync.sh"
    say "install-knowledge-sync: hook installed"
  else
    warn "install-knowledge-sync: scripts/hooks/knowledge-sync.sh missing — hook not installed"
    FAILED=1
  fi
  if grep -q '"bash .*hooks/knowledge-sync.sh"' "$SETTINGS" 2>/dev/null; then
    say "install-knowledge-sync: settings merged (already present)"
  else
    merge_hook PostToolUse "Write|Edit|MultiEdit|NotebookEdit" \
      "bash $CLAUDE_DIR/hooks/knowledge-sync.sh" "$CLAUDE_DIR/hooks/knowledge-sync.sh" knowledge-sync
    say "install-knowledge-sync: settings merged"
  fi
}

# install_cost_sync — Stop hook that bills each session's transcript into the
# repo's .claude/costs.json. Repo wiring is configure-repo.sh; this installs
# the user-scope copy and the Stop entry so the accounting is always on.
install_cost_sync() {
  if [[ "$DRY_RUN" -eq 1 ]]; then
    echo "+ mkdir -p $CLAUDE_DIR/hooks"
    echo "+ cp -f $ROOT_DIR/scripts/hooks/cost-sync.sh $CLAUDE_DIR/hooks/"
    echo "+ merge the cost-sync Stop hook into $SETTINGS"
    return
  fi
  mkdir -p "$CLAUDE_DIR/hooks"
  if [[ -f "$ROOT_DIR/scripts/hooks/cost-sync.sh" ]]; then
    cp -f "$ROOT_DIR/scripts/hooks/cost-sync.sh" "$CLAUDE_DIR/hooks/cost-sync.sh"
    chmod +x "$CLAUDE_DIR/hooks/cost-sync.sh"
    say "install-cost-sync: hook installed"
  else
    warn "install-cost-sync: scripts/hooks/cost-sync.sh missing — hook not installed"
    FAILED=1
    return
  fi
  if grep -q '"bash .*hooks/cost-sync.sh"' "$SETTINGS" 2>/dev/null; then
    say "install-cost-sync: settings merged (already present)"
  else
    merge_hook Stop "" "bash $CLAUDE_DIR/hooks/cost-sync.sh" "$CLAUDE_DIR/hooks/cost-sync.sh" cost-sync
    say "install-cost-sync: settings merged"
  fi
}

if [[ "$BINARIES_ONLY" -eq 1 ]]; then
  want rtk             && install_rtk
  want graphify        && install_graphify
  want codegraph       && install_codegraph
  want codebase-memory && install_codebase_memory
  want ocr             && install_ocr
  exit "$FAILED"
fi

want rtk                 && { install_rtk; ensure_rg_shim; }
want graphify            && install_graphify
want understand-anything && install_understand_anything
want codegraph           && install_codegraph
want claudectx           && install_claudectx
want codebase-memory     && install_codebase_memory
want ocr                 && install_ocr
want knowledge-sync      && install_knowledge_sync
want cost-sync           && install_cost_sync

exit "$FAILED"
