#!/usr/bin/env bash
# appimage/build-appimage.sh — build the AppImage.
#
# The AppDir is assembled from the same .desktop entry the deb and the
# rpm install, so the deep-link scheme the app parses is the scheme every
# channel registers.
#
# Usage: bash packaging/linux/appimage/build-appimage.sh <binary> [output-dir]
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
  echo "build-appimage: ERROR — no such binary: ${BINARY}" >&2
  exit 1
fi

VERSION="$(awk -F'"' '/^version = /{print $2; exit}' "${ROOT_DIR}/Cargo.toml")"
APP="$(awk -F'"' '/^name = "/{print $2; exit}' "${ROOT_DIR}/crates/gpui_app/Cargo.toml")"

APPDIR="$(mktemp -d -t build-appimage.XXXXXX)"
trap 'rm -rf "$APPDIR"' EXIT

install -m 0755 "$BINARY" "${APPDIR}/${APP}"
install -m 0755 "${SCRIPT_DIR}/AppRun" "${APPDIR}/AppRun"
bash "${PACKAGING_DIR}/render.sh" "${SCRIPT_DIR}/app.desktop" "${APPDIR}/${APP}.desktop"

mkdir -p "${APPDIR}/usr/share/icons/hicolor/scalable/apps"
if [[ -f "${PACKAGING_DIR}/linux/deb/${APP}.svg" ]]; then
  install -m 0644 "${PACKAGING_DIR}/linux/deb/${APP}.svg" \
    "${APPDIR}/usr/share/icons/hicolor/scalable/apps/${APP}.svg"
fi

mkdir -p "${OUT_DIR}"
OUT="${OUT_DIR}/${APP}-${VERSION}-x86_64.AppImage"

if command -v appimagetool >/dev/null 2>&1; then
  appimagetool "$APPDIR" "$OUT"
elif command -v linuxdeploy >/dev/null 2>&1; then
  linuxdeploy --appdir "$APPDIR" --executable "$APP" --output appimage "$OUT"
else
  echo "build-appimage: ERROR — neither appimagetool nor linuxdeploy is available" >&2
  exit 1
fi

echo "build-appimage: wrote ${OUT}"
