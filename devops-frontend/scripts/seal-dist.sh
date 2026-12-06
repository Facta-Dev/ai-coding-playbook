#!/usr/bin/env bash
# seal-dist.sh - seal the built artifact.
#
# Writes into dist/:
#   version.json        {version, commit, builtAt, assetsManifest, minApi}
#   checksums.sha256    one sha256 line per dist file (excluding itself)
#   sbom.cdx.json       a CycloneDX SBOM derived from pnpm-lock.yaml
#
# Then it runs a secrets scan over dist/ and exits NONZERO when a
# secret-shaped value is found. The scan is pattern-based: it is a RAIL,
# not SAST, and it will miss obfuscated or low-entropy secrets
# (PLAYBOOK_DEVOPS_FRONTEND 3.2; docs/02-build-and-seal.md).
#
# Pure bash + node stdlib. No network, no new dependency.
#
# Usage:
#   bash scripts/seal-dist.sh [--dist dist] [--version X.Y.Z] [--commit SHA]
#                              [--min-api X.Y.Z] [--skip-sbom]
#
# Exit 0 = sealed, 1 = failed (missing dist, secret found, write error).

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"

DIST="dist"
VERSION="${APP_VERSION:-0.0.0}"
COMMIT="${GIT_COMMIT:-0000000}"
MIN_API=""
SKIP_SBOM=0
ASSETS_MANIFEST=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dist) DIST="$2"; shift 2 ;;
    --version) VERSION="$2"; shift 2 ;;
    --commit) COMMIT="$2"; shift 2 ;;
    --min-api) MIN_API="$2"; shift 2 ;;
    --skip-sbom) SKIP_SBOM=1; shift ;;
    -h|--help) sed -n '2,/^$/p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "seal-dist: unknown arg '$1'" >&2; exit 1 ;;
  esac
done

if [[ ! -d "$DIST" ]]; then
  echo "seal-dist: ERROR - $DIST does not exist. Run the build first." >&2
  exit 1
fi

if [[ ! -f "$DIST/index.html" ]]; then
  echo "seal-dist: ERROR - $DIST/index.html is missing. The artifact is not a SPA build." >&2
  exit 1
fi

BUILT_AT="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"

# --- the private source maps -------------------------------------------------
# The build emits source maps so the error tracker can resolve a stack trace
# (PLAYBOOK_DEVOPS_FRONTEND 3.2), but they must NEVER be published. The seal
# moves them out of the artifact into a private sibling directory that the
# release job uploads to the tracker. A .map left inside dist/ is a BLOCK.
MAPS_DIR="${MAPS_DIR:-$(dirname "$DIST")/.source-maps}"
map_count="$(find "$DIST" -name '*.map' -type f 2>/dev/null | wc -l | tr -d ' ')"
if [[ "$map_count" != "0" ]]; then
  rm -rf "$MAPS_DIR"
  mkdir -p "$MAPS_DIR"
  while IFS= read -r map; do
    [[ -n "$map" ]] || continue
    rel="${map#"$DIST"/}"
    mkdir -p "$MAPS_DIR/$(dirname "$rel")"
    mv "$map" "$MAPS_DIR/$rel"
  done < <(find "$DIST" -name '*.map' -type f)
fi

# --- the asset manifest ------------------------------------------------------
# The sorted list of the hashed asset names. It is the map a rollback or an
# incident needs: "which chunks did this release publish?"
ASSETS_MANIFEST="$(cd "$DIST" && find assets -type f 2>/dev/null | LC_ALL=C sort | tr '\n' ',' | sed 's/,$//')"

# --- version.json ------------------------------------------------------------
node -e '
  const fs = require("node:fs");
  const [dist, version, commit, builtAt, manifest, minApi] = process.argv.slice(1);
  const out = {
    version,
    commit,
    builtAt,
    assetsManifest: manifest,
  };
  if (minApi) out.minApi = minApi;
  fs.writeFileSync(dist + "/version.json", JSON.stringify(out, null, 2) + "\n");
' "$DIST" "$VERSION" "$COMMIT" "$BUILT_AT" "$ASSETS_MANIFEST" "$MIN_API"

# --- sbom.cdx.json -----------------------------------------------------------
# A simplified CycloneDX 1.5 document derived from pnpm-lock.yaml. It is
# deterministic and offline: no new dependency, no registry call. It is NOT
# a full tool-generated SBOM - if your compliance regime needs one, swap in
# a pinned cyclonedx tool and say so in the release evidence.
if [[ "$SKIP_SBOM" -eq 0 ]]; then
  node -e '
    const fs = require("node:fs");
    const [dist, lockPath] = process.argv.slice(1);
    if (!fs.existsSync(lockPath)) {
      console.error("seal-dist: WARNING - " + lockPath + " not found; writing an empty SBOM.");
      fs.writeFileSync(
        dist + "/sbom.cdx.json",
        JSON.stringify({ bomFormat: "CycloneDX", specVersion: "1.5", version: 1, components: [] }, null, 2) + "\n",
      );
      process.exit(0);
    }
    const lines = fs.readFileSync(lockPath, "utf8").split("\n");
    const components = [];
    let inPackages = false;
    for (const line of lines) {
      if (line === "packages:") { inPackages = true; continue; }
      if (inPackages && line && !line.startsWith(" ")) { inPackages = false; }
      if (!inPackages) continue;
      const m = /^  ([^\s:][^:]*):\s*$/.exec(line);
      if (!m) continue;
      const name = m[1].replace(/^["'"'"']/, "").replace(/["'"'"']$/, "");
      if (!name) continue;
      components.push({
        type: "library",
        name,
        purl: "pkg:npm/" + name,
      });
    }
    const doc = {
      bomFormat: "CycloneDX",
      specVersion: "1.5",
      version: 1,
      metadata: {
        tools: [{ vendor: "ai-coding-playbook", name: "seal-dist.sh" }],
        component: { type: "application", name: process.env.APP_NAME || "app" },
      },
      components,
    };
    fs.writeFileSync(dist + "/sbom.cdx.json", JSON.stringify(doc, null, 2) + "\n");
  ' "$DIST" "$ROOT_DIR/pnpm-lock.yaml"
fi

# --- checksums.sha256 --------------------------------------------------------
# Every file in dist/, except the checksum file itself. Written LAST, so the
# manifest covers the version stamp and the SBOM too.
(cd "$DIST" && find . -type f ! -name 'checksums.sha256' -print0 |
  LC_ALL=C sort -z |
  xargs -0 -r sha256sum > checksums.sha256)

# --- the secrets scan --------------------------------------------------------
# High-signal credential shapes. The same rails as scripts/leak-guard.sh.
# It is a rail, not SAST: obfuscated or low-entropy secrets slip through.
SECRET_HITS="$(grep -rInE \
  -e '-----BEGIN (RSA |EC |OPENSSH |PRIVATE )?PRIVATE KEY-----' \
  -e '(password|passwd|secret|api_key|apikey|access_token|bearer)[[:space:]]*[:=][[:space:]]*["'"'"']?[A-Za-z0-9+/=_-]{16,}' \
  -e '\bAKIA[0-9A-Z]{16}\b' \
  -e '\bsk-[A-Za-z0-9_-]{20,}\b' \
  -e '\bghp_[A-Za-z0-9]{30,}\b' \
  --include='*' \
  "$DIST" 2>/dev/null || true)"

SECRET_HITS="$(printf '%s\n' "$SECRET_HITS" | grep -viE \
  -e 'secret-key-here' -e 'super-secret' -e 'example' -e 'placeholder' \
  -e 'redacted' -e 'change-me' -e 'your-' -e 'sample' -e 'default-secret' \
  2>/dev/null || true)"

if [[ -n "$SECRET_HITS" ]]; then
  echo "seal-dist: SECRET LEAK - a credential-shaped value was found in $DIST:" >&2
  printf '%s\n' "$SECRET_HITS" >&2
  echo "seal-dist: FAILED - the artifact was NOT sealed." >&2
  exit 1
fi

echo "seal-dist: sealed $DIST (version $VERSION, commit $COMMIT)."
echo "seal-dist:   version.json      written"
echo "seal-dist:   checksums.sha256  written"
[[ "$SKIP_SBOM" -eq 0 ]] && echo "seal-dist:   sbom.cdx.json     written"
if [[ "$map_count" != "0" ]]; then
  echo "seal-dist:   source maps       extracted to $MAPS_DIR (private, upload to the tracker)"
else
  echo "seal-dist:   source maps       none"
fi
echo "seal-dist:   secrets scan      clean"
exit 0
