# Convenience targets for the Dioxus + Axum demo workspace.
# `make` or `make help` lists everything available.

.DEFAULT_GOAL := help

.PHONY: help serve slides

help: ## Show available targets
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) \
		| awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-8s\033[0m %s\n", $$1, $$2}'

serve: ## Run the Dioxus app on 0.0.0.0
	dx serve --package app --addr 0.0.0.0

slides: ## Generate the standalone HTML slides from slides/slides.md
	npx --yes @marp-team/marp-cli@latest slides/slides.md -o slides/slides.html
