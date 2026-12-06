#!/usr/bin/env bash
# render-config.sh - render dist/config.json from config.template.json.
#
# Build once, configure at runtime: the SAME artifact is promoted across
# environments; only config.json differs. This script produces that file
# from the template plus the environment's inputs, validates it against the
# runtime-config schema, and FAILS CLOSED on a missing field, an invalid
# value, or a value that looks like a secret.
#
# Usage:
#   bash scripts/render-config.sh [environment]
#
#   environment  staging | production | preview (default: staging)
#
# Inputs (environment variables, or a per-environment file in
# config/env/<environment>.env when present):
#   API_BASE_URL       required - the backend base URL
#   REALTIME_URL       required - the realtime/websocket endpoint
#   FLAGS_URL          required - the feature-flags endpoint
#   TENANT_BRANDING    required - the tenant brand name
#   SENTRY_PUBLIC_DSN  optional - a PUBLIC DSN; empty means "no error
#                       reporting" (a secret here fails the run)
#   APP_VERSION        optional - defaults to the packaged version
#   GIT_COMMIT         optional - defaults to the packaged commit
#
# Exit 0 = rendered, 1 = failed closed.

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"

ENVIRONMENT="${1:-staging}"
TEMPLATE="config.template.json"
# OUT_DIR lets a caller (and the test suite) redirect the rendered file
# without touching the repository's own dist/.
OUT="${OUT_DIR:-dist}/config.json"

if [[ ! -f "$TEMPLATE" ]]; then
  echo "render-config: ERROR - $TEMPLATE not found." >&2
  exit 1
fi

# Per-environment overlay: config/env/<environment>.env, when it exists.
ENV_FILE="config/env/${ENVIRONMENT}.env"
if [[ -f "$ENV_FILE" ]]; then
  set -a
  # shellcheck disable=SC1090
  source "$ENV_FILE"
  set +a
  echo "render-config: loaded $ENV_FILE"
fi

fail() {
  echo "render-config: ERROR - $*" >&2
  echo "render-config: FAILED CLOSED - $OUT was NOT written." >&2
  exit 1
}

for required in API_BASE_URL REALTIME_URL FLAGS_URL TENANT_BRANDING; do
  [[ -n "${!required:-}" ]] || fail "$required is not set."
done

# A secret-shaped value is refused. The config is public: it ships to every
# browser.
for name in API_BASE_URL REALTIME_URL FLAGS_URL TENANT_BRANDING SENTRY_PUBLIC_DSN APP_VERSION GIT_COMMIT; do
  value="${!name:-}"
  [[ -n "$value" ]] || continue
  if printf '%s' "$value" | grep -Eq \
    -e '-----BEGIN [A-Z ]*PRIVATE KEY-----' \
    -e '\b(sk|pk|ghp|xox[baprs])[-_][A-Za-z0-9_-]{16,}' \
    -e '\bAKIA[0-9A-Z]{16}\b' \
    -e '\beyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\b'; then
    fail "$name looks like a secret. The runtime config is a public file."
  fi
done

# The URLs must be absolute http(s) URLs.
for name in API_BASE_URL REALTIME_URL FLAGS_URL; do
  value="${!name:-}"
  if ! printf '%s' "$value" | grep -Eq '^(https|wss)://[^[:space:]]+$'; then
    fail "$name must be an absolute http(s) or wss URL (got '$value')."
  fi
done

APP_VERSION="${APP_VERSION:-0.0.0}"
GIT_COMMIT="${GIT_COMMIT:-0000000}"
SENTRY_PUBLIC_DSN="${SENTRY_PUBLIC_DSN:-}"

mkdir -p "$(dirname "$OUT")"

# The template carries {{TOKEN}} placeholders. The substitution happens
# here, in the deploy step, never in the build.
node -e '
  const fs = require("node:fs");
  const [templatePath, outPath, environment] = process.argv.slice(1);
  const raw = fs.readFileSync(templatePath, "utf8");
  const values = {
    API_BASE_URL: process.env.API_BASE_URL,
    REALTIME_URL: process.env.REALTIME_URL,
    FLAGS_URL: process.env.FLAGS_URL,
    TENANT_BRANDING: process.env.TENANT_BRANDING,
    SENTRY_PUBLIC_DSN: process.env.SENTRY_PUBLIC_DSN || "",
    APP_VERSION: process.env.APP_VERSION || "0.0.0",
    GIT_COMMIT: process.env.GIT_COMMIT || "0000000",
  };
  let out = raw;
  for (const [key, value] of Object.entries(values)) {
    out = out.split("{{" + key + "}}").join(value);
  }
  const leftover = out.match(/\{\{[A-Z_]+\}\}/);
  if (leftover) {
    console.error("render-config: unsubstituted placeholder " + leftover[0]);
    process.exit(1);
  }
  let parsed;
  try {
    parsed = JSON.parse(out);
  } catch (cause) {
    console.error("render-config: rendered config is not valid JSON: " + String(cause));
    process.exit(1);
  }
  // The same strictness the browser loader applies (src/config.ts): unknown
  // keys are a failure, not a warning.
  const allowed = ["apiBaseUrl", "realtimeUrl", "flagsUrl", "tenantBranding", "sentryPublicDsn", "build"];
  const unknown = Object.keys(parsed).filter((k) => !allowed.includes(k));
  if (unknown.length > 0) {
    console.error("render-config: unknown config key(s): " + unknown.join(", "));
    process.exit(1);
  }
  const buildAllowed = ["version", "commit"];
  const unknownBuild = Object.keys(parsed.build || {}).filter((k) => !buildAllowed.includes(k));
  if (unknownBuild.length > 0) {
    console.error("render-config: unknown config.build key(s): " + unknownBuild.join(", "));
    process.exit(1);
  }
  fs.writeFileSync(outPath, JSON.stringify(parsed, null, 2) + "\n");
  console.log("render-config: rendered " + outPath + " (" + environment + ")");
' "$TEMPLATE" "$OUT" "$ENVIRONMENT"

echo "render-config: OK - $OUT written for $ENVIRONMENT."
exit 0
