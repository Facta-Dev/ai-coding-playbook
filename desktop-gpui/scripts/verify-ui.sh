#!/usr/bin/env bash
# verify-ui.sh — the UI gate, the opt-in counterpart to verify-template.sh.
#
# The UI gate builds and tests the GPUI half of the kit. It needs:
#   - the platform dev libraries (pkg-config x11, xkbcommon, wayland-client,
#     fontconfig, freetype2, plus the libxkbcommon-x11 DEV symlink);
#   - a GPU-capable machine (the binary links without one, but panics at
#     runtime when the Vulkan device initialization fails).
#
# On a headless CI runner none of that is present, so this script SKIPS with
# exit 0 and an explicit message. It must never block the default gate.
#
# Usage: bash scripts/verify-ui.sh [--require]
#   --require  treat a missing prerequisite as a FAILURE (exit 1) instead of
#              a skip. Use it on the UI CI job, where the prerequisites are
#              installed and their absence is a real problem.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
REQUIRE=0
[[ "${1:-}" == "--require" ]] && REQUIRE=1

cd "$ROOT_DIR"

REQUIRED_PKGS=(x11 xkbcommon wayland-client fontconfig freetype2)
missing=()

for pkg in "${REQUIRED_PKGS[@]}"; do
  if ! pkg-config --exists "$pkg" 2>/dev/null; then
    missing+=("pkg-config:$pkg")
  fi
done

# The dev symlink is the one that bites: the runtime .so.0 is present on many
# boxes, but the linker needs the -dev symlink or the link fails with
# "unable to find library -lxkbcommon-x11".
if ! pkg-config --exists xkbcommon-x11 2>/dev/null; then
  missing+=("pkg-config:xkbcommon-x11")
fi

if [[ ${#missing[@]} -gt 0 ]]; then
  if [[ "$REQUIRE" -eq 1 ]]; then
    echo "verify-ui: FAIL — missing platform prerequisites:" >&2
    printf '  %s\n' "${missing[@]}" >&2
    echo "verify-ui: install them with: bash scripts/install-system-deps.sh" >&2
    exit 1
  fi
  echo "verify-ui: SKIP — the platform prerequisites are absent:"
  printf '  %s\n' "${missing[@]}"
  echo "verify-ui: the UI gate needs them; the default gate does not."
  exit 0
fi

echo "verify-ui: prerequisites OK — building and testing with --features ui"
cargo build --workspace --features ui
cargo test --workspace --features ui
echo "verify-ui: OK"
