#!/usr/bin/env bash
# deploy-frontend.sh — build a frontend project and seal its dist as this
# kit's deployable artifact.
#
# The app build belongs to the frontend contract (PLAYBOOK_FRONTEND.md); this
# kit owns config.json, version.json, headers, the seal, the deploy and the
# rollback. One artifact, many environments: never rebuild per environment.
#
# Usage:
#   bash scripts/deploy-frontend.sh <frontend-repo> [--env=staging] [--dry-run]
#     <frontend-repo>  project with package.json and a build script
#     --env=NAME       config environment rendered by render-config.sh (default: staging)
#     --dry-run        print the commands, write nothing
#
# Exit 0 = built, copied, sealed and configured; 1 = bad usage or a step failed.

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
FRONTEND=""
ENV_NAME="staging"
DRY_RUN=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --env=*)   ENV_NAME="${1#--env=}"; shift;;
    --env)     ENV_NAME="${2:-}"; shift 2;;
    --dry-run) DRY_RUN=1; shift;;
    -h|--help) sed -n '2,/^$/p' "$0" | sed 's/^# \{0,1\}//'; exit 0;;
    -*)        echo "deploy-frontend: unknown arg '$1'" >&2; exit 1;;
    *)         FRONTEND="$1"; shift;;
  esac
done

[[ -n "$FRONTEND" ]] || { echo "deploy-frontend: frontend repo path required" >&2; exit 1; }
FRONTEND="$(cd "$FRONTEND" && pwd)" || { echo "deploy-frontend: no such directory: $FRONTEND" >&2; exit 1; }
[[ -f "$FRONTEND/package.json" ]] || { echo "deploy-frontend: $FRONTEND has no package.json" >&2; exit 1; }

run() {
  if [[ "$DRY_RUN" -eq 1 ]]; then
    echo "+ $*"
  else
    "$@"
  fi
}

echo "deploy-frontend: building $FRONTEND"
if [[ -f "$FRONTEND/package-lock.json" ]]; then
  run bash -lc "cd '$FRONTEND' && npm ci --ignore-scripts && npm run build"
elif [[ -f "$FRONTEND/pnpm-lock.yaml" ]]; then
  run bash -lc "cd '$FRONTEND' && pnpm install --frozen-lockfile --ignore-scripts && pnpm run build"
else
  run bash -lc "cd '$FRONTEND' && npm install --ignore-scripts && npm run build"
fi

if [[ "$DRY_RUN" -eq 1 ]]; then
  echo "+ rm -rf $ROOT_DIR/dist && cp -R $FRONTEND/dist $ROOT_DIR/dist"
  echo "+ bash $ROOT_DIR/scripts/seal-dist.sh"
  echo "+ bash $ROOT_DIR/scripts/render-config.sh $ENV_NAME"
  echo "deploy-frontend: dry run, nothing written"
  exit 0
fi

[[ -d "$FRONTEND/dist" ]] || { echo "deploy-frontend: $FRONTEND/dist missing after build" >&2; exit 1; }

echo "deploy-frontend: replacing $ROOT_DIR/dist with the app artifact"
if [[ "$DRY_RUN" -eq 1 ]]; then
  echo "+ rm -rf $ROOT_DIR/dist && cp -R $FRONTEND/dist $ROOT_DIR/dist"
else
  rm -rf "$ROOT_DIR/dist"
  cp -R "$FRONTEND/dist" "$ROOT_DIR/dist"
fi

echo "deploy-frontend: sealing and rendering config ($ENV_NAME)"
if [[ "$DRY_RUN" -eq 1 ]]; then
  echo "+ bash $ROOT_DIR/scripts/seal-dist.sh"
  echo "+ bash $ROOT_DIR/scripts/render-config.sh $ENV_NAME"
else
  bash "$ROOT_DIR/scripts/seal-dist.sh"
  bash "$ROOT_DIR/scripts/render-config.sh" "$ENV_NAME"
fi

echo "deploy-frontend: done. Probe with: make smoke BASE_URL=https://<host>"
