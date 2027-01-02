# eggsearch Architecture Overview

**eggsearch** is a lightweight MCP (Model Context Protocol) metasearch server for AI agents. It queries upstream search providers, deduplicates results with reciprocal rank fusion, returns compact source cards, and fetches HTTP(S) URLs on demand. MCP transport is client-owned stdio or explicit loopback-only Streamable HTTP.

Single library + binary crate (not a workspace). All application source under `src/`. Version `0.4.1`, edition 2021, MSRV 1.89. Release packaging lives under `packaging/`; source/runtime qualification remains Unix-focused while the release workflow explicitly qualifies Windows targets.

This document is the bird's-eye view: what each module is for, how they connect, and where to go for depth. Each component links to a dedicated deep dive in this directory. Use it as the entry point when focusing review on one discrete aspect of the codebase.

---

## System Diagram

```
┌─────────────────────────────────────────────────────────────────┐
│                        CLI Entry Point                          │
│                src/main.rs + src/commands/ (binary-only)        │
│  doctor | search | fetch | providers | update | integrate       │
│  startup/restart | croncheck | mcp stdio/serve | browser-*      │
└───────────────────────────┬─────────────────────────────────────┘
                            │
                            ▼
┌─────────────────────────────────────────────────────────────────┐
│                        MCP Server                               │
│              src/mcp/ (rmcp stdio + HTTP transports)            │
│  Canonical tool list and schemas: docs/tool-matrix.md           │
└───────────────────────────┬─────────────────────────────────────┘
                            │
              ┌─────────────┼─────────────┐
              ▼             ▼             ▼
┌─────────────────┐ ┌─────────────┐ ┌─────────────────┐
│  MetadataSearch │ │  FetchClient│ │  LocalWorkspace  │
│    Adapter      │ │  + Cache    │ │    Backend       │
│  src/meta/      │ │  src/fetch/ │ │  src/meta/local* │
└────────┬────────┘ └──────┬──────┘ └─────────────────┘
         │                 │
         ▼                 ▼
┌─────────────────┐ ┌─────────────────┐
│  Vendored       │ │  Browser Render │
│  Search Engines │ │  (optional)     │
│  src/meta/      │ │  src/fetch/     │
│  engines/       │ │  browser/       │
└─────────────────┘ └─────────────────┘
         │
         ▼
┌─────────────────────────────────────────────────────────────────┐
│                        Core Types                                │
│                     src/core/ (pure, no HTTP)                    │
│  SourceCard, AppConfig, EvidenceBundle, SecuritySearch, etc.    │
└─────────────────────────────────────────────────────────────────┘
```

---

## Module Dependency Flow

```
core ← meta ← mcp ← commands (binary)
meta + fetch ← challenge_replay ← mcp + commands
meta + fetch ← serp_render ← mcp
```

1. **core** is the foundation — pure types, no external service calls
2. **meta** builds on `core` — engines use `eggfetch-core`, adapter orchestrates everything
3. **fetch** is independent of `meta` — HTTP client, extraction, caching, browser rendering
4. **challenge_replay** depends on `fetch` and `meta`, and owns shared fetch-path challenge orchestration
5. **mcp** wires `core` + `meta` + `fetch` + `challenge_replay` into nine advertised tools plus three callable compatibility aliases
6. **commands** (binary-only `src/commands/`) uses `challenge_replay` for CLI fetch alongside its other shared modules
7. **serp_render** depends on `meta` and `fetch` and implements the engine layer's
   `SerpRenderer` contract over the browser, so `fetch` stays independent of `meta`
8. **startup / update / platform / integrations** are ops and deployment seams around the core path

---

## Component Index

| Component | Location | One-line Responsibility | Deep Dive |
|-----------|----------|-------------------------|-----------|
| Core domain types | `src/core/` (38 files) | Pure data model: source cards, config, identity, sanitization, evidence types. No HTTP, no engines | [core.md](core.md) |
| Metasearch adapter | `src/meta/` (36 top-level files plus `adapter/`, `dependency_parse/`, `dispatch/`, `engines/`, `forge_adapter/`, `local/` facade) | Central orchestrator: planning, bounded dispatch, RRF aggregation, provider health, evidence postprocessing; shared repo/research/security mechanics without domain policy flattening | [meta.md](meta.md) |
| Vendored search engines | `src/meta/engines/` (49 files: 43 per-provider + 6 support modules) | 43 engine structs covering 43 of 44 provider IDs (`local_workspace` is served by the local backend, not an engine): HTML scrape, JSON API, structured API, API key, advisory, registry, scholarly, source-specific | [engines.md](engines.md) |
| HTTP fetch pipeline | `src/fetch/` (13 top-level files + `browser/` + `render/`) | Bounded URL fetching: SSRF validation, representation negotiation, extraction, span selection, two-tier cache, origin control | [fetch.md](fetch.md) |
| Shared challenge replay | `src/challenge_replay/` | Shared bounded detect → solve → replay → classify orchestration combining the fetch client with the meta challenge solver; the ALTCHA branch derives its same-origin endpoints from the page's own widget publication, and a process-local origin-keyed cache reuses a fetch-side pass cookie for the same origin | [fetch.md](fetch.md#challenge-pages-on-the-http-path) |
| Browser rendering & profiles | `src/fetch/browser/` (8 files) | Optional headless Chrome/Chromium via CDP; persistent origin-scoped login profiles | [fetch.md](fetch.md#9-browser-rendering-browser-8-files-feature-browser) |
| Browser-rendered provider pages | `src/serp_render/` | Implements the engine layer's `SerpRenderer` contract over the shared browser lifecycle, so a browser-gated HTML provider is parsed from the rendered DOM | [engines.md](engines.md#browser-rendered-access) |
| HTML rendering | `src/fetch/render/` (9 files) | Structural rendering: blocks, text, markdown, code, CSV, notebooks, streamed placeholders | [fetch.md](fetch.md#6-render-subsystem-render-9-files) |
| MCP server & tools | `src/mcp/` with per-tool modules and shared support modules | rmcp ServerHandler with nine advertised tools, stdio and loopback Streamable HTTP | [mcp.md](mcp.md) |
| Native SDK facade | `src/sdk.rs` | Narrow direct Rust operation API delegating to the same nine canonical MCP handlers | [python-library.md](python-library.md) |
| Python native package | `bindings/python/` | PyO3 asyncio client, named Python methods, and typed agent-facing JSON contracts | [python-library.md](python-library.md) |
| CLI commands | `src/commands/` (binary-only, `mod` + 9 modules) | Subcommand wiring: doctor, search, fetch, providers, update, integrate, startup, restart, croncheck, mcp stdio/serve, browser-login/profiles | [commands.md](commands.md) |
| Agent/IDE integrations | `src/integrations/` (10 files, 7 clients) | Client-specific render/apply adapters with atomic JSON edits and protocol verification | [integrations.md](integrations.md) |
| Startup supervision | `src/startup.rs`, `packaging/systemd/`, `packaging/launchd/`, `packaging/windows/` | Canonical persistent runtime, manager detection/rendering, cron watchdog, identity-safe restart, and service state | [startup.md](startup.md) |
| Self-update & platform | `src/update.rs`, `src/platform.rs` | Binary-first self-update with checksum verification; 7 release targets and host resolution | [packaging.md](packaging.md) |
| Testing infrastructure | `tests/` (102 test suites), `fuzz/` (23 targets) | Integration, corpus, property, adversarial, fault injection, contract tests; libfuzzer harnesses | [testing.md](testing.md) |
| Build & CI | `Cargo.toml`, `Makefile` | Feature flags, dependency pins, CI pipeline, release gates | [build.md](build.md) |
| Release packaging | `release/eggpack/`, `packaging/`, `.github/workflows/release-eggpack.yml`, `.github/workflows/release-provenance.yml`, `src/platform.rs`, `src/update.rs` | Producer contract and generated release workflow, checksums, installers, binary-first self-update, artifact smoke, draft-only staging | [packaging.md](packaging.md) |

---

## Cross-Cutting Deep Dives

| Deep Dive | Covers | Document |
|-----------|--------|----------|
| MCP response contract | Stable machine-readable response contract for harness consumers: trust markers, warnings, deterministic IDs, schema evolution rules | [codegg-contract.md](codegg-contract.md) |
| Configuration model | `AppConfig` type model, provider resolution, validation rules, CLI config loading | [config.md](config.md) |
| Evidence & workflow | Evidence bundles, 19-role taxonomy, workflow coverage models, conflict detection, retrieval ledger | [evidence-workflow.md](evidence-workflow.md) |
| Research subsystem | Research planner, claims/gaps/conflicts, depth control, semantic roles | [research.md](research.md) |
| Security subsystem | Advisory lookups (CVE/GHSA/OSV/RustSec/KEV), applicability assessment, severity filtering | [security.md](security.md) |
| Local workspace | Filesystem search backend, inventory cache, git-aware fast path, `openat2` safe opening, structured symbols, repo-map enrichment | [local-workspace.md](local-workspace.md) |
| Hardening & fuzzing | Property-based testing, adversarial corpus, fuzz-target design | [hardening.md](hardening.md) |
| Agent/IDE integration | Client registration, safe apply, executable paths, protocol verification | [integrations.md](integrations.md) |
| Maintenance & extension | Ownership boundaries, extension rules, Rust API policy, hygiene, behavioral test naming | [maintenance.md](maintenance.md) |

Operator-facing documentation lives in `docs/` (config reference, safety, threat model, tool matrix, agent workflows, provider setup). This directory is the contributor-facing deep-dive set.

---

## Module Overviews

### core — pure domain model ([core.md](core.md))

Everything else speaks in these types. Zero external dependencies beyond serialization (`serde`, `schemars`, `thiserror`).

- `source_card.rs` — `SourceCard`, the canonical output type; `SourceKind` classifies URLs into 17 kinds
- `identity.rs` — deterministic FNV-1a content hashes for every stable ID (never random UUIDs)
- `sanitize.rs` — 3-tier sanitization all untrusted text flows through
- `provider.rs` — `ProviderKind`, 24-flag `ProviderCapabilities`, `KNOWN_PROVIDER_IDS` (44)
- Evidence subsystem — roles (19 variants), workflow coverage, conflicts, retrieval ledger, bundles
- Workflow request/response types per tool: web/repo/security/research/local/package

### meta — metasearch orchestration ([meta.md](meta.md))

Wraps all search behind `MetadataSearchAdapter`; callers never touch engines directly.

- Planners turn each tool's request into subqueries (generic, repo, security, research, exact-error)
- `dispatch/` (bounded parallel executor) fans out subqueries with priority queue, per-provider caps, panic recovery
- `adapter/` (`web`/`repo`/`research`/`security`/`advisory` paths plus `execution`, `normalization`, `selection`, `builders`, `status`) builds dispatch jobs, runs the single post-dispatch selection sequence, and converts results to `SourceCard`
- `grouping.rs` plus domain groupers deduplicate via reciprocal rank fusion (RRF)
- Evidence postprocessing assigns roles, computes coverage, detects conflicts, records retrieval attempts
- Forge adapter (GitHub/GitLab/Gitea APIs), dependency parsers (19 files: `mod` + `status` + one per ecosystem), package resolver, local workspace backend + inventory cache

### engines — vendored providers ([engines.md](engines.md))

43 engine structs plus the local workspace backend cover 44 registered provider IDs. Per-provider implementation files number 43; shared support modules are `mod`/`models`/`normalizer`/`request`/`error`/`kev`:

- Generic web: DuckDuckGo, Brave, Startpage, Yahoo, Mojeek, SearXNG, Brave Search API, Exa Semantic Search, Tavily Search, SerpApi Google Search, Kagi Search (v1)
- Developer index: Firecrawl Developer (keyless-optional, issues/PRs/READMEs/docs with passages)
- Forge (code/issues/releases × GitHub/GitLab/Gitea), Sourcegraph
- Security advisories: OSV, GitHub Advisory, NVD, CISA KEV, RustSec
- Package registries: crates.io, PyPI, npm, Go, Maven Central, NuGet, RubyGems, Packagist
- Scholarly: OpenAlex, Crossref, Semantic Scholar, arXiv, PubMed
- Source-specific keyless: Wikipedia, Hacker News (Algolia), GitHub repository discovery

All implement one trait (`SearchEngine`) with defaulted advisory methods; unsupported capabilities are explicit.

### fetch — bounded URL fetching ([fetch.md](fetch.md))

Independent of the search path; used by canonical `fetch` and the direct-call compatibility aliases `web_fetch`/`batch_fetch`/`repo_fetch`, plus suggested-fetch follow-ups.

- `validate_fetch_target()` blocks SSRF vectors before any network I/O
- `FetchClient` enforces byte caps, timeouts, redirect limits, content-type checks
- Two-tier cache: raw bytes (HTTP or rendered DOM) + derived extractions; raw hits can be re-derived without refetching
- `OriginController`: per-origin concurrency, circuit breaker, retry classification
- Browser transport (feature-gated): anonymous ephemeral lifecycle vs profile-scoped persistent sessions

### mcp — protocol surface ([mcp.md](mcp.md))

`EggsearchServer` implements rmcp's `ServerHandler`; `ServerState` holds config, adapter, fetch client, cache, browser lifecycle. Every tool follows the same pattern: validate input → check policy → call adapter/fetch → sanitize → return JSON via the centralized `map_tool_result` seam (structured success, repairable isError, invalid_params only for uninterpretable shapes).

### commands — CLI surface ([commands.md](commands.md))

Binary-only thin wrappers over the same library pieces; `mcp stdio` is the client-owned agent transport and `mcp serve` is the persistent loopback transport. `doctor --probe` and MCP `provider_status(probe=true)` share one core probe service for provider liveness.

### integrations — client registration ([integrations.md](integrations.md))

7 supported clients (CodeGG, Zed, Codex, Claude, Cursor, VS Code, OpenCode) across stdio and loopback HTTP transports. Print-first with opt-in `--apply`; JSON edits are atomic and backed up.

### startup / update / platform ([startup.md](startup.md), [packaging.md](packaging.md))

`src/startup.rs` owns persistent supervision (systemd, launchd, Windows SCM, cron, `croncheck`, identity-safe `restart`). `src/update.rs` owns binary-first self-update via crates.io discovery with SHA-256 verification. `src/platform.rs` defines the 7 release targets and host resolution.

---

## The 9 MCP Tools

Registration lives in `src/mcp/server.rs` (`#[tool]` attrs with contract-aligned short descriptions and `read_only_hint`/`open_world_hint` annotations); implementations in `src/mcp/tools/` (per-tool modules with shared `common.rs` and `canonical.rs` translators). The canonical semantic contract lives in `src/mcp/tool_contract.rs` (purpose, use-when/not-for, domain, disclosure, keywords, aliases, related/next, `discovery_text()`, `is_known_tool()`); `tools/list` is name-sorted with an FNV-1a content fingerprint for caching.

Ordinary agent schemas are slimmed: each search tool advertises its complete accepted `goal` vocabulary (short spellings `understand`, `architecture`, `debug`, `migration`, `security`, `dependency`, `performance`, `compare`, `pre_change`, `post_change` plus workflow ids and aliases; see `REPO_GOAL_VALUES`/`RESEARCH_GOAL_VALUES`/`SECURITY_GOAL_VALUES`) with `sources`/`include` selectors; advanced `providers`/`timeout_ms`/`profile`/`mode`/`workflow`/`include_*` remain accepted via `canonical.rs` but are hidden from `tools/list`. All search/fetch tools except diagnostic-only `provider_status` accept optional `response_detail` (`compact`/`standard`/`diagnostic`, default `diagnostic`); `build_evidence_bundle` is identity-preserving across modes.

| Tool | Purpose | Key Parameters |
|------|---------|----------------|
| `web_search` | Live metasearch over configured providers | `query`, `max_results`, `intent`, `freshness`/`date_range`, `include_domains`/`exclude_domains`, `language`/`region`, `excerpt_count` |
| `fetch` | Bounded retrieval of tagged web/repo items with per-target controls | `items` (web or repo), item source/span/extract/cache/render/focus options, `max_chars_per_item`, `max_total_chars` |
| `knowledge_brief` | Cutoff-aware public-evidence delta | Query and model/cutoff, refresh, and related-topic controls |
| `provider_status` | Diagnostic provider configuration report with optional bounded live probe | (none; `probe`, `recipe_detail`) |
| `repo_search` | Structured repository evidence discovery | `query`, `goal`, `sources`, repo locator/package fields, `include_local` |
| `repo_map` | Repository structure discovery | `owner`, `repo`, `ref`, `path` |
| `security_search` | Security-oriented vulnerability retrieval | `query`, `identifiers`, `package`, `ecosystem`, `goal`, `include` |
| `research_search` | Research-oriented evidence discovery | `query`, `depth`, `domain`, `goal`, `include` |
| `build_evidence_bundle` | Package selected evidence into portable container | `goal`, `sources`, `fetches` |

---

## Capability Summary

| Capability | Where It Lives | Notes |
|------------|----------------|-------|
| Live metasearch with RRF dedup | `src/meta/` (`planner` → `dispatch/` → `grouping` → `SourceCard`) | Partial failures are soft; 4 search profiles gate provider sets |
| Bounded fetch with SSRF protection | `src/fetch/` (`limits` → `client` → `cache` → `extract`/`render`) | No crawling; one URL per `web_fetch`, explicit fan-out via `batch_fetch` |
| Repo evidence (search/fetch/map) | `src/meta/repo_*` + `src/meta/forge_adapter/` + `src/meta/local_*` | Grouped bundles; forge API walks are budget-bounded |
| Security evidence | `src/meta/security_search.rs` + advisory engines | CVE/GHSA/OSV/RustSec/KEV with applicability assessment |
| Research evidence | `src/meta/research_*` + `src/core/research.rs` | Claims/gaps/conflicts, depth control, semantic roles |
| Deterministic evidence bundles | `src/meta/evidence_bundle.rs` + `src/core/evidence_bundle.rs` | Non-summarizing, portable multi-agent handoff |
| Diagnostics | `src/meta/probe.rs` + `src/meta/provider_diagnostics.rs` + `src/meta/recipe_catalog.rs` | Shared by CLI `doctor --probe` and `provider_status(probe=true)` |
| Optional PDF / browser | `src/fetch/pdf.rs`, `src/fetch/browser/` | Feature-gated (`pdf`, `browser`); profiles are origin-scoped |

---

## Data Flows

### Search flow

```
MCP tool call
  → mcp::tools::run_* validates structured request
  → MetadataSearchAdapter builds a plan (planner / repo_planner / research_planner / error_planner)
  → dispatch fans out to engines (bounded parallel, per-provider limits)
  → engines[].search() returns SearchResult lists
  → group_results() RRF aggregation + deduplication
  → SourceCard conversion (deterministic FNV-1a IDs, sanitization)
  → evidence postprocessing (roles, coverage, conflicts, retrieval ledger)
  → WebSearchResponse back through MCP transport (partial failures are soft)
```

### Fetch flow

```
fetch (web/repo items) / web_fetch / batch_fetch / repo_fetch call
  → policy check (Live/DryRun/Offline)
  → validate_fetch_target() SSRF/scheme validation
  → cache lookup (raw tier → derived tier; fresh raw hits re-derive locally)
  → miss: FetchClient bounded HTTP fetch (or browser transport if needed)
  → content detection → extraction/rendering → span selection (repo items)
  → sanitized bounded response, cached under scope + params
```

---

## Provider Model

`ProviderKind` enum: `HtmlScrape`, `JsonApi`, `StructuredApi`, `ApiKey`, `Local`.

44 registered providers across 4 search profiles:

| Profile | Providers |
|---------|-----------|
| `generic` | DuckDuckGo, Startpage, Yahoo, Mojeek, Brave (HTML), SearXNG |
| `coding` | + GitHub/GitLab/Gitea Code/Issues/Releases, Sourcegraph |
| `security` | + OSV, GitHub Advisory, NVD, CISA KEV, RustSec |
| `research` | + OpenAlex, Crossref, Semantic Scholar, arXiv, PubMed |

Profiles are advisory; unavailable providers are skipped with warnings, never global errors. Per-provider capability flags gate which roles a provider can serve; unsupported requested roles become explicit capability-skip attempts in the retrieval ledger rather than silent omissions.

---

## Cross-Cutting Invariants

These hold everywhere; deep dives assume them.

### Deterministic identity

All stable output IDs are FNV-1a 64-bit content hashes (`src/core/identity.rs`) with versioned prefix `eggsearch-id-v1\0`. Prefixes: `src_`, `fetch_`, `suggested_`, `loc_`, `doc_`, `chunk_`, `span_`, `bundle_`. URLs are canonicalized before hashing (lowercase scheme/host, strip `www.`, default ports, drop fragments, normalize percent-encoding). Never introduce random UUIDs into stable output types.

### Three-tier sanitization

All untrusted text flows through `src/core/sanitize.rs`:

| Tier | When Active | What It Does |
|------|-------------|--------------|
| Tier 1 | Always | Strip control chars + length bound |
| Tier 2 | `sanitize_output = true` | Frame in `<<<EXTERNAL_UNTRUSTED>>>` delimiters |
| Tier 3 | `sanitize_output = true` | Scan for prompt-injection marker patterns |

Production defaults `sanitize_output = true`; tests default to `false`.

### Soft failure semantics

The adapter always returns a `WebSearchResponse`; provider failures become `ProviderFailure` entries and warnings. MCP tools return `Result<serde_json::Value, ToolError>` mapped by `map_tool_result`: structured success, repairable isError with stable codes, invalid_params only for uninterpretable shapes, internal_error for server faults — not "a provider was down".

### Bounded everything

Per-origin concurrency, body byte caps, char caps on output, redirect limits, process groups + timeouts for git execution, aggregate read budgets for forge API walks. Truncation is recorded as evidence (`TruncationEvidence`); candidate-limit saturation alone does not claim truncation.

### Keyless core

No config file and no credential env vars must yield a healthy, useful server. Missing optional credentials cause provider-scoped skips with warnings.

### Additive schema evolution

Response schemas grow only via new optional fields; removal breaks corpus regression tests and downstream agents.

### Application-first Rust surface

The crate is application-first (Policy A): the stable contract is MCP tools
plus CLI. The Rust module tree is an implementation detail for the binary,
integration tests, and fuzz harnesses and carries no semver guarantee as a
general-purpose library. Intentionally reusable domain types live in
`src/core/`; engines, adapters, tool internals, and deployment/update
machinery remain `pub` only for in-tree linking and may change without a
major bump. See [maintenance.md](maintenance.md) for ownership and
extension rules.

---

## Feature Flags

| Flag | Purpose | Gate |
|------|---------|------|
| `mock` | Test-only mock engine harness | Integration/corpus tests (required) |
| `pdf` | PDF text extraction via `lopdf` | `src/fetch/pdf.rs` |
| `browser` | Headless Chrome/Chromium via CDP | `src/fetch/browser/` |
| `egress` | Listener-free HTTP/SOCKS proxy-chain route for provider upstreams only (source-build opt-in) | `src/fetch/egress.rs`; dynamic fetch stays direct |
| `live-smoke` | Live network smoke tests (implies `mock`) | Ignored by default |
| `live-mcp-smoke` | Real MCP-protocol live smoke; no `mock`, default `pdf`/`browser` remain enabled | Ignored by default |

Tests never require network access. Mock-backed live smoke: `cargo test --features live-smoke --test corpus_runner -- --ignored`. Real default-feature MCP smoke: `make live-mcp-smoke`.

---

## Config Structure

`$XDG_CONFIG_HOME/eggsearch/config.toml` (override with `--config`). Root type is `AppConfig`:

```toml
[search]
mode = "live"                    # live | offline
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = 15000
default_providers = ["duckduckgo", "brave", "yahoo"]
sanitize_output = true

[search.providers]
duckduckgo = true
brave = true
startpage = true
yahoo = true

[fetch]
enabled = true
timeout_ms = 8000
max_bytes = 2000000
max_chars_default = 12000
max_chars_cap = 50000
redirect_limit = 5
allow_private_network = false
allow_localhost = false
sanitize_output = true

[local]
enabled = false
roots = []
```

See [config.md](config.md) for the full type model and `docs/config.md` for operator reference.

---

## Quick Reference

```bash
make check                    # fmt + clippy + no-default compile + all-features tests + hygiene (= CI)
make release-check            # routine + docs + release build + publish dry-run
cargo test --locked --all-features          # full suite (see architecture/test-inventory.md)
cargo test --locked --features mock --test web_search_integration   # behavioral suite only

cargo run -- mcp stdio        # start MCP server over stdio
cargo run -- mcp serve        # start persistent loopback Streamable HTTP
cargo run -- search "query"   # CLI search
cargo run -- fetch <URL>      # CLI fetch
cargo run -- doctor --probe   # diagnose providers
```

---

[Core Types →](core.md) | [Metasearch Adapter →](meta.md) | [Search Engines →](engines.md) | [HTTP Fetch →](fetch.md) | [MCP Server →](mcp.md) | [CLI Commands →](commands.md) | [Integrations →](integrations.md) | [Startup →](startup.md) | [Testing →](testing.md) | [Build & CI →](build.md) | [Release packaging →](packaging.md)
