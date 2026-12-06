#!/usr/bin/env bash
# ci-check.sh — the default gate as a single shell entry point.
#
# The script the CI job and `make ci` call by name. It runs the portable
# gate only: the `ui` feature is NEVER enabled here, because it needs the
# platform dev libraries and a GPU (ADR-0002). The UI gate lives in
# scripts/verify-ui.sh and runs in its own CI job.
#
# Usage: bash scripts/ci-check.sh
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"

echo "ci-check: fmt"
cargo fmt --all -- --check
cargo fmt --manifest-path evals/Cargo.toml -- --check

echo "ci-check: clippy"
# NOTE: no --all-features. It would pull gpui into the graph and break the
# headless gate (ADR-0002).
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --manifest-path evals/Cargo.toml --all-targets -- -D warnings

echo "ci-check: check"
cargo check --workspace --all-targets

echo "ci-check: test"
cargo test --workspace

echo "ci-check: contract evals"
cargo test --manifest-path evals/Cargo.toml

echo "ci-check: OK"
