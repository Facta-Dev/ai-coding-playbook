#!/usr/bin/env bash
# verify-template.sh — smoke-test the <app> GPUI desktop template end to end.
#
# The skeleton ships with literal <app>/<APP>/<scope> placeholders, so the
# gates cannot run as shipped. This script stages a throwaway copy of the
# template in a temp dir, renames it via scripts/rename.sh (example values),
# then runs the template's own gates on the instantiated copy: the placeholder
# leak guard, the three .claude linters, the instruction budget, a shell
# syntax sweep, the cargo gates (fmt, clippy, test) and the native contract
# evals. The real working tree is never mutated. Exits nonzero if any stage
# fails. Idempotent.
#
# The `ui` GATE IS NOT PART OF THIS SCRIPT: it needs the platform dev libs
# (libxkbcommon-x11-dev, libx11-dev, ...) and a GPU-capable machine, so it
# lives in its own script — scripts/verify-ui.sh — and never blocks a
# headless CI runner.
#
# NOTE ON FEATURES: the cargo stages below deliberately do NOT pass
# --all-features. `--all-features` pulls gpui into the dependency graph,
# which needs the platform libs and adds ~7 minutes to the gate. The `ui`
# feature is exercised by the separate `ui` recipes (see ADR-0002).
#
# Usage: bash scripts/verify-template.sh
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
EXAMPLE_APP="exampletool"
EXAMPLE_SCOPE="factadev"

for tool in cargo rustc tar python3; do
  command -v "$tool" >/dev/null || {
    echo "verify-template: $tool is required on PATH" >&2
    exit 1
  }
done

TMP="$(mktemp -d -t verify-template.XXXXXX)"
trap 'rm -rf "$TMP"' EXIT

# The staged copy MUST build in its own target dir. Without this, a caller
# that exports CARGO_TARGET_DIR (a shared build cache) makes the staged
# copy and the real tree collide on one target dir: the staged build
# overwrites the real tree's test binaries, and the real tree's own
# `cargo test` then runs a binary compiled against the staged (renamed)
# sources — which resolves CARGO_MANIFEST_DIR to a directory that no longer
# exists, so every architecture test fails on a missing manifest.
export CARGO_TARGET_DIR="$TMP/target"

failures=0

# stage runs one named stage inside the staged copy and prints exactly one
# PASS/FAIL line for it. A failing stage does not abort the run: the point is
# to report every broken gate in one pass.
stage() {
  local name="$1"
  shift
  if (cd "$TMP" && "$@"); then
    echo "PASS  $name"
  else
    echo "FAIL  $name" >&2
    failures=$((failures + 1))
  fi
}

# shell_syntax runs bash -n over every shell script of the staged copy.
shell_syntax() {
  find . -type f -name '*.sh' -not -path './target/*' -not -path '*/target/*' -print0 |
    xargs -0 -r -n1 bash -n
}

echo "verify-template: staging $TMP"
(cd "$ROOT_DIR" && tar cf - \
  --exclude='./.git' \
  --exclude='./target' \
  --exclude='*/target' \
  --exclude='./node_modules' \
  .) | (cd "$TMP" && tar xf -)

stage "rename" bash scripts/rename.sh "$EXAMPLE_APP" "$EXAMPLE_SCOPE"

stage "leak-guard (placeholders)" bash scripts/leak-guard.sh --placeholders-only

stage "lint-agents" bash scripts/lint-agents.sh
stage "lint-skills" bash scripts/lint-skills.sh
stage "lint-commands" bash scripts/lint-commands.sh

stage "instruction-budget" bash scripts/instruction-budget.sh

stage "bash -n (shell scripts)" shell_syntax

stage "cargo fmt" cargo fmt --all -- --check
stage "cargo clippy" cargo clippy --workspace --all-targets -- -D warnings
stage "cargo check" cargo check --workspace --all-targets
stage "cargo test" cargo test --workspace

# evals/ is a standalone workspace, so the workspace-wide fmt/clippy above
# skip it. Gate it separately, exactly as the CI lanes do.
stage "cargo fmt (evals)" cargo fmt --manifest-path evals/Cargo.toml -- --check
stage "cargo clippy (evals)" cargo clippy --manifest-path evals/Cargo.toml --all-targets -- -D warnings

# The contract evals run on the RENAMED copy: the rename-state sweep only
# activates once the crate manifests carry the substituted name.
stage "evals (cargo test)" cargo test --manifest-path evals/Cargo.toml

# run-live.sh must be a no-op without EVALS=1 — it costs API budget and needs
# a live claude CLI, neither of which belongs in the default gate.
stage "run-live no-op guard" bash -c "bash evals/run-live.sh"

if [[ $failures -gt 0 ]]; then
  echo "verify-template: FAIL — $failures stage(s) failed." >&2
  exit 1
fi

echo "verify-template: OK (temp copy discarded; the working tree was never mutated)."
