#!/usr/bin/env bash
# signing/sign-and-notarize.sh — sign the macOS bundle and the disk image.
#
# The order is fixed and it is not interchangeable:
#
#   1. sign the .app with the Developer ID identity + the hardened runtime
#   2. build the DMG from the SIGNED bundle
#   3. notarize the DMG with notarytool
#   4. staple the ticket to the DMG
#
# The KEY never leaves the isolated CI job: the identity comes from the
# secret store, and nothing is written to disk.
#
# Usage: bash packaging/macos/signing/sign-and-notarize.sh <app-bundle> [<dmg>]
set -euo pipefail

APP_BUNDLE="${1:-}"
DMG="${2:-}"

if [[ -z "$APP_BUNDLE" ]]; then
  echo "Usage: bash $0 <app-bundle> [<dmg>]" >&2
  exit 2
fi

# The identity comes from the CI secret store. There is no file to read.
: "${APPLE_SIGNING_IDENTITY:?APPLE_SIGNING_IDENTITY must be set (the CI secret store)}"

echo "sign-and-notarize: signing $(basename "$APP_BUNDLE")"
codesign \
  --force \
  --options runtime \
  --timestamp \
  --entitlements "$(cd "$(dirname "$0")/.." && pwd)/Entitlements.plist" \
  --sign "$APPLE_SIGNING_IDENTITY" \
  "$APP_BUNDLE"

# The signature is verified before it is notarized: an unverified bundle
# is not worth submitting.
codesign --verify --strict --verbose=2 "$APP_BUNDLE"

if [[ -n "$DMG" ]]; then
  if [[ ! -f "$DMG" ]]; then
    echo "sign-and-notarize: ERROR — no such image: ${DMG}" >&2
    exit 1
  fi
  echo "sign-and-notarize: signing $(basename "$DMG")"
  codesign \
    --force \
    --options runtime \
    --timestamp \
    --sign "$APPLE_SIGNING_IDENTITY" \
    "$DMG"

  : "${NOTARY_PROFILE:?NOTARY_PROFILE must be set (the CI secret store)}"
  echo "sign-and-notarize: notarizing $(basename "$DMG")"
  xcrun notarytool submit "$DMG" --keychain-profile "$NOTARY_PROFILE" --wait

  echo "sign-and-notarize: stapling $(basename "$DMG")"
  xcrun stapler staple "$DMG"
  xcrun stapler validate "$DMG"
fi

echo "sign-and-notarize: done"
