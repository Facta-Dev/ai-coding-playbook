#!/usr/bin/env bash
# smoke.sh - probe a deployed URL.
#
# The gate that runs against a version's preview URL BEFORE the release is
# promoted (PLAYBOOK_DEVOPS_FRONTEND 8.1). It checks:
#
#   1. /                       returns 200 and an HTML document
#   2. /config.json            returns 200 and a JSON matching the schema
#   3. /version.json           returns 200 and a JSON with a version
#   4. /assets/*               carries an immutable cache header
#   5. security headers        present on the entrypoint
#   6. /.well-known/security.txt returns 200
#   7. an unknown deep path    falls back to index.html with 200
#
# Fails NONZERO on the first violation.
#
# Usage:
#   bash scripts/smoke.sh --base-url https://example.com
#
# Exit 0 = all probes passed, 1 = a probe failed, 2 = misuse.

set -euo pipefail

BASE_URL=""
ASSET_PATH=""

usage() {
  sed -n '2,/^$/p' "$0" | sed 's/^# \{0,1\}//'
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --base-url) BASE_URL="${2:-}"; shift 2 ;;
    --asset)    ASSET_PATH="${2:-}"; shift 2 ;;
    -h|--help)  usage; exit 0 ;;
    *) echo "smoke: unknown arg '$1'" >&2; exit 2 ;;
  esac
done

if [[ -z "$BASE_URL" ]]; then
  echo "smoke: ERROR - --base-url is required." >&2
  usage >&2
  exit 2
fi

BASE_URL="${BASE_URL%/}"

if ! command -v curl >/dev/null 2>&1; then
  echo "smoke: ERROR - curl is required on PATH." >&2
  exit 2
fi

failures=0

fail() {
  echo "smoke: FAIL - $*" >&2
  failures=$((failures + 1))
}

# probe <path> -> writes the body to $BODY_FILE and the status to $STATUS
BODY_FILE="$(mktemp)"
HEADERS_FILE="$(mktemp)"
trap 'rm -f "$BODY_FILE" "$HEADERS_FILE"' EXIT

probe() {
  local path="$1"
  local code
  code="$(curl -sS -o "$BODY_FILE" -D "$HEADERS_FILE" -w '%{http_code}' --max-time 20 "${BASE_URL}${path}" 2>/dev/null || echo "000")"
  STATUS="$code"
  [[ -n "$STATUS" ]] || STATUS="000"
}

header_value() {
  # header_value <name> - the last matching response header, lowercased name
  awk -v want="$(printf '%s' "$1" | tr 'A-Z' 'a-z')" '
    {
      line = $0
      sub(/\r$/, "", line)
      idx = index(line, ":")
      if (idx == 0) next
      name = tolower(substr(line, 1, idx - 1))
      if (name == want) {
        value = substr(line, idx + 1)
        sub(/^[[:space:]]+/, "", value)
        print value
      }
    }
  ' "$HEADERS_FILE" | tail -1
}

echo "smoke: probing $BASE_URL"

# --- 1. the entrypoint -------------------------------------------------------
probe "/"
if [[ "$STATUS" != "200" ]]; then
  fail "/ returned HTTP $STATUS (expected 200)"
elif ! grep -qi '<html' "$BODY_FILE"; then
  fail "/ did not return an HTML document"
fi

# --- 5. security headers on the entrypoint -----------------------------------
# The header check runs on the entrypoint response, so it must be re-probed
# after the body checks.
probe "/"
for header in "X-Content-Type-Options" "Referrer-Policy" "Content-Security-Policy"; do
  value="$(header_value "$header")"
  if [[ -z "$value" ]]; then
    fail "/ is missing the $header header"
  fi
done

# --- 2. the runtime config ---------------------------------------------------
probe "/config.json"
if [[ "$STATUS" != "200" ]]; then
  fail "/config.json returned HTTP $STATUS (expected 200)"
else
  # The same shape the browser parser accepts (src/config.ts): the four
  # required strings, the optional (possibly empty) public DSN, the build
  # identity and NO unknown key. A gate that is stricter than the parser
  # blocks a release the browser would have booted fine; one that is
  # looser ships a broken shell. Mirror the parser exactly.
  if ! node -e '
    const fs = require("node:fs");
    const raw = JSON.parse(fs.readFileSync(process.argv[1], "utf8"));
    const required = ["apiBaseUrl", "realtimeUrl", "flagsUrl", "tenantBranding"];
    for (const key of required) {
      if (typeof raw[key] !== "string" || raw[key].length === 0) {
        console.error("missing config field: " + key);
        process.exit(1);
      }
    }
    if (typeof raw.sentryPublicDsn !== "string") {
      console.error("missing config field: sentryPublicDsn");
      process.exit(1);
    }
    const allowed = ["apiBaseUrl", "realtimeUrl", "flagsUrl", "tenantBranding", "sentryPublicDsn", "build"];
    const unknown = Object.keys(raw).filter((key) => !allowed.includes(key));
    if (unknown.length > 0) {
      console.error("unknown config key(s): " + unknown.join(", "));
      process.exit(1);
    }
    const build = raw.build;
    if (!build || typeof build !== "object" || Array.isArray(build)) {
      console.error("missing config.build");
      process.exit(1);
    }
    for (const key of ["version", "commit"]) {
      if (typeof build[key] !== "string" || build[key].length === 0) {
        console.error("missing config.build." + key);
        process.exit(1);
      }
    }
  ' "$BODY_FILE" 2>/dev/null; then
    fail "/config.json is not a schema-valid runtime config"
  fi
fi

# --- 3. the version entrypoint ------------------------------------------------
probe "/version.json"
if [[ "$STATUS" != "200" ]]; then
  fail "/version.json returned HTTP $STATUS (expected 200)"
else
  if ! node -e '
    const fs = require("node:fs");
    const raw = JSON.parse(fs.readFileSync(process.argv[1], "utf8"));
    if (typeof raw.version !== "string" || raw.version.length === 0) {
      console.error("version.json has no version");
      process.exit(1);
    }
  ' "$BODY_FILE" 2>/dev/null; then
    fail "/version.json has no version field"
  fi
fi

# --- 4. the hashed assets carry an immutable cache header --------------------
if [[ -n "$ASSET_PATH" ]]; then
  probe "$ASSET_PATH"
  if [[ "$STATUS" != "200" ]]; then
    fail "$ASSET_PATH returned HTTP $STATUS (expected 200)"
  fi
  cache="$(header_value "Cache-Control")"
  if [[ "$cache" != *"immutable"* ]]; then
    fail "$ASSET_PATH does not carry an immutable cache header (got '$cache')"
  fi
else
  # No explicit asset: probe the entrypoint document for a hashed asset
  # reference and check that one.
  probe "/"
  asset="$(grep -oE '/assets/[A-Za-z0-9._-]+\.(js|css)' "$BODY_FILE" | head -1 || true)"
  if [[ -z "$asset" ]]; then
    fail "/ does not reference any /assets/* file; the artifact looks wrong"
  else
    probe "$asset"
    if [[ "$STATUS" != "200" ]]; then
      fail "$asset returned HTTP $STATUS (expected 200)"
    fi
    cache="$(header_value "Cache-Control")"
    if [[ "$cache" != *"immutable"* ]]; then
      fail "$asset does not carry an immutable cache header (got '$cache')"
    fi
  fi
fi

# --- 6. the security policy --------------------------------------------------
probe "/.well-known/security.txt"
if [[ "$STATUS" != "200" ]]; then
  fail "/.well-known/security.txt returned HTTP $STATUS (expected 200)"
fi

# --- 7. the SPA fallback -----------------------------------------------------
probe "/this/deep/path/does/not/exist-9f3a"
if [[ "$STATUS" != "200" ]]; then
  fail "an unknown deep path returned HTTP $STATUS (expected the SPA fallback 200)"
elif ! grep -qi '<html' "$BODY_FILE"; then
  fail "an unknown deep path did not fall back to index.html"
fi

if [[ "$failures" -gt 0 ]]; then
  echo "smoke: FAILED - $failures probe(s) failed against $BASE_URL." >&2
  exit 1
fi

echo "smoke: OK - all probes passed against $BASE_URL."
exit 0
