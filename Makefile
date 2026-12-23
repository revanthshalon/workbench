CARGO ?= cargo

.DEFAULT_GOAL := help
.PHONY: help build release run check fmt fmt-check lint fix test doc deny cov clean ci

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-10s\033[0m %s\n", $$1, $$2}'

build: ## Debug build of all crates
	$(CARGO) build --workspace --all-targets

release: ## Optimised release build
	$(CARGO) build --workspace --release

run: ## Run the CLI (pass args with ARGS="...")
	$(CARGO) run -p workbench-cli -- $(ARGS)

check: ## Type-check all crates
	$(CARGO) check --workspace --all-targets --all-features

fmt: ## Format code
	$(CARGO) fmt --all

fmt-check: ## Fail if code is not formatted
	$(CARGO) fmt --all -- --check

lint: ## Clippy with warnings as errors
	$(CARGO) clippy --workspace --all-targets --all-features -- -D warnings

fix: ## Auto-apply clippy suggestions
	$(CARGO) clippy --workspace --all-targets --all-features --fix --allow-dirty --allow-staged

test: ## Run all tests
	$(CARGO) test --workspace --all-features

doc: ## Build docs, warnings as errors
	RUSTDOCFLAGS="-D warnings" $(CARGO) doc --workspace --no-deps --all-features

deny: ## Licenses, advisories, bans, sources
	$(CARGO) deny check

cov: ## Coverage report (target/coverage)
	$(CARGO) tarpaulin

clean: ## Remove build artifacts
	$(CARGO) clean

ci: fmt-check lint test doc deny ## Everything CI runs
