SHELL := /bin/bash
.PHONY: help clean build test lint fmt doc doc-open bump

help:
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-15s\033[0m %s\n", $$1, $$2}'

clean: ## Clean the project using cargo
	cargo clean

build: ## Build the project using cargo
	cargo build

test: ## Run all unit, integration, and documentation tests
	cargo test

doc: ## Generate HTML documentation
	cargo doc --no-deps

doc-open: ## Generate and open HTML documentation
	cargo doc --no-deps --open

lint: ## Lint the project using cargo
	@rustup component add clippy 2> /dev/null
	cargo clippy

fmt: ## Format the project using cargo
	@rustup component add rustfmt 2> /dev/null
	cargo fmt

bump: ## Bump the version number
	@echo "Current version is $$(cargo pkgid | cut -d# -f2)"
	@read -r -p "Enter new version number: " version && \
	[[ $$version =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$$ ]] && \
	sed -i '' "s/^version = .*/version = \"$$version\"/" Cargo.toml
	@cargo check -q
	@echo "New version is $$(cargo pkgid | cut -d# -f2)"
