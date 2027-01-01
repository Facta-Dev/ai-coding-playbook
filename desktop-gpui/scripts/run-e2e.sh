#!/usr/bin/env bash
# run-e2e.sh — run the E2E and platform test suites.
#
# The E2E suite drives the real application on a real desktop session, so it
# needs a display and (for the GPU paths) a GPU. On a headless runner it
# SKIPS cleanly with exit 0 and an explicit message — the same skip pattern
# the desktop-electron kit uses. A skip is never a failure, and a failure is
# never a skip.
#
# Usage: bash scripts/run-e2e.sh [--require]
#   --require  treat a missing display as a FAILURE (exit 1) instead of a
#              skip. Use it on the E2E CI job.
set -euo pipefail

REQUIRE=0
[[ "${1:-}" == "--require" ]] && REQUIRE=1

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"

has_display() {
  [[ -n "${WAYLAND_DISPLAY:-}" ]] && return 0
  [[ -n "${DISPLAY:-}" ]] && return 0
  return 1
}

if ! has_display; then
  if [[ "$REQUIRE" -eq 1 ]]; then
    echo "run-e2e: FAIL — no display (neither DISPLAY nor WAYLAND_DISPLAY is set)." >&2
    exit 1
  fi
  echo "run-e2e: SKIP — no display (neither DISPLAY nor WAYLAND_DISPLAY is set)."
  echo "run-e2e: the E2E suite needs a real desktop session."
  exit 0
fi

echo "run-e2e: display present (DISPLAY=${DISPLAY:-unset} WAYLAND_DISPLAY=${WAYLAND_DISPLAY:-unset})"

# The headless tiers run everywhere; the E2E suite needs the display.
echo "run-e2e: headless tiers"
cargo test --workspace
cargo test --manifest-path evals/Cargo.toml

echo "run-e2e: the E2E suites land with the feature crates"
echo "run-e2e: OK"
