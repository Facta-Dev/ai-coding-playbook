#!/usr/bin/env bash
# sign-artifacts.sh — the OS-specific signing and notarization pipeline.
#
# The signing key never leaves the isolated CI job: this script reads it
# from the CI secret store and never writes it to disk. It signs the staged
# artifacts for one OS and, on macOS, notarizes and staples them.
#
# Usage: bash scripts/sign-artifacts.sh <windows|macos|linux> <artifact-dir>
set -euo pipefail

OS="${1:-}"
ARTIFACT_DIR="${2:-}"

if [[ -z "$OS" || -z "$ARTIFACT_DIR" ]]; then
  echo "Usage: bash scripts/sign-artifacts.sh <windows|macos|linux> <artifact-dir>" >&2
  exit 2
fi

if [[ ! -d "$ARTIFACT_DIR" ]]; then
  echo "sign-artifacts: ERROR — no such directory: ${ARTIFACT_DIR}" >&2
  exit 1
fi

case "$OS" in
  windows)
    # Authenticode, via the CI certificate store or the cloud signing service.
    command -v signtool >/dev/null || {
      echo "sign-artifacts: ERROR — signtool is not on PATH (Windows SDK)." >&2
      exit 1
    }
    for artifact in "$ARTIFACT_DIR"/*.exe; do
      [[ -f "$artifact" ]] || continue
      echo "sign-artifacts: signing $(basename "$artifact")"
      signtool sign /fd SHA256 /tr "$TIMESTAMP_URL" /td SHA256 \
        "$artifact" "$WINDOWS_CERT_PATH"
      signtool verify /pa "$artifact"
    done
    ;;
  macos)
    # Developer ID + hardened runtime, then notarize and staple.
    for artifact in "$ARTIFACT_DIR"/*.app "$ARTIFACT_DIR"/*.dmg; do
      [[ -e "$artifact" ]] || continue
      echo "sign-artifacts: signing $(basename "$artifact")"
      codesign --force --options runtime --timestamp \
        --sign "$APPLE_SIGNING_IDENTITY" "$artifact"
    done
    for artifact in "$ARTIFACT_DIR"/*.dmg; do
      [[ -f "$artifact" ]] || continue
      echo "sign-artifacts: notarizing $(basename "$artifact")"
      xcrun notarytool submit "$artifact" --keychain-profile "$NOTARY_PROFILE" --wait
      xcrun stapler staple "$artifact"
    done
    ;;
  linux)
    # The package repositories and the archives are signed with the release
    # key; the per-archive cosign signature is produced alongside.
    if command -v cosign >/dev/null; then
      for artifact in "$ARTIFACT_DIR"/*.tar.*; do
        [[ -f "$artifact" ]] || continue
        echo "sign-artifacts: cosign-signing $(basename "$artifact")"
        cosign sign-blob --yes --key-env-vars COSIGN_PRIVATE_KEY \
          --output-certificate "${artifact}.sig" "$artifact"
      done
    else
      echo "sign-artifacts: cosign is not on PATH — the repository signing is done by the packaging job."
    fi
    ;;
  *)
    echo "sign-artifacts: ERROR — unknown OS '${OS}' (expected windows, macos or linux)." >&2
    exit 2
    ;;
esac

echo "sign-artifacts: done for ${OS}"
