#!/usr/bin/env bash
# startup.sh — measure the startup budget.
#
# The budget is a wall-clock number, so it is measured by a script and not
# asserted by a Rust test. The budgets are the ones in docs/01:
#
#   Minimum   (< 4-core, integrated graphics)   startup < 2.0 s, idle RSS < 350 MB
#   Standard  (6-core, discrete GPU)             startup < 1.2 s, idle RSS < 250 MB
#   Enterprise (managed fleet, no discrete GPU)  startup < 2.5 s, idle RSS < 400 MB
#
# The fast paths are EXCLUDED from the startup budget: `--version`,
# `--help` and `--doctor` never open a window, so they measure the CLI,
# not the app.
#
# Usage: bash tests/_platform/perf/startup.sh --binary <path> [--profile <name>]
set -euo pipefail

BINARY=""
PROFILE="standard"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --binary) BINARY="${2:-}"; shift 2 ;;
    --profile) PROFILE="${2:-}"; shift 2 ;;
    -h|--help) sed -n '2,/^set -euo/p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "startup: unknown argument: $1" >&2; exit 2 ;;
  esac
done

if [[ -z "$BINARY" ]]; then
  echo "Usage: bash $0 --binary <path> [--profile minimum|standard|enterprise]" >&2
  exit 2
fi

if [[ ! -x "$BINARY" ]]; then
  echo "startup: ERROR — no such executable: ${BINARY}" >&2
  exit 1
fi

# The budgets, in seconds and in megabytes.
case "$PROFILE" in
  minimum)   MAX_STARTUP=2.0; MAX_RSS_MB=350 ;;
  standard)  MAX_STARTUP=1.2; MAX_RSS_MB=250 ;;
  enterprise) MAX_STARTUP=2.5; MAX_RSS_MB=400 ;;
  *) echo "startup: ERROR — unknown profile: ${PROFILE}" >&2; exit 2 ;;
esac

# The measurement needs a display: the app opens a window to be started.
# Without one the run is skipped, not failed — the perf job runs on a
# machine with a display, the default gate does not.
if [[ -z "${DISPLAY:-}" && -z "${WAYLAND_DISPLAY:-}" ]]; then
  echo "startup: SKIP — no display (the startup budget needs one)"
  exit 0
fi

START_NS="$(date +%s%N)"

# The app is launched with the GPU disabled when the profile says there is
# no discrete GPU: the enterprise profile is the software rasterizer.
ARGS=()
if [[ "$PROFILE" == "enterprise" ]]; then
  ARGS+=(--disable-gpu)
fi

"${BINARY}" "${ARGS[@]}" &
APP_PID=$!

# Wait for the window to be up: the process is running and it has a
# window. The budget is the time to that point.
DEADLINE=$((MAX_STARTUP * 2 + 2))
WINDOW_UP=0
for _ in $(seq 1 $((DEADLINE * 10))); do
  if ! kill -0 "$APP_PID" 2>/dev/null; then
    echo "startup: ERROR — the app exited before the window was up" >&2
    exit 1
  fi
  if command -v xdotool >/dev/null 2>&1 && xdotool search --name . getwindowname %@ 2>/dev/null | grep -q .; then
    WINDOW_UP=1
    break
  fi
  sleep 0.1
done

END_NS="$(date +%s%N)"
ELAPSED="$(awk -v a="$START_NS" -v b="$END_NS" 'BEGIN { printf "%.3f", (b - a) / 1000000000 }')"

if [[ "$WINDOW_UP" -eq 0 ]]; then
  echo "startup: ERROR — no window within ${DEADLINE}s (the app may have failed to start)" >&2
  kill "$APP_PID" 2>/dev/null || true
  exit 1
fi

# The idle resident set, one surface open and no traffic.
RSS_KB="$(awk '/VmRSS/ {print $2}' "/proc/${APP_PID}/status" 2>/dev/null || echo 0)"
RSS_MB="$(awk -v kb="$RSS_KB" 'BEGIN { printf "%.0f", kb / 1024 }')"

kill "$APP_PID" 2>/dev/null || true
wait "$APP_PID" 2>/dev/null || true

echo "startup: profile=${PROFILE} startup=${ELAPSED}s idle_rss=${RSS_MB}MB"

STATUS=0

if awk -v e="$ELAPSED" -v m="$MAX_STARTUP" 'BEGIN { exit !(e < m) }'; then
  echo "startup: OK — startup ${ELAPSED}s < ${MAX_STARTUP}s"
else
  echo "startup: FAIL — startup ${ELAPSED}s exceeds the ${MAX_STARTUP}s budget" >&2
  STATUS=1
fi

if awk -v r="$RSS_MB" -v m="$MAX_RSS_MB" 'BEGIN { exit !(r < m) }'; then
  echo "startup: OK — idle rss ${RSS_MB}MB < ${MAX_RSS_MB}MB"
else
  echo "startup: FAIL — idle rss ${RSS_MB}MB exceeds the ${MAX_RSS_MB}MB budget" >&2
  STATUS=1
fi

exit "$STATUS"
