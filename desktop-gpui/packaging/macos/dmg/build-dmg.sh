#!/usr/bin/env bash
# dmg/build-dmg.sh — build the macOS disk image.
#
# The DMG carries the signed .app and an Applications symlink, so a user
# can drag the app where it belongs. The image is built FROM the signed
# bundle — signing happens before this script runs, because an image built
# from an unsigned bundle ships an unsigned app.
#
# Usage: bash packaging/macos/dmg/build-dmg.sh <app-bundle> <output.dmg> [volume-name]
set -euo pipefail

APP_BUNDLE="${1:-}"
OUTPUT="${2:-}"
VOLUME_NAME="${3:-$(basename "${APP_BUNDLE%.app}")}"

if [[ -z "$APP_BUNDLE" || -z "$OUTPUT" ]]; then
  echo "Usage: bash $0 <app-bundle> <output.dmg> [volume-name]" >&2
  exit 2
fi

if [[ ! -d "$APP_BUNDLE" ]]; then
  echo "build-dmg: ERROR — no such bundle: ${APP_BUNDLE}" >&2
  exit 1
fi

STAGING="$(mktemp -d -t build-dmg.XXXXXX)"
trap 'rm -rf "$STAGING"' EXIT

cp -R "$APP_BUNDLE" "$STAGING/"
ln -s /Applications "$STAGING/Applications"

# The layout is fixed so the image looks the same on every build.
hdiutil create \
  -volname "$VOLUME_NAME" \
  -srcfolder "$STAGING" \
  -ov \
  -format UDZO \
  "$OUTPUT"

echo "build-dmg: wrote ${OUTPUT}"
