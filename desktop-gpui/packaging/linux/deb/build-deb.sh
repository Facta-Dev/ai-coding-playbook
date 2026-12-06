#!/usr/bin/env bash
# deb/build-deb.sh — build the Debian package.
#
# The package carries the binary, the .desktop entry (which registers the
# deep-link scheme) and the icons. The version comes from the workspace
# manifest, so the package can never carry a version the binary does not.
#
# Usage: bash packaging/linux/deb/build-deb.sh <binary> [output-dir]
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
  echo "build-deb: ERROR — no such binary: ${BINARY}" >&2
  exit 1
fi

# The version lives in one place: the workspace manifest.
APP="$(awk -F'"' '/^name = "/{print $2; exit}' "${ROOT_DIR}/crates/gpui_app/Cargo.toml")"
APP="${APP//-/_}"
VERSION="$(awk -F'"' '/^version = /{print $2; exit}' "${ROOT_DIR}/Cargo.toml")"

STAGE="$(mktemp -d -t build-deb.XXXXXX)"
trap 'rm -rf "$STAGE"' EXIT

install -D -m 0755 "$BINARY" "${STAGE}/usr/bin/${APP}"
bash "${PACKAGING_DIR}/render.sh" "${SCRIPT_DIR}/app.desktop" "${STAGE}/usr/share/applications/${APP}.desktop"

mkdir -p "${STAGE}/DEBIAN"
bash "${PACKAGING_DIR}/render.sh" "${SCRIPT_DIR}/control" "${STAGE}/DEBIAN/control"
install -m 0755 "${SCRIPT_DIR}/postinst" "${STAGE}/DEBIAN/postinst"
install -m 0755 "${SCRIPT_DIR}/prerm" "${STAGE}/DEBIAN/prerm"

mkdir -p "${OUT_DIR}"
OUT="${OUT_DIR}/${APP}_${VERSION}_amd64.deb"

if command -v dpkg-deb >/dev/null 2>&1; then
  dpkg-deb --build --root-owner-group "$STAGE" "$OUT"
elif command -v fpm >/dev/null 2>&1; then
  fpm -s dir -t deb -n "$APP" -v "$VERSION" --deb-no-default-config-files \
    -C "${STAGE}" . "$OUT"
else
  echo "build-deb: ERROR — neither dpkg-deb nor fpm is available" >&2
  exit 1
fi

echo "build-deb: wrote ${OUT}"
