# Testing

**Location:** `tests/` (100 `*.rs` suites), `src/**/tests` (module unit tests), `bindings/python/tests/`, `benches/perf.rs`, `fuzz/fuzz_targets/` (23 targets)
**Purpose:** Behavioral contracts first, property tests for pure functions, fault injection for dispatch, corpus regression for multi-step workflows, fuzz for adversarial input, Criterion for characterization.

Per-suite counts live in `architecture/test-inventory.md`; suite placement rules live in `skills/eggsearch-dev/SKILL.md` and the table below is the placement authority. This document explains how the layers fit together and which commands are canonical.

---

## Suite count and layout

`tests/*.rs` holds 100 suites; treat `architecture/test-inventory.md` as the count source of truth. Layout:

| Location | Purpose |
|----------|---------|
| `tests/mcp_tools.rs`, `web_search_integration.rs`, `web_fetch_integration.rs`, `provider_routing.rs`, `provider_probe_conformance.rs`, `repo_workflow.rs`, `research_workflow.rs`, `security_workflow.rs`, `evidence_contract.rs` | Behavioral MCP/workflow contracts |
| `tests/snapshot_change.rs` | Durable deterministic fetch snapshots, sanitized stored text, brief projection, disabled and corrupt-store degradation, and caller-key validation |
| `tests/documents.rs` | Container-document extraction for CSV/TSV, EPUB, DOCX, XLSX, and PPTX, deterministic ordering, typed outcomes, and feature-off parity (11 cases with the feature, 3 without) |
| `tests/integrations_contract.rs` | `mock`-gated harness integration adapter contract: read-only inventory, scope/strategy/readback resolution, preview capability probes, strict JSON atomic/backup/malformed behavior with same-stamp backup uniqueness, native argv/no-fallthrough, shape-aware OpenCode readback including missing-target mismatch and a native-created `opencode.jsonc` target, structured Codex/Claude readback, VS Code selected-binary and list-availability behavior, Grok/OpenClaw/Hermes truth, and print-only manual surfaces across all 27 adapters using deterministic fake CLIs and temp roots |
| `tests/support/mod.rs` | Shared integration-test harness: git fixture and mock/local state builders, imported with `mod support;` (a module, never a suite target) |
| `tests/corpus_runner.rs` + `tests/corpus/scenarios/` | Multi-step workflow regression |
| `tests/corpus/adversarial/` + `tests/adversarial_corpus.rs` | Malformed-input structural validation |
| `tests/property_*.rs` (18 suites) | Pure-function `proptest` coverage |
| `tests/dispatch_fault_injection.rs` | Provider failure/timeout/concurrency/panic |
| `tests/docs_*.rs`, `tests/static_guards.rs`, `tests/schema_identity_registry.rs`, `tests/tool_inventory_parity.rs` | Documentation, inventory parity, hygiene, and identity contracts; the Python typed request surface covers every canonical input-schema property |
| `tests/comment_house_style.rs` | Comment house style: no planning-artifact reference, no decorative separator, no append-only marker, and a comment-corpus ratchet |
| `tests/style_conformance.rs` | Production style conformance: no unfinished marker, no documentation-policy exemption in the stable facade, and ratchets on the exemption count and on the unwrap, expect, panic, subscript, and numeric-cast sites |
| `tests/mcp_tool_contract.rs`, `mcp_schema_slimming.rs`, `mcp_2026_protocol.rs`, `mcp_projection.rs` | Tool consolidation contracts |
| `tests/tool_surface_evaluation.rs`, `tests/tool_surface_live.rs` | Tool-selection corpus + opt-in live-model comparison |
| `tests/retrieval_quality.rs` | Retrieval relevance metrics over the synthetic reference corpus, candidate-snapshot replay through the production selection path (tier-1 synthetic gate, tier-2 recorded, tier-3 recorded into `target/snapshots/`), seeded negative controls, and the derived-intent rollout gate, shipped-default-set routing gate and keyword-query admission predicate; ignored live observation and recorder |
| `tests/pdf_fidelity.rs` + `tests/fixtures/pdf/` | Committed synthetic PDF extraction-fidelity corpus, per-class annotations, deterministic metrics, and the join-lines-and-strip-spaces negative control |
| `tests/mcp_http.rs` | Loopback Streamable HTTP lifecycle and transport hardening |
| `tests/bot_challenge_sweep.rs` | Opt-in live bot-challenge conformance sweep: per-system coverage measured through the shipped `web_fetch` path, bounded workers, bounded failure reasons, and an evidence report refused inside the repository. A diagnostic, never a gate |
| `packaging/test-install.sh`, `packaging/test-install.ps1` | Installer behavior (not `tests/`) |
| `src/**/mod.rs` unit tests | Private-function coverage at the bottom of the source file, or in a `#[cfg(test)]` sibling module beside the module under test |
| `bindings/python/tests/test_native.py` | PyO3 asyncio consumer behavior, typed method delegation, bounded input conversion, started-barrier cancellation with Rust drop/permit recovery, concurrent close and 32-call saturation recovery, conversion-failure leak checks, sequential loop recovery, and default-config selection |

---

## Behavioral suite naming

Use behavioral suite names. Historical phase-suite names are retired; do not introduce new ones.

| Suite | Contract |
|-------|----------|
| `mcp_tools` | Stable tool surface: registration, input validation for all 10 tools, response shape, edge cases (empty queries, invalid URLs), shared-derived cache-hit framing, document/chunk identity, URL-derived links, Markdown-mode inline link targets, metadata/classification, and header-derived metadata parity across HTML blocks, empty-block HTML, plain text, Markdown, container parts, PDF, and browser, and deterministic opt-in screenshot bounds, capability/conflict errors, JSON/cache separation, and batch image association |
| `web_search_integration` | Web search validation, sanitization, intent reranking, excerpt bounds, derived-intent reporting/applied reranking, search-result cache and coalescing equivalence, and inventory-derived provider repair IDs |
| `web_fetch_integration` | Fetch extraction, truncation, metadata-only mode, safety bounds |
| `bot_challenge_sweep` (opt-in) | Per-system bot-challenge coverage through the shipped `web_fetch` path, one request per URL, four bounded workers, per-system and overall scores, bounded failure reasons, and a dated out-of-repository report bundle; never a gate and never in CI |
| `snapshot_change` | Persistent `new`/`same`/`changed`/`removed` comparison, content privacy, brief projection, disabled and corrupt-store degradation, and caller-key validation |
| `documents` | Bounded container-document extraction, deterministic part order, the four outcome kinds, and feature-off parity (11 cases with the feature, 3 without); fixtures include a DOCX with XML character references, an EPUB with a plain doctype, and delimiter-dense CSV refused at the cell bound |
| `provider_routing` | Provider routing, code-host rewrites, diagnostics, capability-skip telemetry, keyless source-provider and credentialed-provider status/opt-in reporting, explicit-provider rejection classification matrix, `parse_shape` transitions and wire round-trip, explicit `recipe_detail` fidelity in compact and brief, CodeGG parity qualification journeys |
| `provider_probe_conformance` | Shared probe service: configured/routable success, missing-key and config skips, unknown-provider skips, timeout, HTTP error (including 429 with `http_status`), parse and network failures, panic containment, probe-health isolation (no consecutive-failure or cooldown write), search-budget derivation and override, explicit-request-after-degraded semantics, bounded/sanitized messages, credential non-leakage, narrow-request budget observance, descriptor source-of-truth for native versus local domain filtering |
| `repo_workflow` | Repository evidence discovery end to end, including package-field preconditions and field-scoped repairs (`version`, `version_requirement`, `package_namespace`), package selector and pairing repairs, and forge host/identity repairs |
| `research_workflow` | Multi-source research discovery end to end |
| `knowledge_delta_brief` | Cutoff-aware brief: comparison labeling, unknown cutoff wire and field-scoped cutoff repairs, provider failure, live-versus-index modes, deadline-cut attribution and classification, case-folded model-id resolution, retain/fetch-failure reporting truth with internal source ids and URLs, mixed-list primary-source-id resolution with canonical URL and card-id fallback, and the `index_not_seeded` advice that names only the states the call can be in |
| `knowledge_delta_index` | Optional local evidence index: precision, partitions, refusal, and restart |
| `knowledge_delta_discovery` | One-step source-backed topic expansion and negative controls |
| `knowledge_delta_catalog` | Bundled cutoff catalog: manifest/snapshot agreement, alias collisions, precision fidelity, resolver coverage, and case-fold ambiguity refusal |
| `knowledge_delta_quality` | Frozen-corpus discovery qualification: per-variant precision, temporal correctness, duplicates, and output budget (see `docs/knowledge-delta-evaluation.md`) |
| `security_workflow` | Advisory retrieval, applicability assessment, safety handling, and the zero-vulnerability severity-warning policy |
| `evidence_contract` | Batch fetch isolation, evidence packaging, bundle handoff shape |
| `extract_fetch_contract` | Excerpt bounds and merge, focus ranking and caps, fetch cache policy and max-age controls, markdown-first negotiation, accept-policy cache isolation, bounded fallback |
| `batch_fetch_retrieval` | Mixed web/repo/workspace target parity, per-target PDF/render/profile and source-selection controls, host-local-scope authorization, preflight, order/budget, UTF-8 boundaries, failure isolation, suggested-fetch round-trip |
| `engine_api_conformance` | Table-driven invariants for the nine forge API engines: status mapping, malformed JSON, zero-result no-request, per-page limit, auth header, invalid-URL skipping, and one conversion case per engine |
| `provider_request_contract` | `EngineSearchRequest` fidelity, date/domain validation, wire compression behavior |
| `provider_capability_contract` | Native-capability enforcement matrix (native versus local filtering), inventory counts, required-credential posture, default-fan-out exclusion, engine-builder reachability |
| `provider_workstream_regression` | Provider inventory, capability descriptors, URL dedup with stable IDs |
| `structured_local_code_intelligence` | Structured parsing, definition ranking, regex fallback, budgets, repo-map enrichment |
| `mcp_tool_contract`, `mcp_schema_slimming`, `mcp_2026_protocol`, `mcp_projection` | Registry parity, full/compact schema budgets and re-derived ceilings, request-description contract, description-derived package-pair precondition guard, advertised-surface pins, structured error contract, bounded brief and response-detail projection, and the local-workspace warning contract |
| `fetch_safety` | URL validation and SSRF prevention at the fetch boundary |
| `forge_adapter` | Forge endpoint validation, redirect policy, URL construction from the resolved ref (`resolved_ref_name`) |
| `local_workspace_integration`, `inventory_freshness`, `retrieval_attempt_ledger`, `evidence_bundle_handoff`, `evidence_integration` | Workspace, inventory lifecycle, ledger validation, bundle pipeline and trust-summary scope; mode-off local-only paths and the typed `untrusted_local_workspace_content` advisory |
| `config_validation`, `docs_config_snippets` | Config rules (including search-cache bounds) and doc snippet validity |
| `exa`, `tavily`, `firecrawl_developer` | Provider-specific adapter behavior |
| `security_applicability_regression`, `security_applicability_corpus`, `security_applicability_contract` | Applicability pipeline regression, corpus, and contract |
| `research_evidence_corpus`, `research_semantic_roles` | Research evidence regression and role mapping |
| `conflict_source_attribution`, `recipes_next_actions`, `schema_identity_registry` | Conflict attribution, hint generation, schema and ID fixtures |
| `keyless_core`, `docs_keyless_contract` | Keyless-core runtime invariant and its doc contract |
| `codegg_evidence_contract`, `native_security_attempts` | CodeGG evidence handoff shape; native advisory attempt preservation |
| `native_forge_smoke` | Maintainer-only native forge diagnostics (`live-smoke`-gated, ignored by default; never release evidence) |
| `egress_routing`, `egress_qualify_contract` | Egress route behavior and egress qualification CI contract |
| `proxy_route_feasibility` | Loopback-only dynamic-proxy route/pinning characterization, with an `egress`-gated Eggress comparison |
| `fetch_proxy_route` | `[fetch.proxy]` handler contract: route reporting, fail-closed cases, cache-only isolation, and redacted diagnostics |
| `site_map` | Bounded same-origin site URL discovery as a `fetch` item |
| `dependency_fixtures` | Realistic minimized lockfile fixtures per ecosystem and version (`tests/fixtures/dependency_evidence/`) |
| `pdf_fidelity` | Committed synthetic PDF corpus (`tests/fixtures/pdf/`, one case per document class): line-shape floors and ceilings, intact required words including U+FB00–FB06 ligature tokens, table-row adjacency, ordered passages, per-page classification, running-head repetition, and outline count/depth; a join-lines-and-strip-spaces negative control that every declared metric must reject; ignored opt-in recorder into `target/pdf-corpus/` |
| `bounded_command` | Bounded git command execution (caps, timeout, termination) |
| `integrations_contract` | Requires `mock` (`#![cfg(feature = "mock")]`). Harness integration adapter contract over all 27 adapters: read-only `list` inventory with legacy and additive fields; declared scopes and transports; aliases, unknown ids, unsupported scopes, and `list --apply` rejection; path overrides; HTTP schemas; preview capability probes that invoke only bounded `--help`; fixture-pinned native argv; explicit ephemeral `--executable` rejection for HTTP preview/apply; print-only snippets and rejection; strict JSON apply atomicity, backup, idempotence, unrelated-key/permission preservation, malformed preservation, and MiniMax `env` preservation; same-stamp repeated-apply backups with distinct suffix paths; OpenCode v1/v2/JSONC/native priority, shape-aware readback including missing-file mismatch, and a native-created `opencode.jsonc` target reporting `unavailable` at the actual path; Grok shared Cursor config and shadowing readback; OpenClaw capability drift, `--no-probe`, JSON fallback with sanitized probe detail, and TOML print-only; Hermes bounded prompts and `--yes` detection; Codex structured JSON and Claude documented-shape negative readback cases; VS Code `code-insiders` list availability, invocation, and `code` preference; native failure no-fallthrough; server verification failure recovery context; executable safety and legacy text output |

### Where new tests go

- New file for a distinct subsystem or a specific bug class.
- Extend the behavioral suites above for MCP tool input validation, provider failures, and tool response shape. Do not create a parallel mega-suite.
- Extend `corpus_runner.rs` plus `tests/corpus/scenarios/` for multi-step workflows.
- Pure functions get `proptest` files (`tests/property_*.rs`), not behavioral suites.
- Provider failure modes go in `dispatch_fault_injection.rs`, not scattered across workflow suites.
- Packaging behavior belongs under `packaging/test-install.sh` and `packaging/test-install.ps1`, never under `tests/`.
- Multi-step regressions go in `corpus_runner.rs`; single-step edge cases stay in the owning behavioral suite.
- Python binding behavior belongs in `bindings/python/tests/`; run it after building the extension with the package's pinned maturin version. Run the pinned Pyright dev extra on package code and examples. Keep its inventory in `architecture/test-inventory.md`.
- Native wheel and sdist release qualification lives in `.github/workflows/python-native-qualification.yml`; it builds native platform wheels, smokes each stable-ABI wheel on the supported CPython matrix, and rebuilds an extracted sdist with cached dependencies while Cargo networking is disabled.

---

## Fixture construction

Build request and locator structs from the type's own `Default` plus the fields the test varies, never from a fully-spelled literal. `RepoTarget` has sixteen fields and derives `Default`; spelling all sixteen out produced 111 near-identical literals across the test tree, each differing from its neighbours by one or two fields, which is drift waiting to happen.

```rust
let target = RepoTarget {
    owner: "tokio-rs".to_string(),
    path: "src/lib.rs".to_string(),
    ..Default::default()
};
```

Name only what the test is about. The same rule applies to the other request structs that derive `Default`.

---

## Mock feature harness

`mock` is a test-only engine harness (`src/meta/mock.rs`). It is required for integration and corpus tests; plain `cargo test` without features misses most of them.

```bash
cargo test --locked --features mock --test web_search_integration
cargo test --locked --features mock --test repo_workflow
cargo test --locked --features mock --test corpus_runner
```

Feature flags in `Cargo.toml`:

| Flag | Purpose |
|------|---------|
| `mock` | Deterministic mock engine; required for integration/corpus tests |
| `pdf` | PDF text extraction via `lopdf` |
| `browser` | Headless rendering via `chromiumoxide` |
| `egress` | Opt-in listener-free HTTP/SOCKS proxy-chain route for provider upstreams only; excluded from default binaries |
| `live-smoke` | Live network smoke tests; implies `mock`; manual opt-in only |
| `live-mcp-smoke` | Real MCP-protocol live smoke; no `mock`; Cargo default `pdf`/`browser` features remain on |

Browser suites are feature-gated separately:

```bash
cargo test --locked --features browser --test browser_profiles
cargo test --locked --features browser --test browser_transport
```

---

## Keyless rule

Tests must pass keyless. CI blanks all credential environment variables, so missing credentials are provider-scoped skips, never global failures. A suite that fails only because no API key is present is a bug in the suite, not a missing credential. Provider-scoped outcomes (skip, capability-unavailable, degraded) must be asserted explicitly where the suite covers unconfigured providers. `keyless_core` and `docs_keyless_contract` pin this invariant.

---

## Live-smoke opt-in

Network tests are never part of the default gate. `live-smoke` implies `mock`; the separate `live-mcp-smoke` does not, retains Cargo defaults (`pdf` and `browser`), and exercises live MCP calls against keyless providers, a public PDF, and browser rendering. These tests are `#[ignore]`d by default:

```bash
cargo test --locked --features live-smoke --test corpus_runner -- --ignored
cargo test --locked --all-features --test tool_surface_live -- --ignored
make live-mcp-smoke
make live-release-smoke
```

`make live-mcp-smoke` is the wiring check and may run on a debug build. `make live-release-smoke` runs the same ignored MCP test with `--release`; challenge-solver and proof-of-work timings are only meaningful there, because a debug build makes CPU-bound solving orders of magnitude slower and distorts every deadline observation. Do not use debug timings to judge whether a challenged provider fits the search budget.

`tool_surface_live` additionally supports a manual multi-model comparison entry point gated by `EGGSEARCH_EVAL_MODEL`. It keeps the Layer 3 report contract in CI and holds exactly one ignored comparison test for operator-driven runs. Native forge smoke suites follow the same pattern and require operator-provided credentials plus fixture configuration; they are maintainer-only diagnostics, never release evidence.

---

## Corpus runner

`tests/corpus_runner.rs` is the multi-step regression gate. Scenarios in `tests/corpus/scenarios/` cover search-to-fetch-to-extract flows across web, repo, security, and research workflows, including ranking, fallback, and applicability edge cases. Each scenario is a deterministic JSON fixture executed against the mock harness. Add a scenario when a bug spans more than one tool call; keep single-call regressions in the owning behavioral suite.

---

## Property tests

18 `proptest` suites cover pure functions only and run without network access:

| Suite | Focus |
|-------|-------|
| `property_sanitize`, `property_render_safety` | `strip_control_chars`, `bound_text`, `scan_injection_markers`, `frame` |
| `property_identity`, `property_identity2`, `property_identity3` | FNV-1a IDs, canonicalization, cross-type non-collision |
| `property_fetch_limits`, `property_fetch_redirects`, `property_fetch_url_edge` | Scheme, length, IP classification, TLD and port policy |
| `property_fetch_response` | `FetchClient` credentials, metadata-only mode, caps, timeout, redirect limit |
| `property_render_code` | Code, diff, plaintext, and CSV renderers |
| `property_render_metadata` | `TrustMarkers` merge laws, outline-reference bounds |
| `property_local_fs`, `property_local_fs_extended` | Path joining, traversal, symlinks, root containment |
| `property_forge_url` | Forge URL builders and credential rejection |
| `property_excerpt_economy` | Excerpt budget monotonicity, deterministic shingle suppression, counter identity, termination |
| `property_conflict` | Entity-scoped conflict detectors |
| `property_retrieval` | Attempt ledger, absence kinds, truncation evidence |
| `property_dependency_parse` | Dependency-parse dispatch determinism, per-file budgets, identity/provenance invariants, line bounds |

Pattern: assert invariants (determinism, idempotency, bounds, non-panic on arbitrary input), not single examples.

```bash
cargo test --locked --all-features --test property_sanitize
cargo test --locked --all-features --test property_identity
cargo test --locked --all-features --test property_fetch_limits
cargo test --locked --all-features --test property_retrieval
```

---

## Fault injection and adversarial corpus

`dispatch_fault_injection` (requires `mock`) pins soft-failure semantics: partial failure yields partial results, all-failure yields empty results, panics and hangs are contained, output ordering is deterministic across runs, health transitions and cooldowns behave, and concurrency never exceeds the provider limit.

`adversarial_corpus` validates the JSON corpora under `tests/corpus/adversarial/` (malformed HTML, extended markup, structured text, URL edges, sanitization edges, identity edges, PDF edges, filesystem edges). The runner asserts structural validity; the behavioral suites assert the handling.

```bash
cargo test --locked --all-features --test dispatch_fault_injection
cargo test --locked --all-features --test adversarial_corpus
```

---

## Documentation contract tests

`tests/docs_tool_names.rs` derives from `src/mcp/server.rs` and `tests/docs_provider_inventory.rs` derives from `KNOWN_PROVIDER_IDS`. Never invent tool-like or provider names in prose; keep docs in agreement with the code. `static_guards` enforces module ownership fail-closed. `docs_config_snippets`, `docs_safety_vocabulary`, and `docs_keyless_contract` pin the remaining doc promises, and `docs_links` resolves every in-repository Markdown fragment against GitHub-style heading slugs.

```bash
cargo test --locked --all-features --test docs_config_snippets --test docs_provider_inventory --test docs_tool_names --test docs_safety_vocabulary --test docs_links --test static_guards --test comment_house_style --test style_conformance
```

---

## Fuzz harnesses

23 `cargo-fuzz` + `libfuzzer` targets are registered as `[[bin]]` entries in `fuzz/Cargo.toml` (the source of truth), covering URL validation, redirect chains, content-type classification, HTML and byte-level extraction, mixed-UTF-8 handling, PDF extraction, the sanitize pipeline and its stages, chunk boundaries, document chunking, the production bounded chunk-append path, workflow parsing and resolution, research role mapping, absence classification, conflict detection, retrieval bookkeeping, identity canonicalization, and typed dependency-evidence parsing. Fuzz-only dependencies never enter the runtime graph.

Smoke-run the four key targets with:

```bash
make fuzz-smoke
```

which runs `validate_url`, `sanitize_pipeline`, `bounded_response_reader`, and `dependency_parse` for 60 seconds each. Longer campaigns use `cargo +nightly fuzz run <target> -- -max_total_time=300`. Seed corpora stay minimal (a handful of distinct-path inputs per target, no network-derived seeds, 8 KB per file) and crash artifacts are promoted into deterministic regression tests (property file, adversarial JSON entry, or behavioral suite) rather than re-fuzzed blindly. Full harness design, seed rules, and the crash promotion process live in `architecture/hardening.md`.

---

## Benchmarks

`benches/perf.rs` is a Criterion harness (single `perf` bench target, `harness = false`). It characterizes URL validation, the sanitization pipeline, HTML extraction, FNV-1a hashing, local inventory candidate selection, timeout-client adjustment, derived-cache hits, compact MCP projections, and cached tool-definition access. Results are characterization evidence on exact candidates, never CI thresholds. The deterministic gate is compile-only:

```bash
make bench-check
```

which runs `cargo bench --locked --all-features --bench perf --no-run`.

---

## Tool-surface evaluation

`tests/tool_surface_evaluation.rs` runs a deterministic tool-selection regression over the labeled corpus in `tests/fixtures/tool_surface/cases.json` (43 fixtures across generic web, repo, fetch, exact-error, security, research, evidence, diagnostics, and ambiguity categories; every stable tool is an expected primary at least once). Full and compact advertised descriptions are scored independently against every case; both must meet top-1/recall@3/MRR thresholds and avoid forbidden-primary results. The suite also asserts description, total, instructions, and compact byte budgets, known-tool and next-action reference validity, and synthetic Layer 2 hydration mechanics (next actions stay within the nine stable tools and compact discovery stays below full definitions). The fingerprints and per-category accuracy print with `-- --nocapture` or `make eval-tool-surface`:

```bash
cargo test --locked --all-features --test tool_surface_evaluation
cargo test --locked --all-features --test tool_surface_evaluation -- --nocapture
make eval-tool-surface
```

`tests/tool_surface_live.rs` keeps the Layer 3 report contract in CI (fingerprint, config, deltas) and holds one `#[ignore]`d manual multi-model comparison entry point driven by `EGGSEARCH_EVAL_MODEL`:

```bash
cargo test --locked --all-features --test tool_surface_live -- --ignored
```

`tests/retrieval_quality.rs` separately evaluates retrieved evidence against the
versioned synthetic corpus at `tests/fixtures/retrieval_quality/cases.json`.
It reports ranked relevance, passage hits, diversity, evidence coverage, and
status correctness with per-category denominators. The default evaluator is
offline. Its ignored live observation uses the existing `web_search` path and
requires explicit query/provider allowlists plus separate billing
acknowledgement; methodology and limitations are in
`architecture/retrieval-quality/retrieval-quality-benchmark.md`.

The same suite owns the candidate-snapshot lane: `candidate_snapshots.json`
carries optional `provider_lists` that replay through
`adapter/selection.rs::select()`, the production sequence, so a fusion, dedup,
or rerank change produces a metric delta. `recorded_snapshots.json` is the small
committed recorded tier, and an `#[ignore]`d recorder writes larger snapshots
under `target/snapshots/` only. Three seeded negative controls (degenerate RRF
constant, dedup disabled, truncate-before-rerank) must each degrade their
asserted metric; a harness that cannot fail is rejected. The derived-intent
rollout gate compares `intent=web` against derived intent over the same corpus
and fails if the recorded decision and the switch disagree.

```bash
cargo test --locked --features mock --test retrieval_quality
make eval-retrieval-quality
```

## Transport, egress, and browser suites

`tests/mcp_http.rs` covers the loopback Streamable HTTP lifecycle: health identity, current and legacy protocol flows, shared tool definitions, the compact-profile initialized `tools/list`, request hardening, session cleanup, and shutdown behavior. It runs under `--all-features`:

```bash
cargo test --locked --all-features --test mcp_http
```

`tests/egress_routing.rs` covers the opt-in proxy-chain route: config validation (including IPv6 literals), credential redaction, dialer and SSRF gate, deterministic HTTP/SOCKS/multi-hop composition, pool reuse, cancellation and deadline handling, HTTPS TLS/SNI, gzip/Brotli decode with body limits, authenticated proxies with credential non-forwarding, malformed-proxy fail-closed, and routed redirects. Proxy composition tests sit under the `egress` feature; the shape and validation tests run without it. `tests/egress_qualify_contract.rs` pins the egress qualification CI contract (exact target-set equality, per-target egress check, non-publishing, MSRV 1.89, route-seam trigger and symbol coverage) and is mirrored by `packaging/check-egress-qualify-contract.sh` inside `make packaging-check`. `tests/proxy_route_feasibility.rs` is a loopback-only, keyless dynamic-fetch routing characterization for eggfetch proxy behavior: CONNECT authority and target pinning, HTTP forward/SOCKS routes, auth and proxy TLS, malformed routes and timeouts, pinned redirects, `NO_PROXY`, and loopback refusal. Its Eggress custom-dialer comparison is enabled by `egress`; the measured matrix is recorded in `plans/closure/dynamic-fetch-proxy-routing/001-status.md` and ADR-0025 is accepted on it. `tests/fetch_proxy_route.rs` covers the `[fetch.proxy]` handler contract, `tests/site_map.rs` covers bounded site discovery, `tests/snapshot_change.rs` covers durable deterministic comparison and privacy, and `tests/documents.rs` covers container-document extraction and its feature-off parity.

```bash
cargo test --locked --all-features --test proxy_route_feasibility
cargo test --locked --features mock --test fetch_proxy_route
cargo test --locked --features mock --test site_map
cargo test --locked --features mock --test snapshot_change
cargo test --locked --all-features --test documents
cargo test --locked --no-default-features --test documents
```

Browser suites are gated by the `browser` feature:

| Suite | Focus |
|-------|-------|
| `browser_profiles` | Profile management: opaque profile IDs, never display names, explicit-path validation (`ExplicitPathInvalid` with no auto-discovery fallback) |
| `browser_transport` | Transport orchestration: startup, navigation, timeouts, shutdown |
| `browser_live_smoke` | Live browser tests; ignored by default, manual opt-in only |

```bash
cargo test --locked --features browser --test browser_profiles
cargo test --locked --features browser --test browser_transport
```

`tests/pdf_fidelity.rs` is gated on the `pdf` feature and needs no network or
credentials. Its committed fixtures are synthetic PDFs built from the
per-case construction recipes in `tests/fixtures/pdf/corpus.json`; the ignored
recorder downloads the workstream reference documents into
`target/pdf-corpus/` and prints the same per-case report.

```bash
cargo test --locked --features pdf --test pdf_fidelity -- --nocapture
```

## Hygiene and packaging contract

`make hygiene` runs the deterministic `packaging/check-repo-hygiene.sh`: no forbidden transcript or log artifacts, no ANSI escapes in unexpected root text artifacts, no tracked build outputs (`target/`, `node_modules/`), no oversized unexpected root blobs over 100 KiB (allowlist: `Cargo.lock`, `CHANGELOG.md`, `README.md`, `AGENTS.md`, `LICENSE`), and no tracked editor or temp files. Both repository-scoped guards, `packaging/check-repo-hygiene.sh` and `tests/docs_links.rs`, use `git ls-files` as their file-set authority; `docs_links` checks tracked Markdown and fails loudly when Git enumeration is unavailable. `make dependency-policy` runs the two dependency-policy Python scripts plus a pinned `cargo deny check` against the root `deny.toml`. `make packaging-check` runs `packaging/check-contract.sh`, which keeps `packaging/release-targets.txt`, `packaging/release-inputs.txt`, the release workflow, the egress qualification matrix, installers, the updater, and the install docs synchronized, and additionally fails closed on movable (non-40-hex-SHA) action pins, on planning-status inconsistencies, and on packaged-artifact asset completeness (`packaging/check-packaged-assets.py`: every `include_str!`/`include_bytes!` asset under `src/` must appear in `cargo package --list`). Installer behavior itself is exercised by `packaging/test-install.sh` (Unix, always) and `packaging/test-install.ps1` (contract checks plus behavioral `Install-Candidate` coverage when `pwsh` is available, on a Windows or PowerShell host), not by `cargo test`.

`tests/static_guards.rs` (92 tests) is the fail-closed crate-wide policy suite. It enforces module ownership (MCP tools call the `MetadataSearchAdapter`, never engines directly; new tools live in dedicated modules under `src/mcp/tools/` and register in `src/mcp/server.rs`; the stable tool count and names are pinned), bounded production process capture with exactly one session owner, shared forge policy/budget ownership, every forge response path going through a bounded reader with no unbounded body reads or unbounded git output, shell wrappers rejected in production `src/`, the crate-wide unsafe policy (`crate_roots_deny_unsafe_code` plus `unsafe_allow_inventory_is_explicit_and_minimal`), the eggfetch and egress feature budgets, the exact Tokio feature policy, egress route separation from dynamic fetch, browser, and loopback paths, fetch-timeout effective-limit enforcement, Windows startup portability, planning-status consistency, the module-size ratchet, the request path's accepted-argument lookup (which must resolve the one named tool through the router's per-tool lookup rather than enumerate the whole tool inventory), the closure-record figure guard (which fails when a closure record states a line count that the repository file does not have), a document guard that fails when an operator or architecture document repeats the pre-correction headroom sentence, a closure-record count guard that fails when a defect summary and its own defect table disagree, a production enumeration-site guard that fails when the tool inventory is enumerated anywhere but at construction and in `routed_tool_names`, and the integration boundary guards: `integrations_dependency_surface_has_no_new_parsers` (no new Node/JSONC/YAML/TOML parser dependency or parser API in `src/integrations/`), `integration_processes_route_through_bounded_helper` (only `bounded.rs` constructs `std::process::Command`, `execute.rs` has the single Tokio rmcp verification construction, and all integration probes/readback use bounded helpers), `integration_writes_stay_strict_json_only` (`json_store.rs` is the only integration writer and rejects `.jsonc`), and `integration_user_docs_truth_and_discoverability_match` (which derives the `integrate list` header and JSON fields from source, derives README Quickstart setup-command coverage and apply/print-only semantics from the adapter registry while rejecting the removed README harness matrix and pinning the mirrored Python README Quickstart, checks integrations-matrix scope/readback qualifiers and registry binary declarations, requires the HTTP recipe and cross-links, and rejects removed history phrases and duplicated installer failure semantics). The ratchet is `orchestration_module_size_ratchet` (explicit per-file ceilings) plus `ordinary_module_size_ceiling_enforced`, which sweeps every `src/**/*.rs` and fails on any file above the ordinary 1,600-line / 80 KB ceiling that lacks a ratchet entry. The `http` crate dependency shape is checked separately by `packaging/check-http-dependency-shape.py` under `make dependency-policy`. `tests/schema_identity_registry.rs` pins schema and deterministic-ID fixtures so contract drift fails loudly. The HTTP integration-verifier unit tests in `src/integrations/http_verification.rs` cover bounded JSON/SSE parsing, the initialize/initialized/tools-list/delete lifecycle, and failure cases.

```bash
make hygiene
make dependency-policy
make packaging-check
cargo test --locked --all-features --test static_guards
cargo test --locked --all-features --test schema_identity_registry
```

## Canonical commands

`make check` is the canonical gate. Its `parity-check` lane runs 3 feature-off
cases from `tests/documents.rs`; the suite runs 11 cases with `documents` enabled.

```bash
make check  # fmt + clippy + no-default check + documents feature-off parity + all-features tests + hygiene + dependency-policy + packaging-check
```

Target breakdown from the `Makefile`:

| Target | Command |
|--------|---------|
| `fmt` | `cargo fmt --check` (CI fails on violations) |
| `clippy` | `cargo clippy --locked --all-targets --all-features -- -D warnings` (zero warnings) |
| `feature-check` | `cargo check --locked --no-default-features` (compile-only) |
| `test` | `cargo test --locked --all-features` |
| `parity-check` | `cargo test --locked --no-default-features --test documents` (3 feature-off cases; 11 cases with `documents`) |
| `hygiene` | `./packaging/check-repo-hygiene.sh` |
| `dependency-policy` | `./packaging/check-dependency-policy.sh` (policy scripts plus pinned `cargo deny check` against `deny.toml`) |
| `packaging-check` | `./packaging/check-contract.sh` |

Release adds documentation, build, and publish gates:

```bash
make release-check  # check + docs + release build + publish dry-run
```

which runs `release-candidate-check`, `docs-check` (`RUSTDOCFLAGS="-D warnings" cargo doc`), `release-build`, and `publish-check` (`cargo publish --dry-run`). MSRV is pinned by `rust-version = "1.89"` in `Cargo.toml`; edition 2021.

CI runs two jobs from `.github/workflows/ci.yml`: `ci` on `ubuntu-latest` invoking `make ci` (an alias of `make check`, including the feature-off documents parity lane) with every credential env var blanked, and `windows-portability` on `windows-latest` running `cargo check --locked --all-features --target x86_64-pc-windows-msvc` at the pinned Rust 1.89 so Windows `cfg` breakage cannot hide behind Linux-green CI. `.github/workflows/dependency-security.yml` adds a weekly `cargo deny` policy run, and `.github/workflows/egress-feature-qualify.yml` is a path-filtered, non-publishing per-target `--features egress` compile-check.

Individual suites:

```bash
cargo test --locked --features mock --test web_search_integration
cargo test --locked --features mock --test web_fetch_integration
cargo test --locked --features mock --test provider_routing
cargo test --locked --features mock --test repo_workflow
cargo test --locked --features mock --test research_workflow
cargo test --locked --features mock --test security_workflow
cargo test --locked --features mock --test evidence_contract
cargo test --locked --features mock --test corpus_runner
cargo test --locked --all-features --test dispatch_fault_injection
cargo test --locked --all-features --test provider_probe_conformance
cargo test --locked --all-features --test extract_fetch_contract
cargo test --locked --all-features --test batch_fetch_retrieval
cargo test --locked --all-features --test property_sanitize
cargo test --locked --all-features --test property_retrieval
cargo test --locked --all-features --test adversarial_corpus
cargo test --locked --all-features --test tool_surface_evaluation
cargo test --locked --all-features --test tool_surface_live -- --ignored
cargo test --locked --all-features --test mcp_http
cargo test --locked --all-features --test proxy_route_feasibility
cargo test --locked --features mock --test fetch_proxy_route
cargo test --locked --features mock --test site_map
cargo test --locked --all-features --test fetch_safety
cargo test --locked --all-features --test forge_adapter
```

Suite startup and client-integration rendering have their own entry points outside `tests/`:

```bash
cargo test --locked --all-features startup::tests
eggsearch startup instructions
eggsearch startup status --json
eggsearch integrate list --json
eggsearch integrate codex --transport stdio
```

Keep `architecture/test-inventory.md` and `skills/eggsearch-dev/SKILL.md` in sync when adding or renaming suites.

---

[← Back to Overview](overview.md)
# Dependency evidence corrective regressions

The dependency evidence suites cover exact ecosystem package identity,
provenance-gated applicability, semantically distinct assessment evidence,
and malformed-versus-empty structured parser reports. Structured syntax
regressions cover Cargo manifests and locks, Composer, Poetry, uv, and
Pipfile; property tests exercise malformed bytes through the filename-aware
dispatch boundary.
