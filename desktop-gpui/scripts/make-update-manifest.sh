#!/usr/bin/env bash
# make-update-manifest.sh — generate and Ed25519-sign the release manifest.
#
# The manifest is what the updater verifies before it downloads anything:
# the version, the channel, the minimum supported version, and per target the
# URL, the SHA-256 and the size. The signature covers the canonical bytes
# of the manifest; the updater checks the signature, then the hash, then
# the monotonicity, in that order.
#
# Usage: bash scripts/make-update-manifest.sh <manifest.json>
set -euo pipefail

MANIFEST="${1:-}"
if [[ -z "$MANIFEST" ]]; then
  echo "Usage: bash scripts/make-update-manifest.sh <manifest.json>" >&2
  exit 2
fi

if [[ ! -f "$MANIFEST" ]]; then
  echo "make-update-manifest: ERROR — no such file: ${MANIFEST}" >&2
  exit 1
fi

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"

# The manifest must be canonical before it is signed: the verifier hashes
# the exact bytes, so a re-serialised manifest would fail the check.
python3 - "$MANIFEST" <<'PY'
import json
import sys

path = sys.argv[1]
with open(path, encoding="utf-8") as handle:
    manifest = json.load(handle)

required = ["version", "channel", "minSupportedVersion", "artifacts"]
missing = [key for key in required if key not in manifest]
if missing:
    sys.exit(f"make-update-manifest: ERROR — the manifest is missing: {', '.join(missing)}")

for artifact in manifest["artifacts"]:
    for key in ("target", "url", "sha256", "size"):
        if key not in artifact:
            sys.exit(f"make-update-manifest: ERROR — an artifact is missing '{key}'")

print(f"make-update-manifest: {len(manifest['artifacts'])} artifact(s) declared")
PY

if [[ -z "${UPDATE_SIGNING_KEY:-}" ]]; then
  echo "make-update-manifest: ERROR — UPDATE_SIGNING_KEY is not set." >&2
  echo "make-update-manifest: the signing key comes from the CI secret store and never from disk." >&2
  exit 1
fi

if command -v cosign >/dev/null; then
  echo "make-update-manifest: signing with cosign (Ed25519)"
  cosign sign-blob --yes --key "$UPDATE_SIGNING_KEY" \
    --output-signature "${MANIFEST}.sig" \
    --output-certificate "${MANIFEST}.pem" \
    "$MANIFEST"
else
  echo "make-update-manifest: ERROR — cosign is not on PATH." >&2
  exit 1
fi

echo "make-update-manifest: wrote ${MANIFEST}.sig and ${MANIFEST}.pem"
