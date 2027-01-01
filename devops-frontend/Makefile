# <app> - build, seal and verification targets.
#
# pnpm is the package manager and pnpm-lock.yaml is committed, so every
# install is a frozen one: `pnpm install --frozen-lockfile --ignore-scripts`.
# The lockfile carries no root package name, so scripts/rename.sh cannot
# invalidate it (ADR 0002).

PNPM ?= pnpm

.DEFAULT_GOAL := help
.PHONY: help install build seal render-config smoke deploy-frontend typecheck lint test evals format format-check verify ci clean

help: ## Show targets
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | awk 'BEGIN{FS=":.*?## "};{printf "  %-14s %s\n",$$1,$$2}'

install: ## Install dependencies (frozen lockfile)
	$(PNPM) install --frozen-lockfile --ignore-scripts

build: ## Bundle the SPA into dist/
	$(PNPM) run build

deploy-frontend: ## Build FRONTEND=../frontend into dist/ and seal it (ENV=staging)
	@test -n "$(FRONTEND)" || { echo "make: FRONTEND is required, e.g. make deploy-frontend FRONTEND=../frontend"; exit 2; }
	bash scripts/deploy-frontend.sh "$(FRONTEND)" $(if $(ENV),--env=$(ENV),)

seal: ## Seal the artifact (version.json, checksums, SBOM, secrets scan)
	bash scripts/seal-dist.sh

render-config: ## Render dist/config.json from config.template.json (ENV=staging)
	bash scripts/render-config.sh $(or $(ENV),staging)

smoke: ## Probe a deployed URL (BASE_URL=https://example.com)
	@test -n "$(BASE_URL)" || { echo "make: BASE_URL is required, e.g. make smoke BASE_URL=https://example.com"; exit 2; }
	bash scripts/smoke.sh --base-url $(BASE_URL)

typecheck: ## Type-check without emitting (tsc --noEmit)
	$(PNPM) run typecheck

lint: ## ESLint + the host-portability wall
	$(PNPM) run lint

test: ## Unit + architecture + script tests (vitest)
	$(PNPM) run test

evals: ## .claude contract evals (node --test)
	$(PNPM) run evals

format: ## Format the tree with prettier
	$(PNPM) run format

format-check: ## Fail on unformatted files
	$(PNPM) run format:check

verify: ## Template verification script (stages a renamed copy)
	$(PNPM) run verify

ci: ## The gate: typecheck + lint + test + build
	$(PNPM) run ci

clean: ## Remove the build output
	rm -rf dist
