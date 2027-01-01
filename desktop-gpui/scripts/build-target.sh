#!/usr/bin/env bash
# build-target.sh — target-specific release build and artifact bundling.
#
# Builds the release binary for one OS/arch and stages the artifacts that
# the per-OS packaging definitions consume. It does NOT sign, notarize or
# publish: those are scripts/build-target.sh's successors in the release
# job, and the signing key never leaves the isolated CI job.
#
# Usage: bash scripts/build-target.sh <target-triple>
set -euo pipefail

TARGET="${1:-}"
if [[ -z "$TARGET" ]]; then
  echo "Usage: bash scripts/build-target.sh <target-triple>" >&2
  echo "  e.g. bash scripts/build-target.sh x86_64-unknown-linux-gnu" >&2
  exit 2
fi

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"

OUT_DIR="${OUT_DIR:-dist}"
VERSION="$(awk -F'"' '/^version = /{print $2; exit}' Cargo.toml)"

echo "build-target: building ${TARGET} (version ${VERSION})"

# The smoke binary has NO required-features, so it builds in the portable
# graph and the release matrix can prove the shipped artifact starts.
cargo build --release --workspace --target "$TARGET"

BIN_DIR="target/${TARGET}/release"
STAGE_DIR="${OUT_DIR}/${TARGET}"
mkdir -p "$STAGE_DIR"

# The main binary is behind the `ui` feature; on a runner without the
# platform libraries it is simply absent, and the smoke binary is the proof
# that the artifact starts.
for bin in gpui_app smoke; do
  if [[ -f "${BIN_DIR}/${bin}" ]]; then
    cp "${BIN_DIR}/${bin}" "$STAGE_DIR/"
    echo "build-target: staged ${bin}"
  fi
done

if [[ ! -f "${STAGE_DIR}/smoke" ]]; then
  echo "build-target: ERROR — the smoke binary was not produced for ${TARGET}." >&2
  exit 1
fi

# The smoke binary proves the artifact STARTS on this OS/arch. A binary that
# boots nowhere is a build log, not a release.
"${STAGE_DIR}/smoke"
echo "build-target: staged in ${STAGE_DIR}"
