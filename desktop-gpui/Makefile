# <app> — build and verification targets.
# The build/test/fmt tasks live in justfile (the Rust task runner); this
# Makefile exposes the two entry points the kit scripts and CI call by name.

.DEFAULT_GOAL := help
.PHONY: help ci evals verify ui fmt lint test

help: ## Show targets
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | awk 'BEGIN{FS=":.*?## "};{printf "  %-12s %s\n",$$1,$$2}'

ci: ## The gate: fmt + lint + check + tests + contract evals (just ci)
	just ci

evals: ## Native contract tests for the .claude layer (offline)
	just test-contracts

verify: ## Staged renamed copy + every gate run on it
	bash scripts/verify-template.sh

ui: ## The opt-in GPUI gate: build + test with --features ui
	bash scripts/verify-ui.sh

fmt: ## Format check
	just fmt-check

lint: ## Clippy with -D warnings
	just lint

test: ## The workspace tests
	just test
