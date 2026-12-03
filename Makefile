.PHONY: check ci fmt clippy feature-check parity-check test hygiene dependency-policy packaging-check catalog-sync catalog-verify catalog-freshness producer-drift release-check release-candidate-check docs-check release-build publish-check bench-check fuzz-smoke live-smoke live-mcp-smoke live-release-smoke bot-challenge-sweep browser-memory-check eval-tool-surface eval-retrieval-quality native-forge-smoke-github native-forge-smoke-gitlab native-forge-smoke-codeberg native-forge-smoke-gitea native-forge-smoke-all

check: fmt clippy feature-check parity-check test hygiene dependency-policy packaging-check

ci: check

fmt:
	cargo fmt --check

clippy:
	cargo clippy --locked --all-targets --all-features -- -D warnings

feature-check:
	cargo check --locked --no-default-features

# The default feature set is what ships, so the feature-off half of
# tests/documents.rs would otherwise only ever run by hand.
parity-check:
	cargo test --locked --no-default-features --test documents
	cargo test --locked --no-default-features --test mcp_schema_slimming -- build_variant

test:
	cargo test --locked --all-features

hygiene:
	./packaging/check-repo-hygiene.sh

dependency-policy:
	./packaging/check-dependency-policy.sh

packaging-check:
	./packaging/check-contract.sh

# Maintainer action, never part of `check`: fetches models.dev and OpenRouter,
# merges them into the manifest, and regenerates the coverage table. Review the
# diff; the eleven hand-verified rows are preserved and cannot be changed here.
catalog-sync:
	python3 packaging/sync-knowledge-cutoffs.py

# Offline: re-renders the manifest and the coverage table from the checked-in
# bytes and fails on any difference. The packaging check invokes this target.
catalog-verify:
	python3 packaging/sync-knowledge-cutoffs.py --check

# Verifies the checked-in release workflow is exactly what the Eggpack
# producer authority renders. Needs the pinned eggpack CLI; CI runs the same
# check in .github/workflows/release-drift.yml. Deliberately outside `check`
# so the routine local gate stays network-free and toolchain-free.
producer-drift:
	python3 packaging/gen-release-workflow-shape.py
	eggpack ci generate \
		--workflow-shape release/eggpack/workflow-shape.json \
		--contract release/eggpack/distribution.toml \
		--github-policy release/eggpack/github-policy.json \
		--output .github/workflows/release-eggpack.yml
	eggpack ci check \
		--workflow-shape release/eggpack/workflow-shape.json \
		--contract release/eggpack/distribution.toml \
		--github-policy release/eggpack/github-policy.json \
		--workflow .github/workflows/release-eggpack.yml
	git diff --exit-code -- release/eggpack .github/workflows/release-eggpack.yml

release-check: check release-candidate-check catalog-freshness docs-check release-build publish-check

release-candidate-check:
	./packaging/release-validate.sh candidate

# The catalog is the only thing standing between an agent and a wrong temporal
# claim, and a stale one is worse than an empty one because it looks current.
catalog-freshness:
	python3 packaging/check-catalog-freshness.py

docs-check:
	RUSTDOCFLAGS="-D warnings" cargo doc --locked --all-features --no-deps

release-build:
	cargo build --locked --release

publish-check:
	cargo publish --dry-run --locked

bench-check:
	cargo bench --locked --all-features --bench perf --no-run

fuzz-smoke:
	cd fuzz && cargo fuzz run validate_url -- -max_total_time=60
	cd fuzz && cargo fuzz run sanitize_pipeline -- -max_total_time=60
	cd fuzz && cargo fuzz run bounded_response_reader -- -max_total_time=60
	cd fuzz && cargo fuzz run dependency_parse -- -max_total_time=60

live-smoke:
	cargo test --features live-smoke --test corpus_runner -- --ignored

live-mcp-smoke:
	cargo test --locked --features live-mcp-smoke --test mcp_http live_canonical_tools_and_aliases_work_over_mcp_http -- --ignored --nocapture

live-release-smoke:
	cargo test --release --locked --features live-mcp-smoke --test mcp_http live_canonical_tools_and_aliases_work_over_mcp_http -- --ignored --nocapture

# Diagnostic only. The sweep is never part of `check` and never runs in CI.
# REPORT must name a path outside the repository; the suite refuses a path inside it.
bot-challenge-sweep:
	EGGSEARCH_BOT_SWEEP_REPORT=$(REPORT) EGGSEARCH_BOT_SWEEP_EGRESS_CLASS=$(EGRESS_CLASS) cargo test --locked --features live-smoke --test bot_challenge_sweep -- --ignored --nocapture

# Maintainer action, never part of `check`, `ci`, or `release-check`: drives the
# browser render path and samples process-tree RSS. Build the binary first; this
# target builds nothing. EGGSEARCH_EVIDENCE_DIR must name a path outside the
# repository, and the probe refuses one inside it. BACKENDS, FIXTURES, and
# REPEAT are space-separated overrides of the probe defaults.
EGGSEARCH_EVIDENCE_DIR ?= $(HOME)/eggsearch-evidence/$(shell date -u +%Y-%m-%d)/m001-browser-memory/measurements.json
BACKENDS ?= system=system shell=$(HOME)/.cache/eggsearch/chrome-headless-shell/chrome-headless-shell
BROWSER_MEMORY_ARGS = --out "$(EGGSEARCH_EVIDENCE_DIR)" $(foreach backend,$(BACKENDS),--backend '$(backend)') $(if $(FIXTURES),$(foreach fixture,$(FIXTURES),--fixture '$(fixture)')) $(if $(REPEAT),--repeat $(REPEAT))

browser-memory-check:
	python3 scripts/browser_memory_probe.py $(BROWSER_MEMORY_ARGS)

eval-tool-surface:
	cargo test --locked --all-features --test tool_surface_evaluation -- --nocapture

eval-retrieval-quality:
	cargo test --locked --features mock --test retrieval_quality -- --nocapture

native-forge-smoke-github:
	cargo test --locked --features live-smoke --test native_forge_smoke -- --ignored native_github

native-forge-smoke-gitlab:
	cargo test --locked --features live-smoke --test native_forge_smoke -- --ignored native_gitlab

native-forge-smoke-codeberg:
	cargo test --locked --features live-smoke --test native_forge_smoke -- --ignored native_codeberg

native-forge-smoke-gitea:
	cargo test --locked --features live-smoke --test native_forge_smoke -- --ignored native_gitea

native-forge-smoke-all:
	cargo test --locked --features live-smoke --test native_forge_smoke -- --ignored
