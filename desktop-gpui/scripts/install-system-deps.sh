#!/usr/bin/env bash
# install-system-deps.sh — the exact system package set the `ui` feature
# needs, per distro, plus the pkg-config verification for each.
#
# The default gate does NOT need any of this: the portable crates compile
# and test with no platform libraries at all (ADR-0002). Only the `ui` gate
# does.
#
# Usage:
#   bash scripts/install-system-deps.sh            # print the instructions
#   bash scripts/install-system-deps.sh --install  # install them (needs root)
set -euo pipefail

INSTALL=0
[[ "${1:-}" == "--install" ]] && INSTALL=1

PKGS_DEBIAN=(
  libxkbcommon-x11-dev libxkbcommon-dev libx11-dev libxcb1-dev
  libxcb-randr0-dev libxcb-shape0-dev libxcb-xfixes0-dev
  libfontconfig1-dev libfreetype6-dev libwayland-dev wayland-protocols
  libvulkan-dev
)
PKGS_FEDORA=(
  libxkbcommon-x11-devel libxkbcommon-devel libX11-devel libxcb-devel
  libfontconfig-devel freetype-devel wayland-devel vulkan-loader-devel
  vulkan-headers
)
PKGS_MACOS=()
PKGS_WINDOWS=()

check_pkgs() {
  local ok=0
  for pkg in x11 xkbcommon xkbcommon-x11 wayland-client fontconfig freetype2; do
    if pkg-config --exists "$pkg" 2>/dev/null; then
      printf '  OK      %s\n' "$pkg"
    else
      printf '  MISSING %s\n' "$pkg"
      ok=1
    fi
  done
  return "$ok"
}

detect_distro() {
  if [[ -n "${WSL_DISTRO_NAME:-}" || -n "${WSL_INTEROP:-}" ]]; then
    echo "wsl"
  elif [[ "$(uname -s)" == "Darwin" ]]; then
    echo "macos"
  elif [[ "$(uname -s)" == "MINGW"* || "$(uname -s)" == "CYGWIN"* ]]; then
    echo "windows"
  elif [[ -r /etc/os-release ]]; then
    # shellcheck disable=SC1091
    . /etc/os-release
    case "${ID:-}" in
      debian|ubuntu) echo "debian" ;;
      fedora|rhel|centos) echo "fedora" ;;
      arch) echo "arch" ;;
      *) echo "unknown" ;;
    esac
  else
    echo "unknown"
  fi
}

DISTRO="$(detect_distro)"

echo "install-system-deps: the `ui` feature needs the platform dev libraries."
echo "install-system-deps: detected distro: ${DISTRO}"
echo

case "$DISTRO" in
  debian)
    echo "Debian / Ubuntu:"
    printf '  sudo apt-get update && sudo apt-get install -y %s\n' "${PKGS_DEBIAN[*]}"
    ;;
  fedora)
    echo "Fedora / RHEL:"
    printf '  sudo dnf install -y %s\n' "${PKGS_FEDORA[*]}"
    ;;
  arch)
    echo "Arch:"
    echo "  sudo pacman -S --needed libxkbcommon libx11 libxcb fontconfig freetype wayland vulkan-icd-loader"
    ;;
  macos)
    echo "macOS: nothing to install — the Xcode command line tools carry the frameworks."
    echo "  xcode-select --install"
    ;;
  windows)
    echo "Windows: nothing to install — the MSVC tools carry the DirectX and DirectWrite stacks."
    ;;
  wsl)
    echo "WSL: install the Linux packages inside the distribution; the Windows host does not provide them."
    printf '  sudo apt-get install -y %s\n' "${PKGS_DEBIAN[*]}"
    ;;
  *)
    echo "Unknown distro — install the equivalents of:"
    printf '  %s\n' "${PKGS_DEBIAN[*]}"
    ;;
esac

echo
echo "The xkbcommon-x11 entry is the DEV package: the runtime .so.0 is often"
echo "present, but the linker needs the -dev symlink."
echo

if [[ "$INSTALL" -eq 1 ]]; then
  case "$DISTRO" in
    debian|wsl)
      sudo apt-get update
      sudo apt-get install -y "${PKGS_DEBIAN[@]}"
      ;;
    fedora)
      sudo dnf install -y "${PKGS_FEDORA[@]}"
      ;;
    *)
      echo "install-system-deps: automatic install is not supported for ${DISTRO}." >&2
      exit 1
      ;;
  esac
fi

echo "pkg-config verification:"
if check_pkgs; then
  echo "  -> all present"
  exit 0
fi
echo "  -> something is missing; the UI gate will skip on a headless runner."
exit 0
