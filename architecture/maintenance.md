# Maintenance, Ownership, and Extension Guidance

**Purpose:** Keep the post-consolidation repository from re-concentrating into new monoliths. Contributor contract for adding tools, providers, workflows, parsers, and tests.

The crate is application-first: the stable contract is nine advertised MCP tools plus CLI, with the narrow `src/sdk.rs` application facade for native consumers. The remaining Rust module tree is an implementation detail for the binary, integration tests, and fuzz harnesses. Dependency flow: `core <- meta <- mcp <- commands`; `challenge_replay` depends on `fetch` and `meta` and is used by `mcp` and `commands`; `fetch` remains independent of `meta`. Factual claims about tools and providers must agree with the code; inventories below are guard-enforced, the rest is kept in sync by discipline.

---

## Ownership boundaries

Guard-enforced by `tests/static_guards.rs` (fail-closed). Transports call tool seams; tools call the `MetadataSearchAdapter`, never engines directly.

| Area | Owner module | Must not own |
|------|--------------|--------------|
| Tool validation + response shape | `src/mcp/tools/<tool>.rs` + shared `common.rs`; goal/workflow resolution in `canonical.rs` | Engine dispatch, RRF, workflow policy |
| Transport lifecycle | `src/mcp/server.rs`, `src/mcp/http.rs` | Domain orchestration (`build_*_plan`, `dispatch_subqueries`, `aggregate_rrf`, `convert_aggregated`, evidence analysis) — call tool seams instead |
| Search orchestration | `src/meta/adapter/` (invocation, advisory, status, web/repo/research/security execution, normalization, `selection.rs` as the single post-dispatch sequence, builders) | Engine-specific HTTP parsing |
| Search-result cache | `src/meta/search_cache.rs` (bounded LRU keyed by an FNV-1a digest, single-flight coalescer, counters); `adapter/web.rs` is the only consumer | Domain workflows, ranking, health recording on cache hits |
| Intent derivation | `src/meta/intent.rs` (pure lexical classifier, fixed precedence, reason codes, rollout switch) | Planner rewrites, provider routing, inference |
| Intent-aware routing | `src/meta/routing.rs` (deterministic intent→provider table, capability predicate per entry, dispositions) + `src/core/config/routing.rs` (`intent_mode`, `max_extra_providers`); the decision is applied in `provider_diagnostics/decisions.rs` | Query rewriting, ranking, removing or reordering a caller-supplied provider |
| Bounded challenge solving | `src/challenge_replay/` (shared detect/solve/replay/classify orchestration combining the fetch client with the solver; `altcha.rs` owns the page-published ALTCHA endpoint derivation; `cache.rs` owns the process-local, origin-keyed fetch-side pass-cookie cache) + `src/meta/challenge/` (`mod.rs` owns `SolveBudget`, `SolveOutcome`, `PassCookieCache` and the single solve-recording seam; `cookie.rs` owns pass-cookie lifetime parsing; `ledger.rs` owns the process-local solve ledger; `altcha.rs` and `anubis.rs` own one published scheme each) + `src/core/config/challenge.rs` | Interactive CAPTCHA, OCR, solving services, proxy rotation, user-agent spoofing; per-engine solver copies |
| Advertisement presets | `src/mcp/advertisement.rs` (preset table, preset filter, `next_actions` filtering seam) + `src/core/config/mcp.rs` (`tool_preset`) | Tool dispatch, tool removal, `response_detail` defaults |
| Excerpt economy | `src/mcp/excerpt_economy.rs` (response-wide budget, deterministic shingle suppression, counts) | Ranking, result ordering, stable IDs, whole-result removal |
| Provider health DTOs | `src/meta/provider_health_view.rs` (`ProviderHealthStatus`, `ProviderHealthView`, `ParseShape`) | Health recording or routing decisions (owned by `provider_diagnostics.rs`) |
| Upstream parsing | `src/meta/engines/<provider>.rs` via `EngineSearchRequest`; `mod.rs` owns `ScrapeShape`/`finalize_scrape`; captured fixtures under `tests/fixtures/engines/` | Workflow policy, role assignment, coverage |
| Shared workflow mechanics | `src/meta/workflow.rs` (`PlannedLane`, `WorkflowExecution`, `RetrievalAttemptSet`, `FetchCandidateSet`) + `fetch_ranking.rs` (`FetchCandidateBuilder`) | Typed domain semantics — `repo`/`research`/`security` keep their own planners, grouping, suggested-fetch builders on the shared primitives |
| Bounded dispatch | `src/meta/dispatch/` (`types` owns job/config/output types + capability partition; `execution` owns the bounded concurrent executor) | Engine-specific parsing, workflow policy, role derivation from `rq_` labels |
| Dependency parsing | `src/meta/dependency_parse/` (`mod` owns normalized `parse_dependency_file` dispatch, the `DependencyParseReport` seam, path-aware basename extraction, and Go vendor-manifest gating; `status` owns recognized structured syntax/document-shape validation; ecosystem submodules own one parser each; per-file budget truncation lives in the parsers, collection caps and finding index live in `meta/advisory_range.rs`) | Path/size/root validation, applicability policy |
| Local workspace | `src/meta/local/` facade + `local/scan.rs` (scan bounds and literal-hint filtering) + `local_backend.rs` (search orchestration), `local_inventory.rs` (git discovery/identity), `local_inventory_cache.rs` (cache), `local_symbols.rs` (structured parsing), `local_ignore.rs`, `safe_open.rs`; `src/process.rs` owns bounded process execution and process-group setup | Cross-owner logic; single cache abstraction only |
| Forge access | `src/meta/forge_adapter/mod.rs` facade; `policy.rs` owns endpoint/address/DNS/redirect policy; `budget.rs` owns bounded reads; `urls.rs` owns permalink construction; `github.rs`, `gitlab.rs`, `gitea.rs` own provider execution | Duplicated SSRF/credential/redirect policy or independent clients in per-host code |
| Evidence packaging | `src/meta/evidence_bundle.rs` (`build_evidence_bundle`: dedup, linking, caps, trust/provider summaries, gaps) | Ranking math and candidate ordering (owned by `fetch_ranking.rs`) |
| Fetch ranking | `src/meta/fetch_ranking.rs` (`FetchCandidateBuilder`, `rank_and_select`, scoring) | Domain source semantics and bundle packaging |
| Fetch execution | `src/fetch/` (client, limits, cache, origin, browser); `accept.rs` owns representation-policy selection and `negotiate.rs` owns the bounded Markdown→HTML fallback | Search ranking, evidence roles |
| Outbound HTTP transport | `eggfetch-core` (transport, pooling, TLS, decompression, deadlines, bounded reads, pinned routing, redirect mechanics, typed failures); optional `src/fetch/egress.rs` (`EggressDialer` beneath the eggfetch `Dialer` seam, provider-only, fail-closed, credential-indirected); rmcp transitively owns only its Streamable HTTP client transport | eggsearch-local reqwest clients or facades; SSRF/retry/truncation policy stays in eggsearch; dynamic `FetchClient` targets never use egress |
| Release/deploy surface | `src/platform.rs`, `src/update.rs`, `src/startup.rs`, `packaging/` | Search/fetch policy |
| Native SDK facade | `src/sdk.rs` delegates to the `src/mcp/tools/` handlers and owns only dispatch, config-backed shared state, and structured errors | Provider selection, validation, policy, projection, and tool semantics |

Overlap ratchets (each a named guard):

- `workflows_consume_shared_primitives` — domain suggested-fetch builders must use `FetchCandidateBuilder`; domain adapters must record via `RetrievalAttemptSet`.
- `evidence_bundle_owns_packaging_not_ranking` — bundle never owns ranking math (`FetchCandidateBuilder`, `rank_and_select`, `score_candidate`, `FetchRankReason`); ranking never owns bundle semantics (`build_evidence_bundle`, `EvidenceBundle`, `compute_gaps`).
- `canonical_helpers_have_single_owner` — `canonical.rs` owns `parse_repo_goal`, `parse_research_goal`, `parse_security_goal`, `resolve_repo_semantics`, `resolve_research_workflow`, `resolve_security_workflow`; domain tools call through `canonical::`, never duplicate.
- `suggested_fetch_group_helpers_stay_typed` — `recommended_extract_mode_for_group` look-alikes in research/security stay typed per domain (`ResearchResultGroupKind` vs `SecurityResultGroupKind`); over-deduplication across distinct group taxonomies is forbidden.
- `compatibility_dead_code_inventory` — `#[allow(dead_code)]` capped at 45 total, restricted to the documented file inventory (engines protocol fallbacks, startup platform policy, retrieval-state helpers, dispatch internals, local test helpers). New annotations outside the inventory fail; each retained path carries an exit condition (required compatibility, test-only, feature-gated, or removable).
- Dispatch layout: `src/meta/dispatch.rs` must stay decomposed (`mod` + `types` + `execution`); `types` owns `DispatchJob`/`DispatchConfig`/`DispatchOutput` but never `dispatch_parallel`; `execution` owns the executor. Dispatch never derives roles from `rq_` labels — roles come from `PlannedSubquery.intended_roles`; capability dispositions `PartiallySupported`/`Unsupported` map to `SkippedCapabilityUnavailable` with partial roles preserved.
- Dependency layout: `src/meta/dependency_parse.rs` must stay decomposed; `mod` owns `parse_dependency_file`, never `parse_cargo_lock`/`parse_go_mod`/`parse_pom_xml`.
- Tool/adapter layout: `src/mcp/tools.rs` and `src/meta/adapter.rs` must stay decomposed into directories; `src/mcp/tools/mod.rs` and `src/meta/adapter/mod.rs` must exist; `tests/integration.rs` must stay partitioned into behavioral suites.

---

## Extension rules

### New MCP tools

Dedicated module under `src/mcp/tools/` with shared validation in `common.rs` and goal/workflow resolution in `canonical.rs`. Register in `src/mcp/server.rs` via `#[tool]` attrs. Guard `stable_tool_registration_count_and_names` requires nine canonical tools plus three direct-call compatibility aliases:

Canonical: `web_search`, `fetch`, `knowledge_brief`, `provider_status`, `repo_search`, `repo_map`, `security_search`, `research_search`, `build_evidence_bundle`.

Compatibility aliases: `web_fetch`, `batch_fetch`, `repo_fetch`.

Count changes only when the tool-matrix, docs contract tests (`tests/docs_tool_names.rs`, derived from `server.rs`), and CodeGG integration docs move in the same change. Legacy `local_search` and `search_and_fetch` must never return.

### New engines and providers

- Engines implement `SearchEngine::search(&EngineSearchRequest)` with defaulted advisory methods. Unsupported capabilities stay explicit so dispatch emits capability-skip attempts instead of silent omissions.
- Providers declare the 24-flag `ProviderCapabilities`, add the ID to `KNOWN_PROVIDER_IDS` (44 registered IDs), document native-vs-local enforcement in `docs/provider-setup.md`, and extend `tests/provider_capability_contract.rs`.
- Native enforcement today, from the capability descriptors in `src/core/provider.rs`:
  - `brave_api` — safe-search, freshness/date-range, language, region, news, result timestamps
  - `exa` — freshness/date-range, domain filters, result timestamps
  - `tavily` — safe-search, freshness/date-range, language, region, domain filters, news
  - `serpapi` — safe-search, language, region
  - `kagi` — safe-search, freshness/date-range, region, domain filters, result timestamps
  - `hn_algolia` — freshness (`numericFilters=created_at_i…`)
  - `nvd` — declares freshness but is an advisory service that maps only `keywordSearch` upstream
  - Result timestamps only: `openalex`, `wikipedia`, `arxiv`, `pubmed`, `github_repositories`, and the forge issue/release engines
- Domain filters are natively enforced only by providers advertising `supports_domain_filters` — `exa`, `kagi`, `tavily` (guard: `domain_filters_are_native_only_for_exa_kagi_and_tavily`). All other domain filtering is local approximation.
- `serpapi` deliberately does not claim freshness (its `tbs` value syntax is undocumented upstream), and the keyless source-specific providers `wikipedia`, `arxiv`, `pubmed`, and `github_repositories` deliberately do not claim it. `arxiv` is the only `ProviderKind::StructuredApi` provider (additive variant; no existing wire value changed).
- Advisory outcomes stay provider-scoped and error-visible: no silent `if let Ok` around `lookup_advisory`/`query_advisories_by_package`; aggregate and scoped lookups surface `provider_id`, `CapabilityUnavailable`, `InterruptedByDeadline`, and `SkippedCapabilityUnavailable` rather than `Err(_) => continue`.
- Postprocess calls in `repo_search`, `research_search`, and `security_search` pass the workflow model (`workflow_model.as_ref()`), never `None`.

### Domain workflows

`repo`/`research`/`security` share `WorkflowExecution`, `RetrievalAttemptSet`, and `FetchCandidateBuilder` but keep typed planners, grouping, and suggested-fetch builders. Do not flatten into one generic workflow. Retrieval dimensions use the full `RetrievalDimensionState` vocabulary (`Satisfied`, `CompletedNoMatch`, `Failed`, `SkippedByPolicy`, `CapabilityUnavailable`, `Interrupted`, `Partial`, `NotApplicable`); the attempt ledger is validated by public `validate_attempt_ledger` with public `AttemptLedgerViolation`, summarized by public `summarize_retrieval_with_attempts` with `AttemptSummaryCounts`. Never take only `.first()` of `intended_roles` — expand across all roles. Security records two attempts per provider (`ManifestOrDependencyMetadata` plus `AuthoritativeSecurityAdvisory`), never one combined attempt. Native advisory budgets split into `MAX_NATIVE_ADVISORY_IDENTIFIERS` and `MAX_NATIVE_ADVISORY_PROVIDER_OPERATIONS` behind `NativeOperationBudget::reserve_identifier`/`reserve_providers`.

### New local parsers

Implement the bounded `SymbolBackend` seam (`src/meta/local_backend.rs` + `src/meta/local_symbols.rs`); regex remains the fallback. Budgets breach to partial/regex evidence, never failure. No workspace code execution. Git runs only through `run_bounded_command()` with concurrent stdout/stderr draining (threads, never sequential) and process-group kill on timeout/cap breach; `safe_open.rs` never uses path-based `std::fs::read`/`read_to_string`.

---

## File size ratchets

Ordinary source files must stay under 1,600 lines and 80 KB. Larger modules carry explicit ratchet ceilings enforced by `orchestration_module_size_ratchet` — split further rather than growing the module. The tool/adapter file list in `modular_tool_and_adapter_layout` additionally warns at 1,600 lines. Next-slice notes follow the table.

| Module | Max lines | Max bytes | Next slice / justification |
|--------|-----------|-----------|----------------------------|
| `src/meta/dispatch/mod.rs` | 100 | 81,920 | Facade only |
| `src/meta/dispatch/types.rs` | 400 | 81,920 | Types + capability partition |
| `src/meta/dispatch/execution.rs` | 2,300 | 100,000 | Split deadlines/telemetry/merge out of the executor loop; ~1,400 lines are pre-existing inline fault-injection tests |
| `src/meta/forge_adapter/mod.rs` | 1,200 | 81,920 | Facade and orchestration |
| `src/meta/forge_adapter/policy.rs` | 400 | 40,960 | Shared endpoint/address/DNS/redirect policy |
| `src/meta/forge_adapter/budget.rs` | 300 | 40,960 | Shared aggregate and per-response read bounds |
| `src/meta/forge_adapter/urls.rs` | 180 | 20,480 | Shared immutable URL construction |
| `src/meta/forge_adapter/github.rs` | 600 | 81,920 | GitHub execution and normalization |
| `src/meta/forge_adapter/gitlab.rs` | 500 | 81,920 | GitLab execution and normalization |
| `src/meta/forge_adapter/gitea.rs` | 550 | 81,920 | Gitea/Forgejo/Codeberg execution and normalization |
| `src/meta/local_backend.rs` | 2,700 | 100,000 | Move backend logic under `local/` |
| `src/meta/evidence_bundle.rs` | 2,200 | 81,920 | Owns packaging + gap analysis, never ranking |
| `src/meta/dependency_parse/mod.rs` | 800 | 81,920 | Dispatch + corpus tests |
| `src/meta/dependency_parse/cargo.rs` | 400 | 81,920 | One ecosystem per file |
| `src/meta/dependency_parse/npm.rs` | 400 | 81,920 | npm v1-v3/shrinkwrap |
| `src/meta/dependency_parse/yarn.rs` | 400 | 81,920 | Yarn Classic + shared selector helpers |
| `src/meta/dependency_parse/yarn_berry.rs` | 400 | 81,920 | Yarn Berry metadata/resolution |
| `src/meta/dependency_parse/go.rs` | 400 | 81,920 | One ecosystem per file |
| `src/meta/dependency_parse/python.rs` | 400 | 81,920 | Python requirements (PEP 508 subset) |
| `src/meta/dependency_parse/python_locks.rs` | 400 | 81,920 | Python poetry/uv/pipfile lock parsers |
| `src/meta/dependency_parse/pnpm.rs` | 400 | 81,920 | pnpm shared/importers + v6 |
| `src/meta/dependency_parse/pnpm_v9.rs` | 400 | 81,920 | pnpm v9 package IDs |
| `src/meta/dependency_parse/ruby.rs` | 400 | 81,920 | One ecosystem per file |
| `src/meta/dependency_parse/composer.rs` | 400 | 81,920 | One ecosystem per file |
| `src/meta/dependency_parse/maven.rs` | 400 | 81,920 | Maven POM structural parsing |
| `src/meta/dependency_parse/gradle.rs` | 400 | 81,920 | Gradle lockfile/build heuristics |
| `src/meta/dependency_parse/dotnet.rs` | 400 | 81,920 | csproj structural parsing |
| `src/meta/dependency_parse/nuget.rs` | 400 | 81,920 | NuGet lock target graphs |
| `src/meta/dependency_parse/containers.rs` | 400 | 81,920 | One ecosystem per file |
| `src/meta/dependency_parse/github_actions.rs` | 400 | 81,920 | One ecosystem per file |
| `src/meta/local_inventory_cache.rs` | 1,800 | 60,000 | Cache and inventory coordination remain here; bounded process mechanics now live in `src/process.rs`; next slice is cache ownership under `local/` |
| `src/meta/fetch_ranking.rs` | 1,600 | 81,920 | Ranking owner; ordinary-file ceiling |
| `src/meta/local_inventory.rs` | 1,600 | 81,920 | Ordinary-file ceiling |
| `src/meta/local_symbols.rs` | 1,600 | 81,920 | Ordinary-file ceiling |
| `src/meta/security_search.rs` | 1,700 | 70,000 | Security orchestration with native advisory + applicability pipeline; the inline test block now lives in `src/meta/security_search_tests.rs` |
| `src/meta/suggested_fetches.rs` | 1,600 | 81,920 | Ordinary-file ceiling |
| `src/meta/provider_diagnostics.rs` | 2,200 | 81,920 | Provider health + routing; serializable health DTOs moved to `provider_health_view.rs`; capability-skip semantics locked by dispatch guards; explicit-provider rejection classification (`ProviderRoutingError` + `resolve_explicit_providers`) is the next slice to extract if this needs to grow again |
| `src/meta/package_resolver.rs` | 1,700 | 60,000 | One resolver per ecosystem; next slice is moving the ten `resolve_*` implementations under a `package_resolver/` submodule |
| `src/meta/research_workflow.rs` | 1,900 | 81,920 | Research multi-source orchestration; typed workflow preserved, do not flatten into generic workflow |
| `src/meta/adapter/tests.rs` | 2,760 | 100,000 | Adapter behavioral fixtures only; production modules stay under ordinary ceilings |
| `src/meta/knowledge_delta/execute.rs` | 1,600 | 81,920 | Brief execution; ordinary-file ceiling. The sibling test modules (`next_action_tests`, `fallback_classification_tests`, `caller_cutoff_tests`, `cutoff_warning_tests`, `ladder_agreement_tests`, `empty_state_carveup_tests`, `seeding_advice_tests`) and the cutoff/model resolution rendering (`resolution.rs`) live under `src/meta/knowledge_delta/execute/` with their module paths unchanged |
| `src/meta/engines/startpage_tests.rs` | 1,800 | 81,920 | Startpage behavioral fixtures; the css-load, header-only metarefresh, and sha256 flows are the next slice to move into a sibling fixture module |
| `src/meta/challenge/anubis_tests.rs` | 1,750 | 81,920 | Solver fixtures and behavioral tests; the extension and sha256 fixtures are the next slice to move into a sibling fixture module |
| `src/core/security.rs` | 1,750 | 70,000 | Identifier parsing/normalization; the inline test block now lives in `src/core/security_tests.rs`; next slice is moving identifier + query-classification helpers into a `security/` submodule |
| `src/core/config.rs` | 2,090 | 83,000 | Serde surface for every section, including `[knowledge_delta]`, `[fetch.proxy]`, `[fetch.snapshots]`, and the `[fetch.browser]` resource posture (`resource_policy`, `js_heap_mb`) with its bounds; the inline test block now lives in `src/core/config/tests.rs`. Next slice is splitting the `[fetch]` section types, including proxy, snapshot, and browser posture settings, out of the root `AppConfig` |
| `src/core/provider.rs` | 2,800 | 115,000 | Capability/provider model; next slice is moving the capability matrix out of the provider type module |
| `src/fetch/span.rs` | 2,750 | 81,920 | Range selection and chunking; next slice is splitting the selection math from the file-walk plumbing |
| `src/fetch/client.rs` | 2,600 | 100,000 | Fetch/redirect/conditional paths plus inline tests; next slice is extracting the redirect loop shared by `fetch_internal` and `fetch_conditional` |
| `src/core/retrieval_status.rs` | 2,300 | 95,000 | Attempt ledger and role mapping; next slice is extracting the summarization passes |
| `src/fetch/pdf.rs` | 2,100 | 70,000 | Text/metadata/outline extraction; next slice is moving page-label and outline extraction to their own modules |
| `src/startup.rs` | 1,800 | 62,000 | Startup sequence and subsystem wiring; next slice is splitting per-subsystem bootstrap helpers |
| `src/core/identity.rs` | 1,750 | 60,000 | Canonicalization, FNV hasher, and stable IDs; next slice is moving URL canonicalization into its own module. **Canonicalization and ID semantics must not change when split** |
| `src/core/repo_fetch.rs` | 1,650 | 60,000 | Repo locator types and fetch planning; next slice is separating the locator model from the fetch planning |

---

## Hygiene

- **No comments** unless explicitly requested. `cargo fmt` required (CI fails on `cargo fmt --check`).
- **Stable IDs are content-derived FNV-1a** (`src/core/identity.rs`). Never random UUIDs; never change ID semantics (breaks corpus regression + cross-tool dedup).
- **Sanitize all untrusted text** through `src/core/sanitize.rs` / `sanitize_field()`.
- **Bound all untrusted I/O:** forge responses only via `read_bounded_body()` / `read_bounded_response()` / `read_with_budget()` under `ForgeReadBudget` (`src/meta/forge_adapter/budget.rs`); bounded process execution via `src/process.rs::run_bounded_command()` with concurrent stdout/stderr draining and group termination. Crate roots deny unsafe code; narrow allows live only in `src/process.rs` (session/process-group), `src/meta/safe_open.rs` (openat containment), and `src/fetch/browser/profiles.rs` (flock), enforced by the explicit inventory guard. Production sources never use raw `.output()`, `wait_with_output()`, or shell wrappers.
- **`commit_sha` comes from the resolved ref** (`resolved_ref_name`), not the entry object SHA (`build_entry_urls` suppresses `object_sha` with `let _ = object_sha;` and never passes it to permalink/browser/raw URL builders).
- **`CacheScope::Profile` uses the opaque profile ID**, never the display name. Profile-scoped browser fetches use the profile manager's opaque-ID-resolved `chrome-data` directory and configured runtime values.
- **Invalid explicit browser path is `ExplicitPathInvalid`** — do not fall back to auto-discovery.
- **`integrate` prints by default; mutate only with `--apply`** (atomic, backed up, `eggsearch` entry only, limited to supported client mutation paths). Inspect rendered output first. Never register `target/debug` binaries — require an installed executable or explicit `--executable`. Zed and existing OpenCode JSONC settings are print-only (no safe native editor).
- **Tool/probe inventories are code-derived** (`tests/docs_tool_names.rs` from `src/mcp/server.rs`, `tests/docs_provider_inventory.rs` from `KNOWN_PROVIDER_IDS`, `provider_capability_contract.rs` for native enforcement): never invent tool-like or provider names in docs; keep prose in agreement with the code. Do not generate narrative documentation from code.
- **Hot paths use shared immutable inventory/cache ownership** and score/select candidates once; preserve deterministic tie ordering when changing selectors. Keep owned-return compatibility wrappers at the boundary instead of reintroducing deep copies.
- **Fetch timeout overrides reuse the shared transport** for equal/shorter values and build one widened client for longer values; batch setup remains one adjustment per call.
- **Direct Tokio features stay explicitly qualified** in `Cargo.toml`; rmcp client and child-process features remain required for stdio `integrate --apply` verification. HTTP verification uses eggfetch.
- **Provider lists resolve through `resolve_providers()`** (validates enabled/known status); never hardcode. Missing credentials are provider-scoped skips, never global failures.
- **Updater and installer fallbacks stay narrow:** Cargo only for unsupported hosts or confirmed exact-asset HTTP 404; checksum, transport, identity, version, and candidate-identity failures are hard stops. Crates.io `max_stable_version` is the authority, never GitHub `latest`. Never supervise client-owned stdio; startup managers apply to persistent `mcp serve` only.

---

## Keep-in-sync lists

Kept in sync by discipline (not guards) plus `make packaging-check`:

- Packaging set: `packaging/release-targets.txt` + `packaging/release-inputs.txt` + release workflow + egress qualification matrix (`packaging/check-egress-qualify-contract.sh`, `tests/egress_qualify_contract.rs`, exact set equality with the provider-route construction seam) + installers + updater + install docs. Edit one, check them all.
- Test-inventory set: `architecture/test-inventory.md` + `architecture/testing.md` + `skills/eggsearch-dev/SKILL.md` when adding or renaming suites. The SKILL table is representative (78 suites exist); `architecture/testing.md` is the placement authority and `architecture/test-inventory.md` carries per-suite counts.
- Planning set: `plans/registry.md` + `plans/subsystems/` roadmap + `plans/closure/` record + the `architecture/` section that states the status + `AGENTS.md` when the summary changes. See the Plans registry section below and `skills/eggsearch-planning/SKILL.md`. This is the set that drifts most often: a status sentence in `AGENTS.md` outlives the milestone it described.
- Documentation set: `README.md` + `docs/` + `skills/`. Code-derived inventories (`tests/docs_tool_names.rs`, `tests/docs_provider_inventory.rs`, `tests/provider_capability_contract.rs`) catch wrong names and wrong capability claims, but nothing catches a stale version pin or an outdated milestone sentence — read those by hand.
- `CHANGELOG.md` entries are append-only history — never rewrite published entries.

Hygiene script (`packaging/check-repo-hygiene.sh`, part of `make check`) rejects tracked transcripts, ANSI dumps at the repo root, tracked build outputs, oversized unexpected root blobs, and editor temp files. Test/corpus fixtures under `tests/` and `docs/` are legitimate and never matched.

---

## Behavioral test naming

Historical `phase<N>_*` suite names are retired; use behavioral suite names. New tests extend the matching suite; new files only for distinct subsystems or specific bug classes.

| Suite | Covers |
|-------|--------|
| `tests/mcp_tools.rs` | MCP tool input validation and response shape |
| `tests/web_search_integration.rs`, `tests/web_fetch_integration.rs` | Web search/fetch contracts (`mock` required) |
| `tests/provider_routing.rs` | Provider selection and routing |
| `tests/provider_probe_conformance.rs` | Shared probe conformance (success/skip/failure/cooldown, descriptor source-of-truth) |
| `tests/repo_workflow.rs`, `tests/research_workflow.rs`, `tests/security_workflow.rs` | Domain workflow contracts |
| `tests/evidence_contract.rs` | Evidence bundle determinism |
| `tests/corpus_runner.rs` | Multi-step workflow regressions |
| `tests/property_*.rs` | Pure-function `proptest` coverage (sanitize, identity, fetch, render, local FS) |
| `tests/dispatch_fault_injection.rs` | Provider failures, timeouts, concurrency |
| `tests/forge_adapter.rs`, adversarial trocar corpora | Forge safety and malformed-input validation |
| `packaging/test-install.sh`, `packaging/test-install.ps1` | Packaging and installer behavior (not Rust suites) |

Unit tests for private functions live at the bottom of the source file. Preserve fixture provenance in file-level doc comments. Always re-run `cargo clippy --all-targets --all-features -- -D warnings` after adding tests. Criterion results are characterization on exact candidates; `make bench-check` is the deterministic compile gate, never a CI threshold.

---

## Plans registry

`plans/` follows the registry convention (`plans/registry.md`, process in `plans/003-planning-process.md`, operational checklist in `skills/eggsearch-planning/SKILL.md`). Check the registry for the active workstream before planning.

- Canonical `000`–`003` (specification, terminology, roadmap, process) stay stable.
- ADRs live in `plans/adrs/`; roadmaps in `plans/subsystems/`; handoffs in `plans/implementation/<subsystem>/NNN-*.md`; evidence gates in `plans/closure/<subsystem>/NNN-status.md`; history in `plans/archive/`; control surface in `plans/registry.md`.
- Status vocabulary: `proposed`, `ready`, `active`, `blocked`, `closing`, `closed`, `conditionally closed`, `superseded`, `archived`. `conditionally closed` names its outstanding condition explicitly and is not a softer `closed`.
- Current state (the registry is the authority when this sentence drifts): active roadmaps are **repository security, supply-chain, and maintenance hardening** (M001 conditionally closed via M007, M002 conditionally closed, M006 superseded by ADR-0014 (chromiumoxide `reqwest` edge accepted and guard-bounded), M007 conditionally closed pending a scheduled `dependency-security` run), **Python PyPI distribution** (M001–M003 closed, M004 blocked on ARMv7 physical evidence), **retrieval quality evidence extension** (closing), and **agentic retrieval integrity and context economy** (M001–M005 dependency-ready at baseline `cd81f4d`, no closure record yet). Tool-surface M001–M007 are closed, and **MCP tool-surface succession** M001–M004 are closed: the advertised inventory is nine tools with `repo_fetch` callable as a compatibility alias (ADR-0022).
- The **code duplication consolidation** roadmap (`plans/subsystems/code-duplication-consolidation-roadmap.md`) is `closed` with M001–M008 closed on the working tree above `fb9d653`; evidence is in `plans/closure/code-duplication-consolidation/`. It was maintenance-only and changed no tool, schema, or behaviour; ADR-0023's `RepoTarget` is the one locator field set.
- **Do not create unregistered work.** Closed workstreams (phases now under `plans/archive/phase-*.md`) are historical evidence — do not reopen or extend them; register new milestones under the owning subsystem roadmap.
- **Corrective work is a new plan** referencing the original milestone and closure record, never a silent amendment to an archived plan.
- Registry, roadmap status, and closure record for a milestone update in the same closure commit. Qualification is SHA-specific; re-qualify a different eventual release candidate before publication.
- A green CI run or a commit message is not closure evidence. Record blocked and unrun verification too.
- Planning-status prose is guard-enforced: `planning_status_consistency_no_closed_range_shorthand` requires repository-hardening documents to state M001/M002/M007 conditionally and M006 superseded by ADR-0014, and rejects a `M001-M005 closed` range shorthand.
- Edit `skills/` only; never edit the `.opencode/skills/` or `.agents/skills/` mirror symlinks directly.

---

## Guard index

`tests/static_guards.rs` and `tests/comment_house_style.rs` fail closed. Grouped here for navigation; the test bodies are authoritative.

- Tool and transport shape: `stable_tool_registration_count_and_names`, `no_direct_domain_orchestration_in_transport_modules`, `modular_tool_and_adapter_layout`.
- Bounded I/O and execution: `no_unbounded_forge_body_reads`, `all_forge_response_paths_bounded`, `forge_has_aggregate_byte_budget_type`, `no_unbounded_git_output`, `git_runner_drains_stdout_before_stderr_concurrently`, `no_path_based_reads_in_safe_open`, `no_object_sha_in_commit_urls`, `captured_production_processes_use_the_bounded_runner`, `shell_wrappers_rejected_in_production`, `process_session_setup_has_one_owner`, `crate_roots_deny_unsafe_code`, `unsafe_allow_inventory_is_explicit_and_minimal`, `scanner_rejects_new_file_process_capture`, `scanner_rejects_new_file_unsafe_and_shell`, `dependency_security_workflow_is_scheduled_and_dispatchable`, `planning_status_consistency_no_closed_range_shorthand`.
- Dispatch and advisory semantics: `capability_dispatch_preserves_partial_roles`, `no_rq_label_role_derivation_in_dispatch`, `no_first_only_intended_roles_conversion`, `no_silent_if_let_ok_around_native_advisory`, `native_advisory_outcomes_are_provider_scoped_and_error_visible`, `no_single_native_advisory_operations_constant`, `native_operation_budget_has_reserve_methods`, `record_package_outcomes_emits_two_attempts_per_provider`.
- Retrieval state shape: `retrieval_dimension_state_has_all_variants`, `validate_attempt_ledger_is_public`, `summarize_retrieval_with_attempts_is_public`, `dimension_status_has_state_field`, `response_summary_has_dimension_count_fields`.
- Decomposition and overlap: `orchestration_module_size_ratchet`, `decomposed_dispatch_layout`, `decomposed_dependency_layout`, `evidence_bundle_owns_packaging_not_ranking`, `canonical_helpers_have_single_owner`, `suggested_fetch_group_helpers_stay_typed`, `workflows_consume_shared_primitives`, `compatibility_dead_code_inventory`.
- Dependency and transport policy: `no_direct_reqwest_in_production_source`, `eggfetch_feature_budget_stays_bounded`, `tokio_feature_policy_stays_explicit`, `timeout_overrides_retain_the_shared_fetch_client`, `fetch_timeout_paths_use_effective_limits_for_request_and_validation`, `html_scrape_engines_use_automatic_decompression`, `default_features_ship_pdf_and_browser`.
- Egress scope: `egress_route_stays_out_of_dynamic_fetch`, `egress_route_stays_out_of_loopback_paths`, `egress_route_stays_out_of_browser_paths`, `egress_feature_budget_stays_bounded`.
- Smoke discipline: `no_process_exit_in_native_smoke_tests`, `no_fallback_mode_in_native_smoke`, `postprocess_called_with_workflow_model_for_non_web_tools`.
- Comment house style: `comments_carry_no_planning_artifact_reference`, `comments_carry_no_decorative_separator`, `comments_carry_no_append_only_marker`, `comment_corpus_stays_within_its_ratchet`, `comment_house_style_guard_detects_a_seeded_violation`.

---

## Verification for maintenance changes

```bash
make check
make docs-check
make bench-check
```

`make check` is fmt + clippy + no-default-features compile check + all-features tests + hygiene + dependency policy + packaging contract. Routine work stays network-free; live probes and native-forge smokes run only on explicit opt-in targets.
Start at `src/lib.rs` and `architecture/overview.md`; operator docs live in `docs/`.

---

[← Back to Overview](overview.md)
# Dependency evidence ownership

`core/security_applicability.rs` owns the ecosystem package identity matrix and
the typed advisory provenance compatibility decision. `meta/advisory_range.rs`
owns finding indexing and dispatch-level assessment matching;
`meta/security_search.rs` applies the provenance decision and preserves
distinct source/target assessments. `meta/dependency_parse/status.rs` owns
filename-aware syntax and document-shape status at the structured parser
boundary.
