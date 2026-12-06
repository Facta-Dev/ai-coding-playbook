#!/usr/bin/env bash
# render.sh — substitute the packaging tokens into a template.
#
# The templates carry __APP__, __SCOPE__, __BUNDLE_ID__, __VERSION__,
# __SHA256__ and __UPGRADE_CODE__. This script is the ONE place the
# substitution happens, so the deep-link scheme the packaging registers and
# the executable name the application ships cannot drift.
#
# The product token comes from the renamed [[bin]] in
# crates/gpui_app/Cargo.toml — the same string the application uses.
# The version comes from the workspace manifest. The checksum is computed
# from the artifact itself.
#
# Usage: bash packaging/render.sh <template> <output> [artifact-to-hash]
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"

TEMPLATE="${1:-}"
OUTPUT="${2:-}"
ARTIFACT="${3:-}"

if [[ -z "$TEMPLATE" || -z "$OUTPUT" ]]; then
  echo "Usage: bash $0 <template> <output> [artifact-to-hash]" >&2
  exit 2
fi

if [[ ! -f "$TEMPLATE" ]]; then
  echo "render: ERROR — no such template: ${TEMPLATE}" >&2
  exit 1
fi

VERSION="$(awk -F'"' '/^version = /{print $2; exit}' "${ROOT_DIR}/Cargo.toml")"
APP="$(awk -F'"' '/^name = "/{print $2; exit}' "${ROOT_DIR}/crates/gpui_app/Cargo.toml")"
SCOPE="${SCOPE:-unknown}"

# The bundle id is the reverse-DNS form of the product token. The deep-link
# scheme is the product token itself, and the two are registered from the
# same string.
BUNDLE_ID="com.${SCOPE}.${APP}"

SHA256=""
if [[ -n "$ARTIFACT" && -f "$ARTIFACT" ]]; then
  SHA256="$(sha256sum "$ARTIFACT" | cut -d' ' -f1)"
fi

# The upgrade code identifies the product line across versions: it changes
# when the product is renamed, and NEVER between releases.
UPGRADE_CODE="${UPGRADE_CODE:-00000000-0000-0000-0000-000000000000}"

mkdir -p "$(dirname "$OUTPUT")"

sed \
  -e "s/__APP__/${APP}/g" \
  -e "s/__SCOPE__/${SCOPE}/g" \
  -e "s/__BUNDLE_ID__/${BUNDLE_ID}/g" \
  -e "s/__VERSION__/${VERSION}/g" \
  -e "s/__SHA256__/${SHA256}/g" \
  -e "s/__UPGRADE_CODE__/${UPGRADE_CODE}/g" \
  "$TEMPLATE" > "$OUTPUT"

echo "render: wrote ${OUTPUT} (__APP__=${APP} __VERSION__=${VERSION})"
