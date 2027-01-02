---
name: eggsearch-architecture
description: Use when working with eggsearch internals, understanding crate layout, provider model, adapter pattern, deterministic IDs, sanitization tiers, or config structure.
---

# eggsearch Architecture Skill

Use when working with eggsearch internals, understanding crate layout, provider model, adapter pattern, deterministic IDs, sanitization tiers, or config structure.

Deep dives live in `architecture/` (root): [overview.md](../../architecture/overview.md) is the component index; per-component files cover core, meta, engines, fetch, mcp, commands, integrations, testing, build, packaging, and maintenance, plus cross-cutting dives (codegg-contract, config, evidence-workflow, research, security, local-workspace, hardening).

## Crate Layout

Single library + binary crate (not a workspace). All source under `src/`. The crate is application-first: the stable contract is MCP tools plus CLI; the Rust module tree is an implementation detail for the binary/tests and carries no semver library guarantee (see `src/lib.rs` and `architecture/maintenance.md`).

- `main.rs` — binary entry point (clap, tokio main)
- `lib.rs` — library root, re-exports `core`, `fetch`, `integrations`, `mcp`, `meta`, `platform`, `startup`, `update`
- `config.rs` — CLI config loader
- `commands/` — subcommands: doctor, search, mcp, providers, fetch, update, integrate, plus `browser_login`/`browser_profiles` (both `browser`-feature-gated). Persistent supervision (`startup`, `restart`, `croncheck`) lives in `main.rs` backed by `startup.rs`, not `commands/`
- `platform.rs` — shared host, target, public asset, and exact release URL contract
- `update.rs` — crates.io-authoritative self-update, candidate verification, and replacement orchestration
- `startup.rs` — canonical persistent runtime, manager detection/rendering, croncheck, restart, and lifecycle state
- `core/` — pure domain types, config model, error types, identity, sanitization, warnings, source cards, evidence roles, workflow coverage, conflict, retrieval status
- `meta/` — MetadataSearchAdapter (`adapter/` modules) + 43 vendored engine structs plus the local workspace backend covering 44 registered provider IDs (`local_workspace` has no engine), forge adapter, inventory cache, structured symbol parser (`local_symbols.rs`), shared probe service (`probe.rs`), workflow substrate (`workflow.rs`, `FetchCandidateBuilder`)
- `fetch/` — HTTP fetch client, HTML rendering, PDF extraction, span selection, SSRF protection, two-tier raw/derived cache, optional egress proxy-chain dialer, and optional anonymous or request-scoped persistent browser execution
- `mcp/` — MCP server over stdio and loopback Streamable HTTP (rmcp), canonical tool contract (`tool_contract.rs` with purpose/use-when/not-for, domain/disclosure, keywords/aliases, related/next, `discovery_text()`, `is_known_tool()`), nine tool definitions (`tools/` per-tool modules), deterministic result projection (`projection.rs`, `ResponseDetail` compact/standard/diagnostic), server state, policy
- `integrations/` — safe render/apply/verify adapters for CodeGG, Zed, Codex, Claude Code, Cursor, VS Code, and OpenCode

## Module Responsibilities

| Module | Key Files | Purpose |
|--------|-----------|---------|
| `core` | `identity.rs`, `sanitize.rs`, `warning.rs`, `evidence_role.rs`, `workflow_coverage.rs`, `conflict.rs`, `retrieval_status.rs`, `evidence_postprocess.rs`, `local.rs` | Canonical data model with zero external dependencies beyond serialization |
| `meta` | `adapter/` (invocation, advisory, status, web/repo/research/security execution, normalization, builders), `dispatch/` (`types` + `execution`), `dependency_parse/` (normalized dispatch + one ecosystem per submodule), `local/` (subsystem facade) + `local_backend.rs`/`local_inventory.rs`/`local_inventory_cache.rs`/`local_symbols.rs` (deterministic structured Rust/Python/JS-TS/Go parsing with regex fallback, budgets, symbol cache, test hints), `probe.rs` (shared liveness service), `workflow.rs`, `fetch_ranking.rs` (plus `FetchCandidateBuilder`), `forge_adapter.rs`, `planner.rs` | Search orchestration, shared workflow mechanics without domain policy flattening, RRF aggregation, provider health and liveness probing, forge API client, local workspace |
| `fetch` | `client.rs`, `egress.rs`, `extract.rs`, `detect.rs`, `limits.rs`, `render/`, `span.rs` | Outbound HTTP, optional egress proxy-chain dialer, SSRF protection, content extraction, cache, and browser transport |
| `mcp` | `server.rs`, `tool_contract.rs`, `projection.rs`, `http.rs`, `state.rs`, `tools/` (per-tool modules plus shared `common`), `policy.rs` | MCP protocol, canonical tool contract and discovery metadata, deterministic compact/standard/diagnostic result projection after canonical capture, shared tool service, stdio/HTTP transports, health and shutdown |
| `integrations` | `common.rs`, client adapters, `commands/integrate.rs` | Client-specific MCP configuration rendering, atomic apply, native CLI registration, and protocol verification |
| `packaging` | `release/eggpack/`, `packaging/`, `.github/workflows/release-eggpack.yml`, `.github/workflows/release-provenance.yml`, `packaging/release-validate.sh` | Eggpack producer contract, generated release workflow, checksums, installers, artifact smoke, draft-only staging, provenance |

## Adapter Pattern

`MetadataSearchAdapter` wraps all search engines. MCP tools call the adapter, never engines directly. Adapter coordination lives in `src/meta/adapter/` (not a single god module). Shared repo/research/security mechanics live in `src/meta/workflow.rs` (`PlannedLane`, `WorkflowExecution`, `RetrievalAttemptSet`, `FetchCandidateSet`) with `FetchCandidateBuilder` in `fetch_ranking.rs`. The adapter handles:
- Engine dispatch via single `EngineSearchRequest` contract (`src/meta/engines/request.rs`) for both direct fan-out and multiquery dispatch
- RRF aggregation and local domain post-filtering (exact-host-plus-subdomain, bounded pool, additive telemetry)
- Provider health tracking (3 failures → cooldown)
- Sanitization and result grouping
- Evidence postprocessing (roles, coverage, conflicts, retrieval summaries)
- Capability-partitioned dispatch (supported roles execute; unsupported roles become explicit capability-skip attempts)
- Provider-scoped advisory operations with explicit `AdvisoryCapabilities` and preserved provider outcomes

## Provider Model

`ProviderKind` enum: `HtmlScrape`, `JsonApi`, `StructuredApi`, `ApiKey`, `Local` (`StructuredApi` was added additively for arXiv's Atom feed; no existing wire value changed).

44 registered providers (`KNOWN_PROVIDER_IDS` in `src/core/provider.rs`) across 4 search profiles:
- `generic` — DuckDuckGo, Brave (HTML), Startpage, Yahoo, Mojeek, SearXNG
- `coding` — adds GitHub/GitLab/Gitea code/issues/releases, Sourcegraph
- `security` — adds OSV, GitHub Advisory, NVD, CISA KEV, RustSec
- `research` — adds OpenAlex, Crossref, Semantic Scholar, arXiv, PubMed

Package registries (crates.io, PyPI, npm, Go, Maven Central, NuGet, RubyGems, Packagist) and the local workspace backend are available across profiles where applicable.

Profiles are advisory; unavailable providers are skipped with warnings.

HTML scrape engines (`brave`, `duckduckgo`, `mojeek`, `startpage`, `yahoo`) are first-class per ADR-0006, not a legacy fallback awaiting an API. Treat parser fidelity as a correctness surface: `finalize_scrape()` in `src/meta/engines/mod.rs` enforces the contract that every parser distinguishes results, an explicit empty state, a structural break (`ParseFailed`), and a block (`EngineError::Blocked`), with captured fixtures under `tests/fixtures/engines/<provider>/` and table-driven conformance in `tests/engine_parse_conformance.rs`. `provider_status` exposes `parse_shape` (`ok`, `empty`, `shifted`) so drift is visible without logs. A parser that returns empty rows because a selector stopped matching reports absence instead of failure, which is a defect. Never replace or hide a scraper behind an API as a "reliability" fix. Published computational proof-of-work challenges (Anubis, ALTCHA) may be solved under ADR-0009's opt-in ceilings; interactive CAPTCHA, OCR, solving services, and proxy rotation remain prohibited. Detail: `architecture/engines.md` § Scraper Fidelity and § Challenge solving.

## HTTP Transport Ownership

All eggsearch-owned outbound HTTP goes through `eggfetch-core` 0.2.0 (MSRV 1.89):
shared provider client in `src/meta/engines/mod.rs` (bounded library redirects,
strict HTTPS-downgrade policy, explicit total deadlines, hard decoded-body
caps), single shared `FetchClient` in `src/fetch/client.rs` (redirects
disabled, manual per-hop SSRF re-validation, approved resolved-address
snapshots pinned via `resolved_addresses()`, truncation preserved), updater
client in `src/update.rs` (redirects enabled, downgrade denied), and
single-request health probes near `startup.rs`/`integrations/common.rs`.
`OriginController` remains the only retry/circuit authority. rmcp pulls in
no HTTP client transport; the `integrate --apply` HTTP verification client is
hand-rolled on eggfetch. Never add eggsearch-local
reqwest clients or compatibility facades. All engines, including the HTML scrape
engines (`brave` HTML, `duckduckgo`, `mojeek`, `searxng`, `startpage`, `yahoo`),
use automatic gzip/Brotli decompression via `eggfetch-core` 0.2.0 (the former
`.decompress(false)` identity workaround for upstream `eggstack/eggfetch#24`
was retired in Phase 24). The optional `egress` feature adds a listener-free
Eggress proxy-chain `Dialer` beneath eggfetch for provider upstreams only;
dynamic `FetchClient` targets keep resolved-address pinning on the direct
route, and chain failures never fall back to direct.

## Deterministic Identity System

All stable output types use FNV-1a 64-bit content-derived hashes (`src/core/identity.rs`), never random UUIDs. Key prefixes: `src_`, `fetch_`, `suggested_`, `batch_`, `bundle_`, `loc_`, `doc_`, `chunk_`, `span_`.

URLs are canonicalized before hashing (lowercase scheme/host, strip `www.`, default ports, fragments, normalize percent-encoding). Versioned input prefix: `eggsearch-id-v1\0`.

## Three-Tier Sanitization

All untrusted text flows through `src/core/sanitize.rs`:

| Tier | When Active | What It Does |
|------|-------------|--------------|
| Tier 1 | Always | Strip control chars + length bound |
| Tier 2 | `sanitize_output = true` | Frame in `<<<EXTERNAL_UNTRUSTED>>>` delimiters |
| Tier 3 | `sanitize_output = true` | Scan for 7 prompt-injection marker patterns |

Production defaults `sanitize_output = true`.

## Config Structure

`$XDG_CONFIG_HOME/eggsearch/config.toml`. Root type is `AppConfig` with:
- `SearchSection` — mode, defaults, profiles, provider map, API config
- `FetchSection` — enabled, timeout, byte/char caps, redirect limit, network policy
- `EgressSection` — optional disabled-by-default proxy-chain route (`enabled`, ordered `http`/`socks4`/`socks5` hops, secret-indirected credentials)
- `LocalConfig` — enabled, roots, file size/index limits, gitignore/symlink policy, structured symbol budgets (`structured_symbols`, `max_parse_bytes`, `max_symbols_per_file`, `max_structured_files`, `max_total_symbols`, `repo_map_structure_cap`)

## Evidence Postprocessing

`evidence_postprocess.rs` runs on all result conversion paths:
- Assigns deterministic evidence roles (19 variants) from source metadata
- Computes workflow coverage from the requested model
- Detects conflicts scoped to canonical entities
- Generates retrieval summaries distinguishing success-zero, failure, timeout, rate limit, skip
- Records `TruncationEvidence`; exact candidate-limit saturation is `LimitReachedUnknown` unless truncation is confirmed

Native advisory lookups are scoped to the adapter's resolved provider set. Each
selected provider yields a terminal outcome, including capability unavailable,
deadline, zero results, success, or failure. Deduplicating advisory records does
not remove the underlying attempts.

## Key Invariants

- Comments carry only what the code cannot say; house style in `skills/eggsearch-dev/SKILL.md` § Code Style
- Deterministic IDs for all stable output types
- All untrusted text through sanitization
- Partial failures are soft (adapter returns `WebSearchResponse`, never errors)
- MCP tools return `Result<serde_json::Value, ToolError>`; `map_tool_result()` is the single MCP seam (structured success, repairable `isError` with stable codes/repair hints, `invalid_params` only for uninterpretable shapes)
- Additive schema evolution (new optional fields, never removal)
- Anonymous browser rendering uses the warm ephemeral lifecycle; profile-scoped rendering uses the resolved opaque profile's Eggsearch-owned `chrome-data` directory and default browser context for one request
- `eggsearch update --check` is registry-only and never mutates; normal update uses the exact matching `vX.Y.Z` asset, verifies checksum and candidate identity, and only falls back to isolated exact-version Cargo for unsupported hosts or confirmed asset 404
- Self-update replacement targets `std::env::current_exe()` and never invokes elevation or restarts arbitrary processes; a normal update restarts only a previously healthy registered persistent service
- Startup supervision targets only `mcp serve`, selects active systemd/launchd/Windows SCM/cron by platform policy, and uses `/healthz` for readiness; `mcp stdio` remains client-owned
- Raw cache entries distinguish original HTTP bytes from rendered browser DOM; a fresh raw hit may be re-derived locally without another network request
- Search excerpts are bounded source passages (max 3 per card, 500 chars each, 1,200 total) merged deterministically in RRF, sanitized through the trust pipeline, and never part of stable IDs; unrequested excerpts are stripped before aggregation
- Focus selection is a deterministic lexical projection of extracted chunks (no traversal, no models), additive on `web_fetch` and per-item `batch_fetch` responses and never in cache keys; shared policy in `core/fetch_policy.rs`, shared locators in `core/fetch_locator.rs`, batch telemetry in `BatchFetchTelemetry`
- `mcp stdio` remains the client-owned transport; `mcp serve` is persistent Streamable HTTP on loopback only, with `/healthz`, bounded headers/bodies/timeouts, and graceful cancellation. Both use `mcp::build_server`.
- `integrate` renders every supported client configuration without mutation by default; apply mode is client-specific, uses argv boundaries or atomic JSON replacement with timestamped backups, and verifies `web_search`/`web_fetch` over the selected transport.
- Cache policy (`default`/`bypass`/`refresh`) and caller max-age tighten reuse only; they never bypass SSRF, redirect, origin, profile, content, or sanitization policy
- `NotApplicable` is reserved for operations that do not apply; provider incapability is `SkippedCapabilityUnavailable`
- `RetrievalAttempt` carries an optional `operation_id` field; ledger uniqueness is `(provider_id, operation_id, role)`
- State-aware helpers prefer `RetrievalDimensionState` when present, falling back to `absence_kind` for legacy dimensions
- `not_applicable_job_count` is attempt-level; `not_applicable_count` is dimension-level; subtype counts are subsets, not partitions
