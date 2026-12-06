#!/usr/bin/env bash
# pkg/build-pkg.sh — build the macOS installer package.
#
# The package carries the signed .app and installs it into /Applications.
# It is the channel an enterprise fleet installs from, so the package script
# runs from the SIGNED bundle: a package built from an unsigned bundle
# ships an unsigned app.
#
# Usage: bash packaging/macos/pkg/build-pkg.sh <app-bundle> <output.pkg> [install-location]
set -euo pipefail

APP_BUNDLE="${1:-}"
OUTPUT="${2:-}"
INSTALL_LOCATION="${3:-/Applications}"

if [[ -z "$APP_BUNDLE" || -z "$OUTPUT" ]]; then
  echo "Usage: bash $0 <app-bundle> <output.pkg> [install-location]" >&2
  exit 2
fi

if [[ ! -d "$APP_BUNDLE" ]]; then
  echo "build-pkg: ERROR — no such bundle: ${APP_BUNDLE}" >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ENTITLEMENTS="${SCRIPT_DIR}/../Entitlements.plist"
STAGING="$(mktemp -d -t build-pkg.XXXXXX)"
trap 'rm -rf "$STAGING"' EXIT

# The distribution XML names the bundle. The bundle id here must be the
# one the Info.plist carries — the deep-link scheme is registered from the
# same product token, so the two cannot drift.
BUNDLE_ID="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "${APP_BUNDLE}/Contents/Info.plist")"

cat > "$STAGING/component.plist" <<'PLIST'
<?xml version="1.0" encoding="utf-8"?>
<plist version="1.0">
<dict>
    <key>BundleIsRelocatable</key>
    <true/>
</dict>
</plist>
PLIST

cat > "$STAGING/distribution.xml" <<XML
<?xml version="1.0" encoding="utf-8"?>
<installer-gui-script minSpecVersion="1">
    <pkg-ref id="${BUNDLE_ID}"/>
    <bundle-version>
        <bundle id="${BUNDLE_ID}" />
    </bundle-version>
    <choices>
        <choice id="default" visible="false">
            <pkg-ref id="${BUNDLE_ID}"/>
        </choice>
    </choices>
    <pkg-ref id="${BUNDLE_ID}" version="1.0.0" auth="root">#${INSTALL_LOCATION}</pkg-ref>
</installer-gui-script>
XML

pkgbuild \
  --root "$STAGING" \
  --component-plist "$STAGING/component.plist" \
  --install-location "$INSTALL_LOCATION" \
  "$OUTPUT"

echo "build-pkg: wrote ${OUTPUT} (entitlements: ${ENTITLEMENTS})"
