#!/usr/bin/env bash
# rpm/build-rpm.sh — build the RPM package.
#
# The spec file is the source of truth for the package layout; this script
# stages the files the spec expects and hands them to rpmbuild.
#
# Usage: bash packaging/linux/rpm/build-rpm.sh <binary> [output-dir]
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PACKAGING_DIR="$(cd "${SCRIPT_DIR}/../.." && pwd)"
ROOT_DIR="$(cd "${PACKAGING_DIR}/.." && pwd)"

BINARY="${1:-}"
OUT_DIR="${2:-${ROOT_DIR}/dist}"

if [[ -z "$BINARY" ]]; then
  echo "Usage: bash $0 <binary> [output-dir]" >&2
  exit 2
fi

if [[ ! -f "$BINARY" ]]; then
  echo "build-rpm: ERROR — no such binary: ${BINARY}" >&2
  exit 1
fi

if ! command -v rpmbuild >/dev/null 2>&1; then
  echo "build-rpm: ERROR — rpmbuild is not available" >&2
  exit 1
fi

VERSION="$(awk -F'"' '/^version = /{print $2; exit}' "${ROOT_DIR}/Cargo.toml")"
APP="$(awk -F'"' '/^name = "/{print $2; exit}' "${ROOT_DIR}/crates/gpui_app/Cargo.toml")"

STAGE="$(mktemp -d -t build-rpm.XXXXXX)"
trap 'rm -rf "$STAGE"' EXIT

install -m 0755 "$BINARY" "${STAGE}/${APP}"
bash "${PACKAGING_DIR}/render.sh" "${PACKAGING_DIR}/linux/deb/app.desktop" "${STAGE}/${APP}.desktop"
install -m 0644 "${PACKAGING_DIR}/linux/policy/policy.json" "${STAGE}/policy.json"

mkdir -p "${OUT_DIR}"
# The spec carries the tokens; render.sh substitutes them, so the package
# and the .desktop entry can never disagree about the product token.
bash "${PACKAGING_DIR}/render.sh" "${SCRIPT_DIR}/app.spec" "${STAGE}/app.spec"

rpmbuild -bb "${STAGE}/app.spec" --define "_topdir ${STAGE}/build" \
  --define "_rpmdir ${OUT_DIR}"

echo "build-rpm: wrote the RPM in ${OUT_DIR}"
