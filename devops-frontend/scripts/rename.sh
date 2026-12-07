#!/usr/bin/env bash
# rename.sh - substitute the <app>/<APP>/<scope> placeholders across the
# skeleton (TEXT ONLY: it never generates or deletes a lockfile).
#
# Usage: bash scripts/rename.sh <new-app-slug> <new-org-scope>
#   <new-app-slug>  replaces <app>  (lowercase slug, e.g. mycompany)
#   <new-org-scope> replaces <scope> (org/repo scope, e.g. acme)
#
# Notes:
#   - <APP> (uppercase) lands in env-var prefixes and display names only.
#   - Substitution order is <scope> -> <APP> -> <app>: the package name
#     "@<scope>/<app>-evals" becomes "@acme/mycompany-evals" in one pass,
#     without partial-token overlap.
#   - pnpm-lock.yaml is NEVER deleted and NEVER regenerated. A pnpm v9
#     lockfile carries no root package name, so the rename cannot
#     invalidate it and `pnpm install --frozen-lockfile` keeps working on
#     the renamed copy (ADR 0002). The npm sibling kits delete
#     package-lock.json because npm's lockfile embeds the name.
#   - scripts/*.sh are EXCLUDED: they are the template machinery and keep
#     their literal placeholder patterns so the gates keep working post-rename.
#   - evals/fixtures/* are EXCLUDED: frozen test data whose deliberate residual
#     <app> tokens exercise the evals leak detector (evals/contracts.test.mjs
#     asserts the validator still rejects them); rewriting them would defuse the test.
#   - evals/contracts.test.mjs + evals/run-live.sh carry no placeholders;
#     evals/package.json IS rewritten (its name is @<scope>/<app>-evals - the
#     rename-state marker read by the post-rename sweep in contracts.test.mjs).
#   - public/_headers and the deploy/ recipes keep their host placeholders
#     (api.example.com, digests, account ids): they are NOT the three
#     substitution tokens, so a consumer can ship them by accident. The
#     docs say so explicitly; only the three tokens are rewritten.
#   - Text rewrites only; no directory renames.

set -euo pipefail

# BSD sed (macOS) requires an explicit backup suffix for -i; GNU sed does not.
sed_i() {
  if sed --version >/dev/null 2>&1; then sed -i "$@"; else sed -i '' "$@"; fi
}

if [[ $# -ne 2 ]]; then
  echo "Usage: bash scripts/rename.sh <new-app-slug> <new-org-scope>" >&2
  echo "  e.g. bash scripts/rename.sh mycompany acme" >&2
  exit 1
fi

NEW_APP="$1"
NEW_SCOPE="$2"
NEW_APP_UPPER="$(echo "$NEW_APP" | tr '[:lower:]' '[:upper:]')"
ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"

echo "rename: <scope> -> ${NEW_SCOPE}  <APP> -> ${NEW_APP_UPPER}  <app> -> ${NEW_APP}"

cd "$ROOT_DIR"
files=$(find . \
  -type f \
  -not -path './.git/*' \
  -not -path '*/node_modules/*' \
  -not -path './dist/*' \
  -not -path './scripts/*' \
  -not -path './evals/fixtures/*' \
  -not -name 'pnpm-lock.yaml' \
  -not -name '*.png' -not -name '*.jpg' -not -name '*.ico' \
  -not -name '*.woff' -not -name '*.woff2' -not -name '*.ttf' \
  | sort)

for f in $files; do
  if grep -qE '<app>|<APP>|<scope>' "$f" 2>/dev/null; then
    sed_i \
      -e "s/<scope>/${NEW_SCOPE}/g" \
      -e "s/<APP>/${NEW_APP_UPPER}/g" \
      -e "s/<app>/${NEW_APP}/g" \
      "$f"
    echo "  patched: $f"
  fi
done

echo "rename: done. Next: pnpm install --frozen-lockfile --ignore-scripts && make ci"
