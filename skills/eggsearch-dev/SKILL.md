---
name: eggsearch-dev
description: Use when building, testing, or contributing to eggsearch. Covers cargo commands, project structure, test conventions, code style, and common pitfalls.
---

# eggsearch Development Skill

Use when building, testing, or contributing to eggsearch. Covers cargo commands, project structure, test conventions, code style, and common pitfalls.

## Quick Commands

```bash
# Routine verification gate
make check
make packaging-check
make parity-check
cargo test --locked --all-features update::tests

# Individual targets
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo check --locked --no-default-features
cargo test --locked --all-features
cargo build --release
cargo publish --dry-run --locked
./packaging/check-contract.sh
./packaging/release-validate.sh candidate
make bench-check        # compile-check benches without running
cargo bench --locked --all-features --bench perf --no-run  # characterization only, never a CI threshold
```

## Critical: Feature Flags

| Flag | Purpose | Required For |
|------|---------|-------------|
| `mock` | Test-only mock engine (`src/meta/mock.rs`) | Integration/corpus tests |
| `pdf` | PDF text extraction via `lopdf` | PDF tests |
| `browser` | Headless Chrome/Chromium rendering via `chromiumoxide` | Browser rendering tests |
| `documents` | Container-document extraction for CSV/TSV, EPUB, DOCX, XLSX, and PPTX | `documents` suite |
| `egress` | Optional listener-free HTTP/SOCKS proxy-chain route beneath eggfetch (provider upstreams only, source-build opt-in) | Egress routing tests |
| `live-smoke` | Live network smoke tests (implies `mock`) | Manual only |
| `live-mcp-smoke` | Real MCP-protocol smoke against built-in keyless defaults; retains default `pdf`/`browser`/`documents`, does not enable `mock` | Manual only |
| `live-release-smoke` (make target) | The same ignored MCP smoke built with `--release`; the only valid measurement of challenge-solver and proof-of-work timing | Manual only |
**Integration/corpus tests require `--features mock`.** Running `cargo test` without features misses most tests.

## Test Locations

| Location | Feature Gate | Purpose |
|----------|-------------|---------|
| `src/*/mod.rs` | Varies | Unit tests |
| `tests/mcp_tools.rs`, `web_search_integration.rs`, `web_fetch_integration.rs`, `provider_routing.rs`, `repo_workflow.rs`, `research_workflow.rs`, `security_workflow.rs`, `evidence_contract.rs`, `knowledge_delta_brief.rs`, `knowledge_delta_discovery.rs` | `mock` (mostly) | Behavioral MCP/workflow contracts (partitioned, no mega-suite) |
| `tests/integrations_contract.rs` | `mock` | Harness integration adapter contract over all 27 adapters with deterministic fake CLIs and temp roots: read-only inventory, scope/strategy/readback, preview capability probes, strict JSON atomic/backup/malformed behavior with same-stamp backup uniqueness, native argv/no-fallthrough, OpenCode v1/v2/JSONC, shape-aware readback including missing-file mismatch, and native target re-resolution to a CLI-created JSONC file reporting `unavailable`, structured Codex and documented-shape Claude readback, VS Code `code-insiders` list availability and selection, MiniMax env preservation, OpenClaw `--no-probe` capability drift and sanitized fallback detail, Hermes bounded prompt/`--yes`, Grok shared config and shadowing readback, print-only snippets/rejection, and executable/CLI safety |
| `tests/knowledge_delta_index.rs` | None | Local evidence index precision, partition isolation, and refusal |
| `tests/egress_routing.rs` | None (proxy composition under `egress`) | Egress config validation (incl. IPv6), SSRF gate, deterministic HTTP/SOCKS/multi-hop composition, pool reuse, TLS/SNI, compression/body limits, auth isolation, malformed-proxy and redirect regressions |
| `tests/egress_qualify_contract.rs` | None | Egress qualification CI contract: exact target-set equality, per-target egress check, non-publishing, MSRV 1.89, route-seam trigger and symbol coverage (`packaging/check-egress-qualify-contract.sh` enforces the same in `make packaging-check`) |
| `tests/proxy_route_feasibility.rs` | None (Eggress comparison under `egress`) | Loopback-only dynamic-proxy feasibility: pinned CONNECT/SOCKS behavior, forward-proxy rejection, auth/TLS, fail-closed cases, handler-level pinning and `407` mapping, and Eggress comparison |
| `tests/fetch_proxy_route.rs` | `mock` | `[fetch.proxy]` handler contract: route reporting, `proxy_required` refusal, unreachable endpoint, missing credentials, `cache_only` isolation, and redacted diagnostics |
| `tests/snapshot_change.rs` | `mock` | Deterministic persistent fetch comparison, sanitized storage, brief projection, and disabled-store warning |
| `tests/site_map.rs` | `mock` | Bounded same-origin site URL discovery: robots/sitemap/index/link sources, normalization, malformed XML, bounds, determinism, and zero fetch of discovered URLs |
| `tests/snapshot_change.rs` | `mock` | Durable deterministic change comparison: `new`/`same`/`changed`/`removed`, sanitized storage, disabled and corrupt-store degradation, and caller-key validation |
| `tests/documents.rs` | `documents` (feature-off cases run without it) | Container-document extraction for CSV/TSV, EPUB, DOCX, XLSX, and PPTX, deterministic ordering, typed outcomes, and feature-off parity (11 cases with the feature, 3 without) |
| `tests/structured_local_code_intelligence.rs` | `mock` | Structured local code intelligence: 4-language fixtures, definition ranking, regex fallback, budgets, repo-map enrichment |
| `tests/corpus_runner.rs` | `mock` | Multi-step workflow regression |
| `tests/property_*.rs` | None | Property tests (sanitize, identity, fetch, render, local FS, excerpt economy) |
| `tests/forge_adapter.rs` | None | Forge adapter unit tests |
| `tests/dispatch_fault_injection.rs` | `mock` | Provider failure/timeout/concurrency |
| `tests/provider_probe_conformance.rs` | `mock` | Shared probe service conformance (success/skip/failure, probe-health isolation, search-budget derivation, descriptor source-of-truth) |
| `tests/engine_parse_conformance.rs` | `mock` | Captured-fixture three-outcome contract for the five HTML scrapers plus seeded-drift `parse_error` |
| `tests/extract_fetch_contract.rs` | `mock` (partial) | Excerpts, focus ranking, fetch cache controls, markdown-first negotiation and fallback |
| `tests/tool_surface_evaluation.rs` | None | 43-case tool-selection corpus (`tests/fixtures/tool_surface/cases.json`): top-1/recall@3/MRR, byte budgets, fingerprint (`make eval-tool-surface`) |
| `tests/retrieval_quality.rs` | `mock` (live observation and recorder ignored) | Synthetic retrieval relevance corpus (`tests/fixtures/retrieval_quality/cases.json`), candidate-snapshot replay through production selection (`candidate_snapshots.json`, tier-2 `recorded_snapshots.json`, tier-3 into `target/snapshots/`), seeded negative controls, derived-intent rollout gate (`make eval-retrieval-quality`) |
| `tests/tool_surface_live.rs` | None (comparison `#[ignore]`d) | Layer 3 report contract + opt-in manual multi-model comparison (`EGGSEARCH_EVAL_MODEL`, `-- --ignored`) |
| `tests/mcp_tool_contract.rs`, `mcp_schema_slimming.rs`, `mcp_2026_protocol.rs`, `mcp_projection.rs` | None | Tool consolidation contracts: registry parity, schema budgets, structured errors, response projection |
| `tests/tool_inventory_parity.rs` | 5 | One-inventory parity across contract registry, workflow gate, presets, SDK discovery, and documented tables; compatibility alias boundary; the Python typed request surface covers every canonical input-schema property |
| `tests/adversarial_corpus.rs` | None | Malformed input validation |
| `tests/docs_*.rs` | None | Documentation contract tests |
| `tests/schema_identity_registry.rs` | None | Schema + deterministic ID fixtures |
| `tests/keyless_core.rs` | None | Keyless-core runtime contract tests |
| `tests/security_applicability_corpus.rs` | None | Security applicability pipeline regression |
| `tests/browser_profiles.rs` | `browser` | Browser profile management |
| `tests/browser_transport.rs` | `browser` | Browser transport orchestration |
| `tests/mcp_http.rs` | `all-features`; live test via `live-mcp-smoke` | Loopback Streamable HTTP lifecycle, bounds, identity, shutdown, plus ignored real-provider MCP smoke exercising default PDF/browser/documents features without `mock` |
| `bindings/python/tests/test_native.py` | CPython 3.11–3.14 | Native asyncio bridge, input bounds, started-barrier cancellation with Rust drop/permit recovery, concurrent close and 32-call saturation recovery, and default-config selection |

This table is representative, not exhaustive — 101 test suites exist. Full per-suite inventory lives in `architecture/test-inventory.md`.

## Running Specific Suites

```bash
cargo test --locked --features mock --test web_search_integration
cargo test --locked --features mock --test repo_workflow
cargo test --locked --features mock --test corpus_runner
cargo test --locked --all-features --test forge_adapter
cargo test --locked --all-features --test tool_surface_evaluation
cargo test --locked --features mock --test retrieval_quality
cargo test --locked --all-features --test tool_surface_live -- --ignored  # opt-in only
cargo test --locked --features live-smoke --test bot_challenge_sweep -- --ignored --nocapture  # opt-in only; diagnostic, never a gate
cargo test --locked --all-features --test dispatch_fault_injection
cargo test --locked --all-features --test adversarial_corpus
cargo test --locked --all-features --test proxy_route_feasibility
cargo test --locked --features mock --test fetch_proxy_route
cargo test --locked --features mock --test site_map
cargo test --locked --all-features --test documents
cargo test --locked --no-default-features --test documents  # feature-off parity: 3 cases; 11 with the feature
cargo test --locked --features mock --test snapshot_change
cargo test --locked --all-features --test integrations_contract
cargo test --locked --all-features --test docs_config_snippets --test docs_provider_inventory --test docs_tool_names --test docs_safety_vocabulary --test docs_links --test static_guards
```

The bot-challenge conformance sweep is opt-in, runs live network requests, and is a
diagnostic that is never part of `make check` or CI. Set `REPORT` to a path outside the
repository to retain the evidence bundle, and `EGRESS_CLASS` to label the egress. Use a durable directory, not `/tmp`,
so the observation stays auditable after the session ends:

```bash
make bot-challenge-sweep REPORT=$HOME/eggsearch-evidence/$(date -u +%F)/m060/sweep-1.json EGRESS_CLASS=unclassified
```

For the persistent MCP transport:

```bash
cargo test --locked --all-features --test mcp_http
```

For the Python native package, build in an active virtual environment and run
its package-local tests:

```bash
maturin develop --manifest-path bindings/python/Cargo.toml --locked
python -m pytest -q bindings/python/tests
python -m compileall bindings/python/python/eggsearch
pyright bindings/python/python/eggsearch bindings/python/examples
```

For startup supervision rendering and policy:

```bash
cargo test --locked --all-features startup::tests
eggsearch startup instructions
eggsearch startup status --json
```

For client integration rendering, readback, and protocol verification:

```bash
cargo test --locked --all-features --test integrations_contract
cargo test --locked --features mock --test integrations_contract
cargo test --locked --all-features --lib integrations
eggsearch integrate list --json
eggsearch integrate codex --transport stdio --scope user
eggsearch integrate vscode --transport http
eggsearch integrate opencode --transport stdio --apply --executable /usr/local/bin/eggsearch
eggsearch integrate cursor --scope project --apply --executable /usr/local/bin/eggsearch
bash packaging/test-install.sh
pwsh -NoProfile -File packaging/test-install.ps1  # when pwsh is available
```

## Code Style

- **Comments:** keep only what the code cannot say — an invariant or bound, a security or trust property, an ordering or ownership constraint, a surprising choice and its reason, a gotcha. Delete restatements of the next line, line-by-line narration, banner separators, historical notes, and Rust-basics explanations. Never leave a placeholder that asks a later reader to update something: encode the rule in code or in the owning `architecture/` section.
- **Planning references in comments:** a comment must not point at `plans/`, a closure record, a roadmap, or a milestone id — process records go stale. Point at the owning `architecture/` section, `docs/`, or a design record instead.
- **Rustdoc:** one-line summary on every public item, keep doc-test fences, and move multi-paragraph prose into the owning `architecture/` section behind a one-line pointer. The `///` docs on the schema-derived types under `src/mcp/tools/` are the advertised MCP JSON schema, pinned byte-for-byte by `tests/mcp_schema_slimming.rs`; compress one only together with its re-pin.
- **Formatter:** `cargo fmt` (standard rustfmt)
- **Linter:** `cargo clippy --all-targets --all-features -- -D warnings` — zero warnings
- **Error handling:** `CoreError`/`CoreResult<T>` via `thiserror` in core. Adapter returns `WebSearchResponse` (never errors). MCP tools return `Result<serde_json::Value, ToolError>`.

`tests/comment_house_style.rs` enforces the mechanical parts: no planning-artifact reference, no decorative separator, no append-only marker (`TODO`, `FIXME`, `XXX`, `HACK`, "keep in sync", "update this", "also update"), and a ratchet on the size of the comment corpus. The three ceilings are measured corpus sizes, not a budget: a change that shrinks the corpus lowers them in the same commit, and a change that needs one more line records that decision in the same commit.

## Adding Tests

- New file for distinct subsystems or specific bug classes
- Extend behavioral suites (`mcp_tools`, `web_search`/`web_fetch` integration, `provider_routing`, `provider_probe_conformance`, `repo`/`research`/`security` workflow, `evidence_contract`, `integrations_contract`) for MCP tool input validation, provider failures, tool response shape, and harness adapters
- Extend `corpus_runner.rs` for multi-step workflows
- Unit tests at bottom of source file for private functions
- Property tests in `tests/property_*.rs` using `proptest`
- Adversarial corpus in `tests/corpus/adversarial/`
- Build request and locator fixtures from the type's `Default` plus the varied fields, not a fully-spelled literal — see `architecture/testing.md` § Fixture construction
- Always run `cargo clippy --all-targets --all-features -- -D warnings` after adding

## Keeping Docs And Plans In Sync

Code-derived inventories guard the facts, but the prose around them drifts on its
own. Move these in the same change as the code:

| Change | Must also update |
|--------|------------------|
| New/renamed test suite | `architecture/test-inventory.md`, `architecture/testing.md`, the test table above |
| New/changed harness adapter, scope, strategy, readback, or installer `--integrate` flag | `src/integrations/registry.rs` and modules, `tests/integrations_contract.rs`, `docs/integrations.md`, `architecture/integrations.md`, `README.md` Quickstart setup commands, `docs/installation.md`, `docs/deployment.md`, `packaging/README.md`, `packaging/test-install.sh`, `packaging/test-install.ps1` |
| New provider or engine | `KNOWN_PROVIDER_IDS`, `docs/provider-setup.md` (native-vs-local enforcement), `tests/provider_capability_contract.rs` |
| New or changed HTML scraper parser | captured fixtures under `tests/fixtures/engines/<provider>/` (results, empty, blocked), conformance coverage, and `architecture/engines.md` § Scraper Fidelity |
| New or changed MCP tool | `src/mcp/server.rs`, `docs/tool-matrix.md`, `docs/codegg-integration.md`; the canonical inventory is ten tools under ADR-0020. Update `tests/docs_tool_names.rs` and host guidance with any future inventory change; `web_fetch` and `batch_fetch` remain callable but unadvertised compatibility aliases. |
| Release target, installer, or version fact | `packaging/release-targets.txt` + `release-inputs.txt` + release workflow + installers + updater + `architecture/release.md` + `docs/installation.md` + `README.md` |
| Milestone status | `plans/registry.md`, the owning `plans/subsystems/` roadmap, a `plans/closure/` record, and the `architecture/` section that states it — see the `eggsearch-planning` skill |

Never invent a tool-like or provider name in prose. `tests/docs_tool_names.rs`
and `tests/docs_provider_inventory.rs` derive the real names from
`src/mcp/server.rs` and `KNOWN_PROVIDER_IDS`; a hand-written name that is not in
those lists is a defect, not a documentation nicety. When `AGENTS.md` needs a
rule, prefer a pointer to the owning `architecture/` section over restating it —
duplicated rules are what go stale.

## Common Pitfalls

- **Forgetting `--features mock`** — integration/corpus tests won't compile
- **Adding random UUIDs** to stable output types — use FNV-1a hashes via `src/core/identity.rs`
- **Bypassing sanitization** — all untrusted text must flow through `sanitize.rs`
- **Treating HTML scrapers as legacy or fragile** — ADR-0006 makes keyless HTML engines first-class; the shipped defaults are scrapers. A parser that returns empty rows because a selector stopped matching reports absence instead of failure, which is a correctness defect. `finalize_scrape()` in `src/meta/engines/mod.rs` enforces the four-outcome contract, `EngineError::Blocked` covers challenge pages, and `tests/engine_parse_conformance.rs` fails if a parser regresses to bare empty output. Bounded proof-of-work solving is permitted under ADR-0009 (opt-in, ceilinged, proof-of-work only) — do not restate the retired blanket ban, and do not extend it to interactive CAPTCHA, OCR, solving services, or proxy rotation, which stay prohibited. Add captured fixtures under `tests/fixtures/engines/<provider>/` and never propose an API fallback as a "reliability" fix.
- **Caching a partial search fan-out** — any provider failure or deadline interruption must bypass the search cache and publish nothing to coalesced waiters; a hit must also skip health recording.
- **Serving a markdown body for an HTML cache key** — `accept_policy` (`md1`/`html1`) is part of `RawCacheKey`; never collapse it, and never drop the `Vary: Accept` allowance without replacing the key dimension.
- **Adding a required `intent` argument** — intent is derived deterministically when omitted and reported; explicit intent stays authoritative and suppresses the derived fields.
- **Hardcoding provider lists** — use `resolve_providers()` which validates enabled/known status
- **Changing deterministic IDs** — breaks regression corpus tests and cross-tool deduplication
- **Missing `cargo fmt`** — CI will fail on `cargo fmt --check`
- **Treating Criterion as a CI threshold** — performance results are recorded on exact candidates; `make bench-check` is the deterministic compile gate.
- **Always rebuilding timeout transports** — equal/shorter `FetchClient` overrides reuse the shared eggfetch client, while longer overrides intentionally build one widened client so resolved-route connect policy matches the requested timeout.
- **Reintroducing deep hot-path copies** — local inventory and derived fetch cache internals use shared immutable ownership; keep public owned-return compatibility wrappers at the boundary.
- **Bypassing forge response bounds** — all forge API responses must use `read_bounded_response()`; no `.text().await` or `.bytes().await` without a prior hard bound
- **Changing commit_sha semantics** — `commit_sha` must come from `resolved_ref` (actual commit SHA), not from entry object SHA
- **Collapsing provider-scoped advisory outcomes** — preserve every selected provider's identity, zero result, capability skip, deadline, and error attempt
- **Treating exact candidate-limit saturation as confirmed truncation** — use `TruncationEvidence::LimitReachedUnknown` unless missing data is proven
- **Using fallback smoke results as native release evidence** — native smoke requires credentials and fixture configuration; these are maintainer-only diagnostics, not release evidence
- **Running no-default full test suite in routine gate** — the routine gate runs `cargo check --locked --no-default-features` (compile-only); full test pass uses `--all-features` only
- **Using anonymous browser state for a selected profile** — profile-scoped browser fetches must use the profile manager's opaque-ID-resolved `chrome-data` directory and the configured browser runtime values
- **Routing dynamic fetch targets through egress** — `web_fetch`/`batch_fetch`/`repo_fetch` stay direct with resolved-address pinning; only provider upstreams may use the `egress` route, and chain failures never fall back to direct
- **Storing proxy secrets in config** — egress hops reference credential env vars via `password_env`; raw passwords never appear in config, logs, or diagnostics
- **Making the updater trust GitHub `latest`** — crates.io `crate.max_stable_version` is the stable authority; request only the exact `vX.Y.Z` release asset and checksum
- **Broadening updater Cargo fallback** — only unsupported hosts or confirmed exact-asset HTTP 404 may compile; network, status, checksum, and candidate identity failures are hard stops
- **Replacing before verification** — checksum and exact `eggsearch --version` identity must pass before any candidate replacement
- **Skipping raw-cache re-derivation** — a fresh raw hit with a derived miss must run the shared extraction pipeline locally rather than issuing another network request
- **Editing only one release target table** — keep `packaging/release-targets.txt`, `packaging/release-inputs.txt`, the release workflow, the egress qualification matrix, installers, updater, and installation docs synchronized; `make packaging-check` catches exact contract drift
- **Broadening installer fallback** — Cargo is allowed only for unsupported targets or a confirmed binary HTTP 404; checksum, transport, identity, and version failures are hard stops
- **Supervising stdio** — startup managers, `croncheck`, and restart apply only to persistent `mcp serve`; never kill or register a client-owned stdio process
- **Creating duplicate managers** — inspect `startup status`; auto detection does not fall back to cron after a preferred manager permission failure
- **Applying integration output blindly** — inspect the default rendered configuration first; `--apply` is limited to supported client mutation paths, scope is explicit (`user` default, `project` never redirected), and strict JSON changes create backups before replacement
- **Using a development binary for stdio registration** — pass an installed binary with `--executable` or install eggsearch before applying a client integration
- **Assuming every client has a safe native editor** — JSONC, TOML, YAML, and Bash are never round-tripped; Zed, OpenCode/Kilo JSONC without a native CLI, Roo user, Cline VS Code, Goose, and Crush are print-only, and a selected native strategy failure never falls through to JSON
- **Confusing server verification with harness readback** — `verified` is the MCP server stage; report `harness_readback` separately (`not_run`/`confirmed`/`unavailable`/`mismatch`) and never claim a running harness loaded the server from configuration readback
- **Forgetting the installer absolute-path contract** — `--integrate`/`-Integrate` invokes the installed destination binary by absolute path, never `PATH`, and integration failure leaves the binary installed with the rerunnable command

## Fuzz Targets

23 fuzz targets live under `fuzz/fuzz_targets` and are registered in `fuzz/Cargo.toml`. Smoke-run four key targets with `make fuzz-smoke`.
