# MCP Server Deep Dive

**Location:** `src/mcp/` (8 modules + `tools/` with 11 behavior modules plus `mod`/`common`/`canonical`/`tests`)
**Purpose:** Stable MCP protocol surface for AI agents: nine canonical tools over client-owned stdio or explicit loopback-only Streamable HTTP, backed by `MetadataSearchAdapter` and the bounded fetch pipeline.

Canonical tool names in this document are derived from `src/mcp/server.rs` (`#[tool(name = ...)]` registrations), excluding the `web_fetch`, `batch_fetch`, and `repo_fetch` compatibility aliases. There are exactly nine canonical tools. No other tool-like names are valid.

---

## Module Map

| File | Responsibility |
|------|---------------|
| `mod.rs` | Module declarations, `build_server(AppConfig) -> anyhow::Result<EggsearchServer>` factory, re-exports of `EggsearchServer`, `ServerState`, `Policy`, `McpPath`, `ServeOptions` |
| `server.rs` | `EggsearchServer`: rmcp `ServerHandler` impl, 12 `#[tool]` handlers (nine canonical plus three compatibility aliases), `apply_contract_metadata()`, FNV-1a `contract_fingerprint()`, `EGGSEARCH_INSTRUCTIONS` |
| `state.rs` | `ServerState`: shared `Arc`-wrapped config, adapter, fetch client, origin controller, cache, KEV client, local backend + inventory cache, browser handles |
| `policy.rs` | `Policy` (`Allow`/`Deny`), `live_allowed()`, `fetch_allowed()`, denial-message constructors |
| `tool_contract.rs` | Canonical `ToolContract` registry: purpose, use-when/not-for, domain, disclosure, annotations, keywords, aliases, related/next graphs, `discovery_text()`, `is_known_tool()` |
| `projection.rs` | `ResponseDetail` (`Compact`/`Standard`/`Diagnostic`) and per-tool `project()` reducers; `projection/brief_fields.rs` owns the brief field allowlist, `projection/brief_accounting.rs` owns brief field reduction, clipping, outline-tail trimming and budget accounting, `projection/brief_warning.rs` owns omission-warning pair creation, `projection/warning_views.rs` owns the deduplicated warning views, and `projection/content_budget.rs` owns web-fetch content-budget fitting |
| `output_schema.rs` | Per-tool `output_schema_for()`: compact stable-envelope object schemas (each <= 1200 bytes) |
| `http.rs` | Streamable HTTP service: `ServeOptions`/`McpPath` validation, router with `/healthz`, header/body bounds, request timeout, graceful shutdown |
| `tools/mod.rs` | Per-behavior modules with stable `tools::X` re-export paths (`run_*` + `*Args`) |
| `tools/common.rs` | `ToolError` taxonomy, `ToolErrorCode`, `RepairHint`, `map_tool_result()` single conversion seam, shared parse/selection helpers |
| `tools/canonical.rs` | Canonical `goal`/`sources`/`include` selectors with legacy `workflow`/`profile`/`mode`/`include_*` translators and repairable conflict errors |
| `tools/evidence_bundle.rs` | `build_evidence_bundle` args and the pure-local bundle builder; no `ServerState`, no adapter |
| `tools/knowledge_brief.rs` | `knowledge_brief` args and the cutoff-aware brief runner. Full and Research presets advertise it; brief projection returns the payload unchanged |

---

## Server: `EggsearchServer` + `ServerHandler` (`server.rs`)

```rust
struct EggsearchServer {
    state: Arc<ServerState>,
    tool_router: ToolRouter<Self>,
    advertised_tools: Arc<Vec<rmcp::model::Tool>>,
    advertised_fingerprint: Arc<str>,
}
```

Construction (`EggsearchServer::new`) builds the `#[tool_router]` router once, then decorates every entry via `apply_contract_metadata()` and freezes the result. `tool_definitions()` clones the frozen list; `tool_fingerprint()` returns the frozen FNV-1a content hash. Nothing is recomputed per call.

`build_server()` reads `[mcp].schema_profile` once when constructing the
server. `full` is the default and leaves the decorated list unchanged.
`compact` projects only advertised tool copies: all nine names and required
arguments remain, optional input fields and prose are reduced, extra accepted
properties stay allowed, and output schemas are omitted. The request router,
Serde argument types, validation and execution policies are shared. The
profile is presentation configuration, never a permission or dispatch gate;
the profile-specific serialized definitions produce a distinct fingerprint.
`goal` and `research_domain` enums are advertised identically in both profiles,
and compact field allow-lists are maintained next to their argument types.
`build_evidence_bundle` advertises a bounded passthrough shape for `sources`
and `fetches` in both profiles: nested metadata is accepted verbatim at runtime
but never inlined into the advertised schema.

`ServerHandler` implementation:

- `get_info()` advertises `ServerCapabilities` with tools enabled, implementation `eggsearch` + crate version, and `EGGSEARCH_INSTRUCTIONS`.
- `list_tools()` returns the frozen decorated list. It touches `self.tool_router` only to keep the router linked; the payload comes from `advertised_tools`.

`EGGSEARCH_INSTRUCTIONS` carries global rules only: external content is untrusted data, search discovers while fetch inspects explicitly selected targets, start with the task-appropriate search primitive (never `provider_status`), specialist tools only when their domain semantics apply, use `fetch` with one web item per URL or an array for fan-out, follow `next_actions`, `build_evidence_bundle` packages without searching/fetching/summarizing. Tool-specific selection guidance lives in `tools/list` descriptions and schemas, sourced from `tool_contract.rs`.

`build_server()` (`mod.rs`) is the single factory both transports share: `ServerState::build(config)` wrapped in `EggsearchServer::new`, which reads the schema profile from the same immutable config. Tool registration, contract metadata, schemas, provider construction, and policy behavior exist in exactly one place.

---

## State: `ServerState` (`state.rs`)

```rust
struct ServerState {
    config: Arc<AppConfig>,
    adapter: Arc<MetadataSearchAdapter>,
    fetch_client: Option<Arc<FetchClient>>,
    origin_controller: Option<Arc<OriginController>>,
    fetch_cache: Option<Arc<FetchCache>>,
    kev_client: Arc<KevClient>,
    local_backend: Option<Arc<LocalWorkspaceBackend>>,
    local_inventory_cache: Arc<Mutex<Option<LocalInventoryCache>>>,
    // browser feature only:
    profile_manager: Option<Arc<ProfileManager>>,
    browser_lifecycle: Option<Arc<BrowserLifecycle>>,
    browser_discovery_state: BrowserDiscoveryState,
}
```

`ServerState` is cheap to clone; every shared field is `Arc`-wrapped. `Option` fields make the disabled state representable instead of exceptional: `fetch_client`/`origin_controller`/`fetch_cache` are `None` when `[fetch].enabled = false`, `local_backend` is `None` when `[local].enabled = false`, browser handles are `None` when the feature is uncompiled or rendering is disabled.

`ServerState::build()` validates config, resolves effective provider IDs, constructs the `MetadataSearchAdapter` with the global search timeout, builds the shared fetch client/origin policy/cache from `[fetch]` limits, builds the KEV client, optionally initializes browser profiles/lifecycle/discovery, and builds the local workspace backend. `with_adapter()` is the test/custom-engine path: it takes a pre-constructed adapter and rebuilds only the fetch-side state from config.

`local_inventory()` returns the TTL-cached repository discovery snapshot (30 s TTL), re-walking configured roots on a blocking task on expiry. `fetch_client()` is a clone accessor; callers run the `fetch_allowed` policy check first so the `None` case is unreachable in production but cleanly reportable.

### Build pipeline details

`ServerState::build()` applies several operator-safety behaviors worth knowing when debugging startup:

- SearXNG misconfiguration warns instead of failing: requesting `searxng` in the provider list while `[search].searxng.enabled = false` or with an empty `base_url` logs a warning and the provider is skipped downstream.
- Providers listed in `[search].default_providers` but not effectively enabled each log a warning naming the fix (enable in `[search].providers`, configure a usable `[search].api` entry, or remove from defaults).
- Reserved-but-unapplied `[search].live` knobs (`user_agent`, `respect_robots_txt`) log warnings stating they are not yet applied, so operators are never misled into thinking they take effect.
- A `FetchClient` construction failure degrades to `fetch_client = None` with a warning (call-time failure) rather than aborting startup; the policy gate still reports the disabled state cleanly.
- Browser discovery runs once at startup and is frozen into `browser_discovery_state`, so `provider_status` never re-probes the filesystem per call.
- The local backend builds from `[local]` config and enables only on success; build failure warns and continues with local search unavailable.

---

## Transports: client-owned stdio + loopback-only Streamable HTTP

MCP transport is client-owned `mcp stdio` or explicit loopback-only `mcp serve`. Both go through `build_server`, so the tool contract, schemas, and policy are identical on either transport.

### stdio

The default agent transport. The client spawns the server and owns the process; JSON-RPC stays on stdout while normal logs go to stderr so stdout remains pure protocol.

### Streamable HTTP (`http.rs`)

`eggsearch mcp serve` runs rmcp's `StreamableHttpService` behind an Axum HTTP/1 listener. `ServeOptions` pins the bind address (`DEFAULT_BIND` `127.0.0.1:11320`) and path (`DEFAULT_PATH` `/mcp`); `validate()` rejects any non-loopback bind. `McpPath::from_str` rejects over-long paths (> 128 bytes), `/healthz` collisions, non-absolute or empty-segment paths, and characters outside `[A-Za-z0-9/-_.~]`, normalizing trailing slashes.

- `GET /healthz` returns bounded JSON with only service identity (`eggsearch`), readiness, version, and transport (`streamable-http`). It never touches providers and never creates an MCP session. Bodies over 256 bytes fail closed; responses carry `Content-Type: application/json` and `Cache-Control: no-store`.
- Request bounds: MCP POST bodies capped at 1 MiB (`MAX_REQUEST_BODY_BYTES`), header count <= 64, total header bytes <= 16 KiB, single header value <= 8 KiB, `mcp-session-id` <= 256 bytes. Oversize headers get `431`; overlong requests get `408` after `MAX_REQUEST_TIMEOUT` (120 s).
- Host/origin allow-lists are localhost-only (`localhost`, `127.0.0.1`, `::1` and matching `http://` origins). Session semantics and cancellation are owned by the rmcp service.
- Shutdown is graceful: Ctrl-C and Unix SIGTERM cancel a shared `CancellationToken`; the listener drains for at most `SHUTDOWN_DRAIN_TIMEOUT` (10 s) before the task is aborted. The cancellation-token entry point is retained for a future Windows SCM control handler.

---

## The 9 Tools

Registration lives in `server.rs`; behavior lives in `tools/`; semantics live in `tool_contract.rs`. Every handler clones `Arc<ServerState>` and delegates to `map_tool_result(run_*(...).await)` — except `build_evidence_bundle`, which is synchronous and takes only its args.

| Tool | Purpose | Key Parameters | Backend Path |
|------|---------|---------------|--------------|
| `build_evidence_bundle` | Deterministic packaging of already-selected evidence for handoff | `goal`, `sources`, `fetches`, `include_unfetched_sources`, `max_sources` (default 50, cap 200), `max_fetched_items` (default 20, cap 100), `max_total_chars` (default 100000, cap 500000), `response_detail` (accepted, identity-preserving) | Pure local: `meta::evidence_bundle::build_evidence_bundle`; no adapter, no fetch, no network |
| `fetch` | Bounded retrieval of one or more tagged web/repo targets | `items` (web or repo), per-item extraction/source/span/cache/render/focus controls, `max_items`, `max_chars_per_item`, `max_total_chars`, `timeout_ms`, `continue_on_error` | Shared web-fetch handler for web items and repo-item path; deterministic per-item projection |
| `knowledge_brief` | Cutoff-aware public-evidence delta | Query and model/cutoff, refresh, and related-topic controls | `tools/knowledge_brief.rs` cutoff-aware brief runner |
| `provider_status` | Diagnostic provider/capability report with optional bounded live probe | `probe`, `recipe_detail` (`none`/`summary`/`full`) | `adapter.provider_status()` + health registry; probe path uses the shared probe service |
| `repo_map` | Repository layout discovery without file contents | `owner`, `repo`, `ref`, `path`, security-policy toggles | `forge_adapter::fetch_tree` for supported hosts, `repo_mapper::build_fallback_response` otherwise; local backend when workspace-scoped |
| `repo_search` | Structured repository evidence discovery with grouped bundles | `query`, `goal`, `sources`, repo locator/package fields (`version`, `version_requirement`, and `package_namespace` require the `ecosystem` and `package` pair), `include_local` | `MetadataSearchAdapter::repo_search` (+ `LocalWorkspaceBackend` when local-only or mixed) |
| `research_search` | Multi-source evidence discovery with grouped bundles, no synthesis | `query`, `depth` (`quick`/`standard`/`deep`), `domain`, `goal`, `include` (`counterpoints`, `primary_sources`, `recent_discussion`, `security_considerations`) | `MetadataSearchAdapter::research_search` |
| `security_search` | Vulnerability/advisory retrieval with applicability context | `query`, `identifiers` (CVE/GHSA/OSV), `package`, `ecosystem`, `goal`, `include` (`kev`, `exploit_context`, `defensive_guidance`, `vendor_advisories`) | `MetadataSearchAdapter` security path (advisory engines + KEV client) |
| `web_search` | Live metasearch returning source cards, never page text or a synthesized answer | `query`, `max_results`, `intent`, `freshness`/`date_range`, `include_domains`/`exclude_domains`, `language`/`region`, `safe_search`, `excerpt_count` | `MetadataSearchAdapter::web_search` (+ `resolve_provider_routing` selection) |

All response-bearing search/fetch tools accept optional `response_detail`
(`brief`/`compact`/`standard`/`diagnostic`). Omitted detail is
`compact` in the `full` schema profile and `brief` in `compact`; explicit
per-call values win. `diagnostic` is opt-in and is the only detail that carries
the per-dimension retrieval tables. `provider_status` resolves the same
profile-aware default, so its omitted `response_detail` returns the compact
projection; it stays diagnostic-only as a role, and an explicit `diagnostic`
returns the full report unchanged.

### Per-tool notes

**`web_search`** — general web source discovery. `query` (1–512 chars, validated against `max_query_chars`); `max_results` resolved via `resolve_max_results` against `default_max_results`/`max_results_cap` with a clamp warning on both channels when downgraded. `freshness` and `date_range` are mutually exclusive. `include_domains`/`exclude_domains` are natively enforced only by providers advertising `supports_domain_filters`, otherwise locally approximated with `capability_enforcement` telemetry marking `enforced`/`approximated`/`not_enforced`. `intent = news` routes natively (Brave API news endpoint, Tavily `topic=news`). Returns source cards plus `providers_queried`/`providers_failed`, `warnings` objects (`provider_id`, `message`) and `structured_warnings`, trust markers, `routing_decision`, retrieval/conflict/role postprocessing, and `next_actions` pointing at `fetch`. Each web card also carries `display_title`, the un-fenced display title, beside the trust-framed `title`; the frame stays in force and `display_title` is additive citation metadata.

**`web_fetch`** — single-URL bounded inspection. `url` must be `http`/`https` and non-empty; `validate_fetch_target()` blocks SSRF vectors before any I/O. Supports `max_chars`, per-call `timeout_ms` override, `extract_mode` (`text`/`markdown`/`metadata_only`), `include_links`, PDF options, `cache_policy`/`max_cache_age_seconds`, deterministic `focus` chunk selection over already-extracted content (no extra traversal), and `render`/`browser_profile` escalation (feature-gated). Raw + derived cache tiers are consulted before any network fetch. Returns the fetch envelope (`url`, `final_url`, `status`, `fetched`, `truncated`, `text`, warnings, trust markers, transport metadata). `max_chars` owns the returned readable-text bound: it caps `text` at every `response_detail` level for text, HTML, PDF, and container documents, `offset`/`limit` pages inside it, and a request supplying both is bounded by the smaller value. `document.text_truncated` is set exactly when the return was clipped, never when the whole bounded window is returned.

Every fetch-built warning reaches the caller under a code that names its fact. The trust advisory is `untrusted_external_content` and keeps `severity: warning`, so naming the fact does not move the framing; a cut at a block boundary, workspace truncation, or batch/output-budget truncation is `fetch_content_truncated`; both selector outcomes are `selector_no_blocks`; `fetch_challenge_page` and `fetch_interstitial_page` name anti-bot challenges and non-document gates or shells; and `extraction_sparse`, `render_suspected`, `pdf_page_selection_applied`, and `prompt_injection_marker_detected` name their own facts. A challenge label requires a recognized interactive instruction in readable text, an Anubis or ALTCHA proof-of-work container, or fewer than 200 non-whitespace extracted characters plus a recognized title or markup marker; substantial text remains a document despite markup-only CAPTCHA widgets, Cloudflare `challenge-platform` scripts, or prose markers. HTTP and browser fetches publish the same typed marker fact once, with the unchanged hit-count message `possible prompt injection markers detected in fetched content: N hit(s)`. A producer message is matched on the text before its first `: ` separator, or on the whole string when it carries none. Only a message no entry covers stays `fetch_warning`. The string `warnings` list publishes `code: message` for a typed warning and the message alone for the fallback. Collection-window omissions use `fetch_items_windowed` when a returned range omits request items and `fetch_offset_past_end` when the zero-based offset is at or beyond `item_total`; they are distinct from text clipping.

**`batch_fetch`** — fan-out over web URLs and structured repo locators. Web items accept `extract_mode`, `include_links`, `pdf` (including the `web_fetch` page syntax per URL), `render`, `browser_profile`, cache policy/age, and deterministic focus controls, and run through the shared web-fetch handler so PDF derivation, browser authorization, cache scope, and profile locking match `web_fetch`. Invalid page syntax is rejected before any item fetch; page-count-dependent errors remain per-item. Repo items accept line/context windows, symbol or match-text selection, block expansion, `prefer_local`, and focus, and delegate to the repo-fetch handler. Workspace repo items retain the authorized root plus root-relative path semantics; the private `codegg/host-local-scope` metadata is forwarded unchanged from the server wrapper, never widened. Local PDFs are extracted only through that workspace path and do not gain page-selection options. `max_items` bounds the call, `max_chars_per_item` bounds each item's returned `text` (an item's own `max_chars` narrows it and document `offset`/`limit` pages inside it), and aggregate `max_total_chars` budgets the collection; `timeout_ms` builds a one-off widened client only when longer than the shared default, otherwise the shared transport is reused. `continue_on_error` defaults to true. Focus is a deterministic projection and is excluded from stable-ID computation. Results preserve request order and per-item failures alongside aggregate telemetry (requested/completed/failed/truncated, focused items/chunks/chars, budget exhaustion, cache hit/revalidated/miss/bypassed/not-cacheable). A repo item 404 identifies its requested host, repository, path, and ref and recommends `repo_map` to discover valid paths. For an addressed web text window, compact and standard projections omit duplicate document blocks/chunks while diagnostic preserves them; batch payload-character counts are recomputed from the projected response.

**`provider_status`** — diagnostics, never a first research step. Cheap process-local mode by default (`probe = false`): descriptors with `routable`/`skip_code`, health snapshots/views, `code_hosts`, `server_capabilities`, `tool_capabilities`. `probe = true` runs bounded concurrent liveness checks through the shared probe service (the same service as CLI `doctor --probe`); non-routable providers report `skipped` with a stable skip code rather than a network failure. `recipe_detail` controls workflow-recipe verbosity (`none`/`summary`/`full`). Patches the `local_workspace` descriptor from `local_backend` presence. It accepts `response_detail`: an omitted value resolves through the same profile-aware default as the other tools, so the default response is the compact projection, and `diagnostic` returns the full report.

**`repo_search`** — codebase investigation across source, docs, issues, releases, and package metadata. `goal` selects the workflow (with `debug` enabling exact-error behavior); `sources` overrides the goal defaults; repo locator/package fields scope the search; `version`, `version_requirement`, and `package_namespace` require the `ecosystem` and `package` pair and unpaired requests are rejected with `invalid_semantic_value` and a field-scoped repair; `include_local` mixes in the workspace backend. When `[search].mode = "off"` only the local-only path is allowed. Returns grouped bundles (docs, code, issues, releases) with resolved hints, telemetry, package resolution, and security context. With no native code-search provider, fallback subqueries are prefixed with `repo:<owner>/<repo>` when a locator resolves; `repo_hints_not_enforced_natively` does not claim qualification when no locator resolves. Legacy `profile`/`mode`/`workflow`/`include_*`/`providers`/`timeout_ms` are accepted but hidden (see canonical section below).

**`fetch` repo items** — known-file inspection uses `type: "repo"` with `host`, `owner`, `repo`, and `path`, plus optional `ref_name`, `commit_sha`, line ranges, symbol selection, block expansion, and `prefer_local`. A repo item with no `ref_name` resolves the host default branch (`HEAD` on GitHub, GitLab, and Codeberg; `main` on Gitea and Forgejo) and reports it in `ref_resolved`. A span, line-range, symbol, or character-clamped response carries `text` and `lines` and sets `document` to null, so the whole-file document never rides along. In `compact` and `brief`, a full-file repository item carries `text` and omits the duplicate `lines` array; `lines` stays for a span, symbol, or explicit line range. Workspace items resolve through the local backend and bypass the fetch policy (no network I/O); remote items resolve to a canonical forge raw URL under fetch policy. Control chars are stripped per line, injection markers scanned when `sanitize_output` is set, and trust markers recorded.

**`repo_map`** — orientation before search: repository tree without file contents. `owner`/`repo` plus optional `ref`/`path`. Supported forge hosts go through `forge_adapter::fetch_tree` under a bounded endpoint policy with timeout fallback; anything else (or timeout) returns `repo_mapper::build_fallback_response` with explicit `mode_reason` telemetry. `host` is optional and defaults to GitHub under live dispatch, matching `repo_fetch`; the off-mode local-only path infers nothing and stays network-free. A failed forge lookup keeps its specific `structured_warnings` code (`forge_rate_limited`, `forge_auth_required`, `repo_ref_not_found`) beside the fallback notice. Workspace-scoped requests use the local backend under the local-only policy path. Never a substitute for search or fetch.

**`security_search`** — advisory retrieval with applicability context. `query` plus optional `identifiers` (CVE/GHSA/OSV), `package`/`ecosystem` scoping, `goal` (defaults to `security_review`), and `include` toggles for KEV, exploit context, defensive guidance, and vendor advisories. Runs the adapter security path over advisory engines (OSV, GitHub Advisory, NVD, CISA KEV via `kev_client`, RustSec). Returns normalized vulnerability metadata (severity, affected versions, fixes) grouped with applicability context. `goal` resolves through `parse_security_goal`, whose complete accepted vocabulary is advertised as `SECURITY_GOAL_VALUES` (the repo goal set).

**`research_search`** — grouped multi-source evidence for complex architectural/comparative questions. `query` plus `depth` (`quick`/`standard`/`deep`), `domain`, `goal` (mapped through `parse_research_goal` onto `ResearchWorkflow`), and `include` toggles. Runs `MetadataSearchAdapter::research_search` with the research planner (claims/gaps/conflicts, depth control, semantic roles). Returns evidence grouped by quality and class with subqueries, source-quality, and workflow-context metadata. Does not synthesize answers and does not fetch pages.

**`build_evidence_bundle`** — pure local packaging of already-selected `sources` and `fetches` into a portable `EvidenceBundle` with trust summary and gaps. Synchronous (`run_build_evidence_bundle` takes only `EvidenceBundleArgs`, no `ServerState`). No adapter, no fetch, no network, no summarization. `include_unfetched_sources` (default true) and the three `MAX_*_CAP` bounds reject over-cap values as repairable `budget_invalid` errors, and an empty `sources` + `fetches` pair is rejected outright. `response_detail` is accepted but identity-preserving: all three modes return the identical canonical bundle. Entries may be passed verbatim: a fetch result's `ok` flag and nested `response` envelope (`text`, `url`, `final_url`), and a source card's `stable_id`, are normalized on input without widening the advertised schema.

---

## Per-Tool Module Pattern and the `map_tool_result` Seam

Every tool module follows one pipeline:

1. **Validate** — parse and bound args (`WebSearchRequest::validate`, URL scheme checks, `max_chars`/`timeout_ms` > 0, locator shape, canonical enum parsing). Uninterpretable invocation shapes become `ToolError::InvalidRequest`.
2. **Policy** — `live_allowed()` for search-path tools, `fetch_allowed()` for fetch-path tools. Denials name the tool and the config knob to flip.
3. **Adapter/fetch** — call `MetadataSearchAdapter` (`web_search`, `repo_search`, `research_search`, security path) or the shared `FetchClient`/forge/local path. Provider failures stay soft (warnings + `providers_failed`); total failure of every selected provider is an internal error, not a semantic one.
4. **Sanitize** — untrusted text flows through `core::sanitize` tiers; trust markers, injection-hit warnings, and the generic-context-untrusted warning are attached here.
5. **JSON via one seam** — return `Result<serde_json::Value, ToolError>`; `server.rs` maps it with `map_tool_result()` (`tools/common.rs`). No handler repeats the conversion.

`map_tool_result` is the single result/error boundary:

- `Ok(value)` → structured success (`CallToolResult::structured`: native `structuredContent` plus a text JSON fallback for older clients).
- `ToolError::Validation` (legacy) and `ToolError::Execution { code, message, data, repair }` → repairable `isError: true` tool result with a stable `code` and bounded `RepairHint { field, accepted[<=20], suggested_value }`. Stable codes: `invalid_semantic_value`, `conflicting_arguments`, `capability_unavailable`, `provider_unavailable`, `policy_denied`, `budget_invalid`, `locator_invalid`, `manual_interaction_required`, `upstream_failed`, `plan_mismatch`, `document_unavailable`. Legacy `Validation` strings are code-inferred so old call sites stay repairable without a flag day.
- `ToolError::InvalidRequest` → JSON-RPC `invalid_params`. Reserved for shapes that cannot be interpreted at all.

For repairable errors, the envelope's `field` names a field the caller must change, never one they set correctly. For mutually exclusive knobs it names the later knob in request declaration order (`date_range` after `freshness`). `repair.accepted` carries known vocabularies: the `intent` values (`web`, `docs`, `code`, `issues`, `releases`, `security`, `news`), cutoff `precision` values (`day`, `month`, `year`, `unknown`), strict enum/freshness/include/workflow/severity/ecosystem/symbol-kind accepted lists, and item shapes accepted by the legacy `batch_fetch.urls` alias (`{"type":"web","url":"<url>"}`, `{"type":"repo","owner":"<owner>","repo":"<repo>","path":"<path>"}`, `{"type":"site","url":"<url>"}`). Strict parsers and canonical selectors populate `field`/`accepted` and the matching `repair` fields directly; compatibility alias hints stay in the message. Conflicting canonical goal/workflow or include/source selections return `conflicting_arguments` with the field to align (`workflow` or the legacy flag name).

The shared server dispatch checks top-level request keys before tool argument decoding: unknown keys are rejected, except keys beginning with `_`. Repairable fetch-item validation preserves the failing field path (for example `items[0].render`) and lists accepted values in the repair data.
- `ToolError::Internal` → JSON-RPC `internal_error` without stack traces. Reserved for server faults.

For the opt-in screenshot path, `web_fetch` and `batch_fetch` use an
image-capable `ToolOutcome` at the server seam. Its structured JSON stays the
ordinary tool response; validated PNG bytes are appended as native `image/png`
content blocks and never enter `structuredContent`. In batch results, a sanitized
text association names the original zero-based item index and label before each
image, and attachments preserve input order. Screenshot-bearing batches are kept
synchronous because the deferred task result path carries JSON only.

rmcp input-schema decode failures surface as `isError` tool errors in the pinned release; only true protocol failures (malformed JSON-RPC, missing negotiation headers) remain JSON-RPC errors on the wire.

### Shared helpers (`tools/common.rs`)

Beyond the error seam, `common.rs` owns the helpers every tool module reuses:

- Strict enum parsing (`parse_strict_enum_arg`, `parse_strict_freshness`, `parse_symbol_kind_arg`) — unknown values return structured `InvalidSemanticValue` executions carrying the rejected field and canonical accepted vocabulary in `field`/`accepted` and `repair`; alias hints stay in the message. `parse_code_host_arg` returns a structured `ProviderUnavailable` naming `host` and the accepted alias spellings. Legacy `Validation` producers stay code-inferred and the repair parser recognizes their enum, freshness, range, and list messages, including batch `item N:` and `invalid request:` prefixes.
- Selection-stage ledger merging (`skip_reason_to_attempt`, `merge_selection_stage_attempts`) — provider-selection skips from `resolve_provider_routing` are converted into `RetrievalAttempt` entries and folded into the response `retrieval_summary`, so capability/policy skips are explicit attempts rather than silent omissions. Each converted skip carries the owning request's normalized query fingerprint (the effective selector query for security search) rather than a provider-ID placeholder.
- Fetch-side constructors (`cached_document_response`, `derived_cache_entry`) — rebuild typed `WebFetchResponse` values from raw/derived cache entries with correct trust markers, truncation state, and transport metadata.
- Browser helpers (feature-gated: browser fetch helper, `browser_manual_interaction_error`, `browser_profile_requires_attention_error`, `browser_unavailable_error`, `browser_deadline_exceeded_error`) — profile-scoped lifecycle handling and the manual-interaction error vocabulary, reusing the stable `ToolErrorCode` set with preserved `data` payloads.

---

## Canonical Selectors vs Hidden Advanced Fields (`tools/canonical.rs`)

Ordinary agent schemas stay slim. The canonical vocabulary is:

- `goal`: advertised in full by `REPO_GOAL_VALUES` — short spellings (`understand`, `architecture`, `debug`, `migration`, `security`, `dependency`, `performance`, `compare`, `pre_change`, `post_change`), workflow ids (`api_comprehension`, `repository_architecture`, `error_investigation`, `version_migration`, `security_review`, `dependency_evaluation`, `performance_investigation`, `comparative_research`, `pre_change_evidence`, `post_change_review`), and compatibility aliases (`api`, `repo_architecture`, `error`, `research`, `comparative`, `pre-change`, `prechange`, `post-change`, `postchange`).
- `sources` (`repo_search`): `code`, `docs`, `registry`, `issues`, `pull_requests`, `releases`, `examples`, `changelog`, `migration_guides`, `security` (see `REPO_SOURCE_VALUES`).
- `include` (`research_search`): `counterpoints`, `primary_sources`, `recent_discussion`, `security_considerations` (see `RESEARCH_INCLUDE_VALUES`); (`security_search`): `kev`, `exploit_context`, `defensive_guidance`, `vendor_advisories` (see `SECURITY_INCLUDE_VALUES`).

Each tool advertises its complete accepted goal vocabulary (`REPO_GOAL_VALUES`, `RESEARCH_GOAL_VALUES`, `SECURITY_GOAL_VALUES`), including the native `WorkflowKind`/`ResearchWorkflow` ids and compatibility aliases, and the parsers gate on membership in those constants so an advertised enum never rejects a runtime-accepted value. Shared spellings such as `understand`, `debug`, `compare`, `pre_change`, and `post_change` keep per-tool workflow mappings.

`canonical.rs` resolves these into typed planner inputs: `resolve_repo_semantics()` (goal → `WorkflowKind` + implied `SearchProfile`/`RepoSearchMode`, with `debug` implying `ExactError`), `resolve_repo_sources()` (tokens → `include_*` booleans), `resolve_research_workflow()` / `resolve_research_includes()`, `resolve_security_workflow()` / `resolve_security_includes()`.

Advanced fields (`providers`, `timeout_ms`, `profile`, `mode`, `workflow`, legacy `include_*`) remain accepted at runtime but are hidden from `tools/list` input schemas (`#[schemars(skip)]`). When both forms are present they must agree; disagreement is a repairable `ConflictingArguments`/`InvalidSemanticValue` error with a bounded repair hint, never a silent override. Unknown tokens are `InvalidSemanticValue` with the accepted list echoed.

Wire compatibility aliases are serde-only spellings for agents trained on other
search/fetch servers. `web_fetch` accepts `max_length` for `max_chars`,
`start_index` for `offset`, and `question` or `prompt` for `focus`. An alias is
not a second schema property: the canonical field's description names the
accepted spelling, and sending a canonical field together with its alias is a
duplicate-field deserialization error (a repairable invalid-arguments result),
not a silent precedence rule. The `web_fetch`, `batch_fetch`, and `repo_fetch` aliases remain directly callable but are not advertised; aliases never change validation, budgeting, or
response shape, and they do not change error-message decoration where they overlap the
canonical tool.

---

## Semantic Contract (`tool_contract.rs`)

One `ToolContract` per stable tool is the authoritative source for selection semantics:

- `name` — canonical `tools/list` name.
- `description` — concise selection-oriented text (budget: `MAX_TOOL_DESCRIPTION_LEN` = 300 bytes), applied verbatim to `tools/list` by `apply_contract_metadata()`.
- `purpose` / `use_when` / `not_for` — one-phrase capability, selection trigger, explicit non-goal.
- `domain` — `web`, `fetch`, `repository`, `security`, `research`, `evidence`, `diagnostic`.
- `disclosure` — advisory host hint only, never policy-enforcing: `core` (`web_search`, `fetch`, `repo_search`), `deferred` (specialists), `diagnostic` (`provider_status`).
- `read_only` / `destructive` / `idempotent` / `open_world` — static MCP annotation hints, always emitted explicitly. All nine tools report `readOnlyHint=true`, `destructiveHint=false`, and `idempotentHint=true`; all except `provider_status` and `build_evidence_bundle` report `openWorldHint=true`. `provider_status` uses `openWorldHint=false` even though `probe=true` performs bounded live checks, because annotations never vary by arguments.
- `keywords` — discovery terms (e.g. `cve`, `ghsa`, `kev` for `security_search`; `batch`, `fan-out` for `fetch`).
- `aliases` — discovery-only index names (e.g. `websearch`, code-search alias, `deep_research`). Never wire names; never valid in `next_actions`.
- `related_tools` / `next_tools` — semantic neighborhood and likely follow-ups (e.g. `web_search` → `fetch`; `repo_search` → `fetch`, `repo_map`).
- `discovery_text()` — concatenates name, domain, disclosure, purpose, guidance, keywords, aliases, and both graphs into one indexable string for host BM25/keyword catalogs. It is registry metadata independent of the active preset, so hosts must apply the preset before hydration. Hosts index this text without returning full schemas in ordinary discovery results.
- `is_known_tool()` — the harness filter for `next_actions` targets. Unknown or malicious names never widen execution authority.

The registry is tested sorted, unique, and exactly nine entries.

---

## `tools/list`: Name-Sorted Advertisement + FNV Fingerprint

Advertisement is a three-stage pipeline with a fixed order: contract
metadata is applied first, then the compact schema projection, then the preset
filter from `[mcp].tool_preset`. The `ToolRouter` is built from the unfiltered
set, so dispatch never consults the advertised copy — this is what makes a
hidden tool still callable. The active preset is logged once at construction as
`mcp advertisement preset=… schema_profile=… advertised=… hidden=…`, and
`provider_status.mcp_advertisement` reports `tool_preset`, `schema_profile`,
`advertised_count`, `advertised_tools` and `hidden_tools`. No `tools/list._meta`
signal is emitted, deliberately: `MetaObject` is SEP-owned and a strict client
may reject unknown keys.

`next_actions` filtering happens at the single `EggsearchServer::respond` →
`filter_payload` seam and covers top-level `next_actions`,
`workflow_coverage.next_actions`, `evidence_gaps[].recommended_actions`,
`step_tools`, and `steps`/`fallbacks`. Drops are counted in the additive
`next_actions_omitted` total and, when any pointer is dropped, in the additive
`tool_pointers_omitted` breakdown (`next_actions` includes projection drops and
`recommended_actions`; `steps`; `fallbacks`; `step_tools`); pointer entries
without a string `tool` are dropped and counted, never rewritten into another
tool, and `full` is a strict no-op. `provider_status` reports its recipe
pointers with `next_actions: 0`. Every non-`full` preset is closed under
`ToolContract.next_tools` by test, so a preset cannot advertise a tool whose
follow-up suggestions name a hidden one.

---

## The Unknown-Field Boundary and the Accepted-Argument Set

`EggsearchServer::argument_rejection` is the request boundary. It rejects an
argument key that no accepted set names, as a repairable `invalid_request`
envelope that names the field and lists the accepted fields, and it tolerates
`_`-prefixed private metadata.

The accepted set comes from the tool's own argument schema — the router's
unprojected `inputSchema` — unioned with `HIDDEN_ARGUMENT_KEYS`. It never
comes from the advertised schema, because the advertisement is a presentation
of that contract and a presentation may not narrow it. Three kinds of omission
are therefore invisible to the advertisement and still accepted: the
`#[schemars(skip)]` fields, the serde aliases listed in `HIDDEN_ARGUMENT_KEYS`,
and the arguments a schema profile projects out of an advertised schema.

**The set is resolved per tool, not by enumerating the inventory.** The
boundary looks the named tool up through the router's own per-tool lookup and
reads the properties of that one definition's unprojected `inputSchema`; the
advertised copy stays as the fallback for a tool the router does not hold.
The boundary runs before every dispatch, including for a call whose arguments
are entirely valid, so it must not clone every registered tool to answer a
question about one of them: the router's whole-inventory enumeration collects
and sorts all of them, while the per-tool lookup returns a borrow of the one
definition. Both resolve the same definition and apply the same `disabled`
filter, so the accepted set is unchanged.

Two guards keep the property. A source-level guard fails when the request path
enumerates the inventory again, and a unit guard asserts that the per-tool
lookup yields the same property set as the whole-inventory enumeration for
every routed tool, so a substitution cannot silently change the accepted set.
The per-tool lookup is part of the declared `rmcp` floor, so the boundary
depends on no API newer than the version the crate already requires.

Acceptance at the boundary is not honouring the argument. The three near-miss
keys `cutoff`, `cutoff_date`, and `knowledge_cutoff` are accepted at the
boundary so that `knowledge_brief` can answer them with a precise
`invalid_semantic_value` repair naming `cutoff_override` instead of an
unknown-field rejection, and the advertised `cutoff_override` description
says they are rejected. A description may name a boundary-accepted key only
when it also states what the tool does with it.

**A presentation profile may not narrow what the interface accepts.** With
`[mcp].schema_profile = "compact"`, `apply_compact_profile()` rewrites each
advertised `inputSchema` to the tool's compact allow-list plus its required
arguments; the arguments it removes stay callable. With
`[mcp].tool_preset`, a tool the preset does not advertise is admitted through
the router definition, and an advertised tool is admitted through the same
definition. Both admission paths accept the same arguments for the same tool,
and they accept them under both schema profiles.

Two consequences follow. A tool description may name an argument the compact
schema does not advertise, and that argument is still the right one to send.
And the repair envelope's `accepted` list names every argument the tool
accepts, not the subset a profile advertises, so a caller that mistypes a
field sees the full set once, at the point of failure.

## Offset windows, progress, and tasks

`web_fetch`, `batch_fetch` and `research_search` accept optional `offset` and
`limit` for random access. A read is the original request re-specified with the
window: the request-plan key is derived server-side from the fields that define
the document or set, is never echoed by the caller, and deliberately excludes
`offset`/`limit`. There is **no server-side addressing state** — no window,
offset or page is retained across calls, so a window is a pure function of the
request and the cached document.

The unit and the ceiling differ by tool:

- `web_fetch` addresses characters of the addressable document text: every
  chunk text joined by a single `\n`, measured before control-character
  stripping and before trust framing. `offset` is zero-based; `limit` defaults
  to the effective `max_chars` window and is clamped to `[fetch].max_chars_cap`.
- `batch_fetch` addresses the request item list. `offset` is a zero-based item index; `limit` counts items, defaults to `max_items`, and is clamped to `[fetch].batch_max_items_cap`.
- `research_search` addresses non-empty result groups. `limit` defaults to the
  `max_groups`-derived page size and is clamped to `RESEARCH_PAGE_GROUPS` (14).

All windows are half-open `[from, to)` and clamp rather than error: `web_fetch` ranges count Unicode scalar values, `batch_fetch` ranges count zero-based item indexes, and `research_search` ranges address result groups: `offset >= total` returns an empty window with `from == to == total`
(and `text == ""` for `web_fetch`). A response is **addressed** when at least
one of `offset`/`limit` is supplied. Addressed responses carry window keys, and
`batch_fetch` also carries them when its resolved item window omits an item
(a `max_items` or default-cap truncation), so an omitted tail is visible without
an explicit address. `with_addressing_keys` (`tools/common.rs`) declares the key
strings once:

| Tool | Keys added |
|------|------------|
| `web_fetch` | `text_from`, `text_to`, `text_total`, `doc_id`, plus `next_offset` when more text remains |
| `batch_fetch` | `item_from`, `item_to`, `item_total`, plus `next_offset` when more items remain |
| `research_search` | `group_from`, plus `next_offset` when more groups remain, `aggregate_scope: "document"`, `total_groups` and `returned_groups` |

`web_fetch` also adds `focus_scope: "document"` whenever a non-null `focus`
accompanies an addressed read, because focus selects over the whole document
and is not recomputed per window. `text_total` is the Unicode scalar count of
every chunk text joined by a single `\n`, measured before control-character
stripping and before trust framing; it is not duplicated inside `document`, and
`document.text_chars_returned` stays window-scoped. `doc_id` is the
deterministic `doc_<16hex(url, title, kind)>` document identity — stable and
never random, but not a content hash, so two different bodies at one URL under
one title share it.

A call that sends neither `offset` nor `limit` receives the pre-M020 payload
with no addressing key added. `limit = 0` is `invalid_semantic_value` with
`repair.field = "limit"`; a `limit` above the server maximum is clamped and
reported in `structured_warnings` under `max_results_clamped`. A request whose
caller-supplied plan bound the server had to clamp is `plan_mismatch`
(`focus_max_chars` above `[fetch].max_chars_cap` for `web_fetch`; `max_items` or
`max_total_chars` above their `[fetch]` caps for `batch_fetch`; `max_results`
above `[search].max_results_cap` or `max_per_group` of 0 for
`research_search`). An addressed `web_fetch` request that produced nothing to
address — an unfetched page, `extract_mode: "metadata_only"`, or a document
with no chunks — is `document_unavailable`, distinguishable from
`upstream_failed`.

Reading by offset never widens a bound: the effective timeout is
`min(caller timeout_ms, [fetch].timeout_ms)`, and no call exceeds its character,
item, or group ceiling. `chunk_id` remains the citation and evidence address;
offsets are for reading and chunk ids are for citing.

`src/mcp/progress.rs` emits progress only when the request carries
`_meta.progressToken`. Fixed phases are `plan`, `dispatch n/m`, `extract`,
`merge`, `group`, `project`; notifications are rate-limited to one per 250 ms,
capped at 64 per call and 4 KiB total, carry counts only with each message
bounded to 64 bytes of ASCII, and are spawned so they can never delay the
response.

`src/mcp/tasks.rs` exposes the MCP Tasks extension only when `[mcp.tasks]`
`enabled` is true **and** the client declared it. `ServerHandler::get_task`,
`update_task` and `cancel_task` forward to `rmcp::task_manager::TaskManager`;
without it they return `method_not_found`. Eligible calls are `research_search`
with `depth = "deep"` and `batch_fetch` with more than eight items. At
`max_concurrent` the call silently takes the synchronous path instead of
failing. Cancellation is cooperative through the task context. Task ids are
transport state and never enter evidence identity.

`apply_contract_metadata()` runs once at construction: for each router-generated tool it overwrites `description` and `annotations` from the contract registry, attaches the compact `outputSchema` from `output_schema.rs`, then sorts by name so `tools/list` is deterministic and cacheable across transports and protocol eras.

`contract_fingerprint()` hashes canonical names, descriptions, annotations, serialized input/output schemas, and canonical discovery metadata (domain, disclosure, purpose, use-when/not-for, keywords, aliases, related/next) with FNV-1a, formatted as 16 hex chars. It changes only when the public contract changes. Clients cache by fingerprint plus server version, never by tool count; hydration state is applied after retrieving a cached base surface.

Output schemas (`output_schema.rs`) are advisory, permissive stable envelopes (`type: object`, `additionalProperties: true`, minimal `required` sets) that name top-level keys emitted by each handler under documented conditions; conditional keys may be absent when their condition does not apply. They are not complete typed schemas, and each stays under the 1200-byte budget. Full `$defs`-expanded typed schemas were measured at ~285 KiB for four search definitions alone and rejected as a context-budget regression; the compact envelopes preserve native `structuredContent` plus advertised `outputSchema` without that cost. Every stable tool has one (enforced by test).

| Tool | Envelope keys advertised |
|------|-------------------------|
| `build_evidence_bundle` | `sources`, `fetched_items`, `bundle_id`, `created_at`, `gaps`, `limits`, `provider_summary`, `trust_summary` |
| `provider_status` | `providers` (required), `mode`, `server_capabilities`, `probe`, `health`, `health_views`, `code_hosts`, `fetch_proxy`, `mcp_advertisement`, `workflow_recipes` |
| `fetch` | `results` (required), `fetched`, `failed`, `warnings`, `structured_warnings`, `telemetry` |
| `repo_map` | `warnings`, `structured_warnings`, `projection_entries_truncated`, `entries`, `important_files`, `commit_sha`, `tree_sha` |
| `repo_search` | `groups`, `warnings`, `structured_warnings`, `next_actions`, `retrieval_summary`, `resolved_hints_summary`, `conflict_indicator`, `trust_markers` |
| `research_search` | `groups`, conditional `claims`, `evidence_gaps`, `research_domain`, `retrieval_summary` or compact `retrieval_status`, `warnings`, `structured_warnings`, `next_actions`, `aggregate_scope`, `total_groups`, `returned_groups`, `group_from` and `next_offset` when addressed and another page remains |
| `security_search` | `groups`, `vulnerabilities`, `applicability`, `security_context`, `remediation_actions`, `warnings`, `structured_warnings`, `next_actions` |
| `knowledge_brief` | Cutoff-aware brief, coverage metadata, and `not_evidence_of_absence` |
| `web_search` | `query`, `results` (required), `providers_queried`, `warnings`, `structured_warnings`, `next_actions` |

Tool behavior modules carry unit coverage in-file plus the shared `tools/tests.rs` (bundle caps, budget accounting, host/locator validation, warning and trust-marker payload shape); protocol-level conformance lives in the behavioral suites (`mcp_tools`, `mcp_tool_contract`, `mcp_schema_slimming`, `mcp_2026_protocol`, `mcp_projection`, `mcp_http`).

---

## Projection: `ResponseDetail` and Identity-Preserving Bundles (`projection.rs`)

`ResponseDetail` (`Brief` / `Compact` / `Standard` / `Diagnostic`) is parsed case-insensitively (`parse_raw`) with a stable error for unknown values. Canonical typed responses are built first, then projected to JSON at the MCP boundary. `full` defaults to compact; opt-in `compact` defaults to the new `brief` projection. An explicit detail always wins.

- `diagnostic` — full observability payload, passthrough with no added keys.
- `warning views` — the `warnings` and `structured_warnings` views name the same facts. The four search tools (`web_search`, `repo_search`, `research_search`, `security_search`) and `repo_map` publish top-level `warnings` as `{provider_id, message}` objects, including the `web_search` shape change. The `fetch` family keeps string top-level `warnings` plus the typed `structured_warnings` view; per-item warnings remain strings. A brief-budget omission warning uses the same tool shape (`{provider_id: "_system", message}` for the four search tools and `repo_map`, a string for `fetch`/`batch_fetch`) and carries the same message on both warning views. The pair-push helpers create the `warnings`/`structured_warnings` arrays when the raw payload omitted them (as batch serialization does when empty), roll back both entries when the encoded response exceeds the budget, and keep the top-level-only fallback only when the typed entry cannot fit; when a top-level string warning longer than the 96-character clamp is reduced, the matching structured warning message is reduced to the same text. At `compact`, `standard`, and `brief` a repeated fact collapses to one entry per provider and entity: `structured_warnings` match only when code, message, and sorted provider/result/source ids agree, keep one entry per provider or entity with the occurrence `count` on the structured warning, and every structured warning carries a `recommended_action`; the `warnings` view keeps its existing provider-and-message dedupe without a count. `diagnostic` stays a passthrough and keeps the producer's raw repetition.
- `standard` — specialist research/security default surface. Keeps full `retrieval_summary`, `conflict_metadata`, `workflow_coverage`, `evidence_role_summary`, `capability_enforcement`, and fetch/cache metadata; summarizes only `routing_decision` (→ `routing_summary`) and `telemetry.routing_decision`.
- `excerpt economy` — orthogonal to the four detail levels and applied inside `compact` and `brief` for `web_search`, `repo_search`, `research_search` and `security_search`. One response-wide ceiling (`[mcp].excerpt_budget_chars`, default 4000, range 256–32000) bounds `snippet` plus `excerpts[].text` measured in serialized characters including trust framing. Passages whose normalized 4-token shingle sets overlap by at least 0.80 collapse to the earliest occurrence, confirmed by exact shingle comparison so a hash collision can never suppress on its own; passages under four tokens compare only by exact equality. The pass is greedy and first-wins, so output order is unchanged. A top-level `excerpt_economy` object reports `budget_chars`, `considered_count`, `admitted_count`, `redundant_count`, `over_budget_count`, `clipped_count`, `chars_before` and `chars_after`, with the invariant `admitted + redundant + over_budget == considered`; a card that lost passages carries `excerpts_suppressed`. Suppression never reorders results, changes a stable ID, or drops a whole result.
- `compact` — ordinary agent operation. Trims excerpts to 1 per card, replaces `routing_decision` with `routing_summary`, replaces `retrieval_summary`/`conflict_metadata` with `retrieval_status`/`conflict_indicator`, drops `workflow_coverage`/`telemetry`/`document`/`links`, strips per-vulnerability `references`/`details`, caps `repo_map` entries at 50. Every projection stamps `response_detail` plus an explicit truncation marker (`projection_excerpts_trimmed`, `projection_entries_truncated`, `links_omitted_in_compact`).
- `brief` — applies compact safety reductions, then retains identity, status, trust, warnings, applicability and citation fields using explicit allowlists. Content strings remain intact when the serialized response fits the configured `[mcp].brief_max_chars` budget; only oversized responses progressively clip strings at UTF-8 character boundaries before complete result records are omitted from the tail with `returned_count`, `omitted_count`, and `output_truncated`. The size check includes the final count fields and recomputed fetch character counts, and before any record is omitted retained items' `document.outline` arrays are trimmed from the tail (marking `output_truncated: true`) until the response fits or the outline is empty; the removal target reserves the 512-character notice space only when the caller budget can hold both that reserve and the text floor, so a tight budget does not drain records by arithmetic alone. Reducing a `code: message` warning string to its stable code prefix is normalization, not truncation, and does not set `output_truncated` unless the code prefix itself is cut; only a leading lowercase ASCII code token (`[a-z0-9_-]` followed by `: `) is collapsed, so free-form notices containing a colon are truncated as text to the 96-character clamp and set `output_truncated` when actually cut. Oversized applicability lists use an `applicability_summary` with affected, not-affected, unknown, total and omitted counts; provider failures expose `providers_failed_summary` when records are omitted. Omitted batch failure records retain their indexes in `failed_member_indices`. Text plus overlapping focus chunks are avoided through the existing compact fetch projection. The structured result and text fallback are both brief; callers request `diagnostic` for the full diagnostic payload. A retained `next_actions` entry keeps its executable fields (`input_template`, `source_ids`, `priority`, `reason_code`), so a brief response still yields a replayable hint. Brief retains requested structured content (`site_map`, explicit `links`, repository locator/citation/span fields, document metadata/outline/parts without duplicate `blocks`/`chunks`, `repo_map` `entries` and identity, `research_search` `claims`/`research_domain`, and `security_search` `security_context`/`resolved_identifiers` and vulnerability evidence) and compact truth markers (`retrieval_status`, `routing_summary`, `capability_summary`, `projection_excerpts_trimmed`, `projection_entries_truncated`, `derived_intent`, `resolved_hints_summary`, `suggested_fetches_omitted`, `next_actions_omitted`, and complete `trust_markers`), and recomputes fetch `chars_returned`/`total_chars_returned`/`telemetry.total_chars_returned` with the M036 readable-text measure over the projected responses. Before any complete primary record is omitted, only true optional guidance/telemetry is removed in order (`excerpt_economy`, `suggested_fetches`, `next_actions`, `providers_queried`, `workflow_coverage`, `capability_enforcement`, `query`) and marks `output_truncated: true`; if that fits the budget no primary record is omitted and no omission warning is emitted. When a primary record is still omitted, the notice and its typed `fetch_content_truncated` entry take priority over any remaining optional keys. Only if the response still exceeds the budget after warning publication and fetch character recomputation does the final extreme-budget fallback remove remaining optional presentation keys, including `routing_summary`, `capability_summary`, `projection_excerpts_trimmed`, `derived_intent`, `resolved_hints_summary`, `suggested_fetches_omitted`, and `next_actions_omitted`; that fallback is outside the optional-pruning order and leaves `trust_markers`, `retrieval_status`, and retained evidence arrays untouched. `returned_count` and `omitted_count` count the primary record collection (`results`, `groups`, or `entries`); retained evidence arrays such as `claims` or `vulnerabilities` are reported separately and do not change those counts.

The suite measures diagnostic/standard/compact/brief serialized characters across the 15-case retrieval-quality corpus and asserts that brief never erases failure-vs-absence state, trust/injection markers, security applicability, PDF coordinates, truncation evidence, failed batch members or stable IDs. The sparse corpus report is descriptive; a separate nontrivial fixture enforces the 30% byte reduction target.

Per-tool reducers (`projection.rs`):

| Tool | `compact` drops/summarizes | `standard` keeps over `compact` |
|------|---------------------------|---------------------------------|
| `web_search` | excerpts → 1/card; `routing_decision` → `routing_summary`; `retrieval_summary` → `retrieval_status`; `conflict_metadata` → indicator; drops `workflow_coverage`, `evidence_role_summary` | full `retrieval_summary`, `conflict_metadata`, `workflow_coverage`, `evidence_role_summary`, `capability_enforcement`; summarizes only `routing_decision` |
| `repo_search` | group excerpts → 1/card; drops `resolved_hints`, `telemetry`, `package_resolution`, `security_context`, `error_context`, `workflow_coverage`, `evidence_role_summary` | full telemetry (minus `routing_decision`), `retrieval_summary`, `conflict_metadata`, coverage/role summaries |
| `research_search` | group excerpts → 1/card; drops `subqueries`, `telemetry`, `workflow_context`, `source_quality`, coverage/role summaries; merges both conflict channels into the indicator | same full set as `repo_search` |
| `security_search` | strips per-vulnerability `references`/`details`; routing/capability/retrieval/conflict summarized as in `web_search`; drops `workflow_coverage`, `evidence_role_summary`, `security_evidence_summary` | full `retrieval_summary`, `conflict_metadata`, coverage/role summaries, `capability_enforcement` |
| `knowledge_brief` | identity-preserving in the brief projection | unchanged |
| `fetch` | projects each web/repo item into the bounded result envelope; drops internal raw fields; a whole-file repository item keeps `text` and drops the duplicated `lines` array, while a span, symbol, or explicit line range keeps `lines` | standard-level per-item payloads |
| `repo_map` | entries/`root_entries` capped at 50 (`projection_entries_truncated`); omits `root_entries` when every row is already present in `entries`; drops `telemetry`, `language_distribution`, `test_relationships`, `build_configs` | full entries; drops only `telemetry` |
| `build_evidence_bundle` | identity-preserving: unchanged in all modes | unchanged |
| `provider_status` | per-provider entries keep only `id`/`routable` (plus `skip_code` when not routable); drops `fetch_proxy`, `health`, `health_views`, `code_hosts`, `mcp_advertisement`, `quality_metadata`, and `search_cache`; omits `workflow_recipes` unless `recipe_detail` is explicitly `summary` or `full` (then keeps the requested summary/full recipe fields) | n/a — `diagnostic` is the full report |

`build_evidence_bundle` accepts `response_detail` but returns the canonical bundle unchanged in all modes, so handoff identity never diverges. Hosts store full `structuredContent` internally and inject only the selected projection into model-visible context.

---

## Policy (`policy.rs`)

`Policy` is a two-variant allow/deny switch; the multi-state concept lives one level up in `core::config::Mode` (`Live` / `Off`, default `Live`):

- `live_allowed(mode)` — gates the search path (`web_search`, `repo_search`, `security_search`, `research_search`, `repo_map` unless workspace-local). `Mode::Off` denies; the tool returns a repairable `policy_denied`-class message naming `[search].mode = "live"`.
- `fetch_allowed(fetch_enabled)` — gates canonical `fetch` and direct-call compatibility aliases. Disabled when `[fetch].enabled = false`; the tool returns a message naming `[fetch].enabled = true`.
Policy checks run before any adapter, cache, or network work, so denied calls are cheap and side-effect-free.

Local repo items bypass the fetch policy because they perform no network I/O. `repo_map` and `repo_search` take the local-only path under `Mode::Off` when a workspace backend is present, so on-disk investigation keeps working with live search disabled. Denial constructors (`policy_message()`, `live_search_denied_message()`, `web_search_denied_message()`, `web_fetch_denied_message()`) produce stable human-readable strings that tests pin.

---

## Further Reading

- [Machine-Readable Response Contract →](codegg-contract.md) — trust markers, warnings taxonomy, deterministic IDs, `next_actions`/`suggested_fetches` discipline, schema evolution rules.
- [Evidence & Workflow →](evidence-workflow.md) — evidence bundles, role taxonomy, workflow coverage, conflict detection, retrieval ledger behind the search responses.
- [Overview →](overview.md) | [Metasearch Adapter →](meta.md) | [HTTP Fetch →](fetch.md) | [CLI Commands →](commands.md)

---

## Advertised-Surface Measurements and Re-Pinning

The advertised-surface figures are centralized in `tests/support/advertised_surface.rs`. A re-pin must be measured on the full preset and documented by measurement type: the serialized nine-tool `tools/list` array is 37,570 bytes, while summing the serialized per-tool definition objects is 37,560 bytes. The ten-byte difference is the serialized array framing; these measurements are not interchangeable. The full+full fingerprint and SHA-256 identify the serialized array advertisement; the full+compact fingerprint and compact byte count identify the full-preset compact-schema array. `search_total` is a separate sum of the four search-tool definition objects. The M029 byte delta is computed from the summed per-tool definition bytes (37,560) minus the M029 summed-definition baseline (78,079), yielding -40,519; the estimated-token delta uses ceiling(bytes / 4) against the M029 estimate (19,520), yielding -10,130. The current ceilings are: 37,587 bytes for the serialized full+full array; strictly below 22,114 bytes for the serialized full-preset compact-schema array; 15,114 bytes for the sum of four search-tool definition objects; and 37,577 bytes for the sum of all per-tool definition objects.

A milestone that spends description bytes on truth may find the ceiling shorter than the sentence it needs. The M044 corrective raised three of these ceilings rather than shipping a false description: the previous ceilings left 17 bytes for the serialized array, 17 for the summed definitions, and 23 for the search sum, while the truthful text cost 204 bytes in the full advertisement (36,294 to 36,498) and 37 in the compact one (21,734 to 21,771). The re-derived ceilings keep the same discipline the previous ones used — the measured value plus a small fixed headroom, 17 bytes for the two full-profile ceilings and 18 for the search sum — and the itemized rationale for each raise is carried in the three ceiling assertion messages in `tests/mcp_schema_slimming.rs` and recorded in `plans/closure/mcp-tool-surface/044-status.md`. The compact ceiling did not move: 21,771 bytes against 22,114 leaves 343 bytes of headroom.

The M062–M069 corrective moved the full advertisement by 641 bytes (36,861 to 37,502) and the compact one by 201 bytes (21,910 to 22,111), changing the full fingerprint to 27712a21c74d9329, the compact fingerprint to 46ab53bf0b084b9a, and the array SHA-256 to 8625c2a06b099661d1c314795080875799e8c8492c37efb659180855dc52cf91. M066 accounts for 563 bytes (the `repo_search` description plus 26 and eight property descriptions plus 537), M067 for 43 serialized bytes (the `provider_status.recipe_detail` description grew 45 bytes and dropped two escaped newlines), and M064 for 35 bytes (the `cutoff_override` description plus 31, the `date` description plus 2, the nullable `date` type plus 9, and the optional `date` removed from `required` minus 7); M062, M063, M065, M068, and M069 moved no advertised schema bytes. Following the M044/M054 precedent, the three ceilings the change outgrew were re-derived to the measured value plus the fixed headroom — 37,519 for the serialized array (17 bytes), 37,509 for the summed definitions (17 bytes), and 15,062 for the search sum (18 bytes); the compact ceiling did not move (22,111 against 22,114 leaves 3 bytes). The itemized rationale is carried in the three ceiling assertion messages in `tests/mcp_schema_slimming.rs` and recorded in `plans/closure/mcp-tool-surface/064-status.md`, `plans/closure/mcp-tool-surface/066-status.md`, and `plans/closure/mcp-tool-surface/067-status.md`.

The M083 corrective moved no advertised schema bytes: the `security_search` full and compact descriptions now state that a non-empty `query`, an explicit identifier, or `package` with `ecosystem` satisfies the request, at equal byte length. The serialized array stays 37,502 bytes with SHA-256 6d4d27aeffebef43a329e7f40da9706cb7ba03ab1c69622147c56036cfaa44ab, the summed definitions stay 37,492, the compact array stays 22,111, and the search sum stays 15,044; the full fingerprint moved to 19862bf217948801 and the compact fingerprint to 1e3afd9a8970f6e2. All ceilings stay unchanged.

The M088 corrective moved the full advertisement by 68 bytes (37,502 to 37,570) and the compact one by 0: the `fetch` `response_detail` description grew 16 bytes to say that compact and brief keep requested links, and the four search-tool `response_detail` descriptions grew 13 bytes each (52 total) to say that standard keeps full retrieval detail instead of claiming links. The serialized array SHA-256 moved to 46343ca5ff9d339c012cd1d2e3cc37ea49859c4ac53da1c6d497a21310ab2716 and the full fingerprint to cfa91044d170ebf7; the compact array stays 22,111 bytes with fingerprint 1e3afd9a8970f6e2 because compact drops property descriptions. The three ceilings were re-derived to the measured value plus the M044/M054 headroom: 37,587 for the serialized array (17 bytes), 37,577 for the summed definitions (17 bytes), and 15,114 for the search sum (18 bytes); the compact ceiling did not move (22,111 against 22,114 leaves 3 bytes).

When the advertised surface intentionally moves, measure the full+full serialized array byte count and SHA-256, full+full fingerprint, full+compact fingerprint and serialized-array byte count, summed per-tool definition bytes, four-search-schema definition sum, and both M029 deltas. Update the shared constants in `tests/support/advertised_surface.rs` only with those re-measured values; preserve the array-framing relation. Then review the three independent assertion sites: `tests/mcp_schema_slimming.rs` (serialized-array bytes and SHA-256, full/compact ceilings, search-schema sum, summed-definition exact pin and ceiling), `tests/mcp_tool_contract.rs` (full+full and full+compact fingerprints and serialized-array byte counts, plus cross-site consistency), and `tests/tool_surface_live.rs` (M029 byte/token deltas derived from summed-definition and baseline constants). Update historical context in the relevant records only as requested by that milestone. Run all three focused suites and the documentation inventory suite. The cross-site guard in `mcp_tool_contract` fails with all three site paths when their effective expectations disagree.

`docs/tool-matrix.md` records the operator-facing current measurement; keep its prose aligned with the shared source, including which values measure the serialized array and which measure the sum of definition objects.

## Conformance Gates

The surface described here is pinned by behavioral suites, not prose:

- `tests/docs_tool_names.rs` derives the documented tool inventory from `src/mcp/server.rs` — prose inventing a tool-like name fails the gate.
- `tool_contract.rs` unit tests pin alphabetical order, uniqueness, exactly nine entries, and the 300-byte description budget.
- `output_schema.rs` unit tests pin one schema per stable tool, object type, and the 1200-byte budget.
- `tests/mcp_tool_contract.rs` pins registry/registration agreement, the deterministic order, the annotation hints, the global-rules-only instruction text, related/next-tool validity, and the content-based fingerprint.
- `tests/mcp_schema_slimming.rs` pins the advertised property counts, the hidden advanced fields (`providers`, `timeout_ms`, `profile`, `mode`, `workflow`, `include_*`), the canonical `goal`/`sources`/`include` surface, and that the legacy fields still deserialize.
- `tests/mcp_projection.rs` pins `compact < standard < diagnostic` and the identity/trust/conflict preservation rules on fixtures.
- `tests/mcp_http.rs` covers legacy initialize/tools-list/call plus modern discover/list/call, structured success, repairable errors, decode failures, and deterministic-list fixtures over the HTTP transport.
- `tests/mcp_2026_protocol.rs` pins native `structuredContent` + advertised `outputSchema` + representative-payload conformance and field-scoped repair metadata for strict enums, freshness, includes, workflows, conflicts, wrapped batch items, and argument envelopes.
- The tool-surface evaluation gate caps `EGGSEARCH_INSTRUCTIONS` (current 1614 bytes, max 2000); see `tests/fixtures/tool_surface/README.md` for the definition-byte baseline and fingerprint.

## Follow-up pointers

`AgentNextAction` (`core/workflow.rs`) is the one follow-up envelope. Response
builders populate it; the MCP tool layer binds it immediately before
serialization, where the request is still in scope, through
`NextActionBindings::bind_template` and `bind_next_actions`.

The binding rule is per field: `owner`, `repo`, `host`, and `ref_name` come from
the resolved target; `query` (also `research_question`, `vulnerability_or_package`, and
`focus`) is the caller's query verbatim, never a derived intent; `url` binds only when the action names exactly one source card, because
a multi-candidate action leaves the choice to the model; `path` binds only from the
structured code metadata of that same single source card, and never from a
different card or from a multi-candidate action; `symbol_or_query` binds only
when the response has one unambiguous value. A template that cannot be executed
is omitted rather than published with an empty body; this is producer discipline
enforced by tests over the built-in runtime builders, not by
`sanitize_next_actions` or `bind_next_actions`.

A package locator is bound from the request's package fields, never from the
free-text query. The `inspect_applicability` action carries `package` and
`ecosystem` — the pair `security_search` accepts as a strong identifier — and
`version` when the request named one, and it is published only for a complete
package-and-ecosystem locator. A query or a CVE identifier is never
misrepresented as a package, and the action never carries a `query` it would
have to invent.

`sanitize_next_actions` runs before serialization: an unknown tool name or an
empty reason code drops the entry, priority is clamped to 1..=5, entries are
stable-sorted by ascending priority, and the list is capped at
`MAX_NEXT_ACTIONS`. An action with no source cards is valid;
`repo_map` publishes those because it has no source cards at all.
`suggested_fetches` remains alongside `next_actions` on `repo_map` and
`repo_search` as a typed target list.
