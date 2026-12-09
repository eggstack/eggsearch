# eggsearch Tool Matrix

Compact reference for the nine canonical MCP tools.

| Tool | Purpose | Key Inputs | Output | Trust | When to Use |
|------|---------|------------|--------|-------|-------------|
| `web_search` | Live metasearch over configured providers | `query`, optional `intent`, `freshness`, `date_range` (`YYYY-MM-DD` start/end, mutually exclusive with `freshness`), `include_domains`/`exclude_domains` (lowercase hostnames, max 32; natively enforced by `exa`/`tavily`, otherwise local enforcement), `language`/`region` (best-effort unless enforced; native on Brave API and Tavily when representable), `excerpt_count` (0-3, default 0), `max_results`. Advanced `providers`/`timeout_ms` remain accepted but are hidden from the ordinary schema | `Vec<SourceCard>` plus `next_actions` and `capability_enforcement` telemetry (`requested`/`enforced`/`approximated`/`not_enforced`). When `intent` is omitted the response also carries `derived_intent` and `derived_intent_reasons` (deterministic lexical derivation; an explicit `intent` is authoritative and suppresses both; compact detail keeps the intent string only). Cards carry `excerpts` (bounded source passages, only when requested); a positive `excerpt_count` with no selected provider returning excerpts adds `web_search_excerpts_unavailable`. Cards also carry `metadata.published_at` (RFC 3339, when a provider returned parseable timestamp evidence). Every web card also carries `display_title`, the un-fenced display title, beside the trust-framed `title`: the frame stays in force and `display_title` is additive citation metadata, so an agent can quote a title without the `<<<EXTERNAL_UNTRUSTED ...>>>` marker. Source cards only; the tool never returns a synthesized answer | `external_untrusted` | General web research and source discovery. Source cards include `evidence_role`; `conflict_metadata` present when sources disagree. |
| `fetch` | Bounded fetch of explicitly selected web/repo targets or bounded site URL inventory discovery | `items`: one tagged `FetchItem` or a non-empty array; every item has `type: "web"`, `type: "repo"`, or `type: "site"`. A web item carries its URL and controls: `extract_mode`, `max_chars`, document `offset`/`limit`, `include_links`, `pdf`, `render`, `browser_profile`, `include_screenshot`, `cache_policy`/`max_cache_age_seconds`, `focus`, `focus_max_chunks`, and `focus_max_chars`, and an opt-in `snapshot` comparison (`compare`, `key`, `max_hunks`, `max_diff_chars`). A repo item carries its structured locator/ref and line/context/symbol/match-text/block-expansion/`prefer_local`/focus controls. A repo item with no `ref_name` resolves the host default branch (`HEAD` on GitHub, GitLab, and Codeberg; `main` on Gitea and Forgejo), and a span, line-range, or symbol fetch omits the whole-file `document`. A whole-file repository read returns the file once: `text` carries the content and the duplicated `lines` array is omitted unless a span, symbol, or explicit line range was requested. A site item carries its entry URL, optional URL limit, subdomain policy, one-page link-discovery switch, and query-normalization policy; it returns a `site_map` inventory and never fetches discovered URLs. Request-level: `max_items`, `max_chars_per_item`, `max_total_chars`, `timeout_ms`, `continue_on_error`, `response_detail`, and a zero-based half-open collection `offset`/`limit` window over request `items`. The returned window reports `item_from`, `item_to`, and `item_total`; `fetch_items_windowed` marks a window that omits request items, and `fetch_offset_past_end` marks an offset at or beyond the item total. Caller budgets own the returned readable text: a web item's effective budget is its own `max_chars` when present and never above `max_chars_per_item`, and a document `offset`/`limit` window pages inside that budget instead of widening it. | Always a batch-style response with ordered `results[]`; each item carries its target type, optional label/stable ID, success state, response or error, returned-character count, and truncation state. A site result carries `response.site_map` with sorted URLs, source/lastmod metadata, per-source and skip/duplicate counts, index/robots metadata, `scope`, optional `empty_state_reason`, and `truncated`; discovery never fetches those URLs. Empty-state reasons are `no_links_found`, `all_links_cross_origin`, `sitemap_empty`, `entry_unavailable`, `parse_break`, `sitemap_format_unsupported`, and `sitemap_read_truncated`; plain-text sitemap documents are parsed as one absolute HTTP(S) URL per line, skipping blank lines and `#` comments, and `parse_break` is reserved for malformed XML, with `site_map_<reason>:` warnings. `sitemap_read_truncated` applies only when the scope admitted no sitemap-sourced candidate and at least one sitemap document was cut at the 64 KiB per-document read cap; reads remain bounded to 8 documents. `counts.sitemap_documents_truncated` counts the cut documents, and `site_map_sitemap_read_truncated:` names the cap and count. When a scoped candidate was admitted, the count and existing `truncated` flag report the partial inventory without this reason. Aggregate counts, truncation, total characters, warnings, telemetry, and collection-addressing metadata are retained. When the `documents` feature supplies a format and parts, a container document carries `document.format`, ordered one-indexed `document.parts`, and `document.parts_total`; absent `format` and empty `parts` keys are omitted. A CSV is extracted as a container when its content type is `text/csv`, `application/csv`, `text/tab-separated-values`, or `application/tsv`, or when its content type is absent or is not a `text/*` type and the URL ends in `.csv` or `.tsv`. A CSV served under any other `text/*` content type is rendered as text, so the document keeps `kind: "csv"` and `parts_total: 0` with no `format` or `parts` key. The same rendered path applies in a build without the `documents` feature; in a build with the feature, `[fetch].documents_enabled = false` refuses the fetch with `document_disabled` instead. Response-level `text` remains bounded. A keyed comparison adds `change` with `status` (`new`/`same`/`changed`/`removed`), previous/current fetch timestamps, character counts, and bounded hunks. Screenshot image blocks stay out of structured JSON. Each item reports the readable measure (`chars_returned`) and projected payload (`payload_chars`); the aggregate `max_total_chars` budget applies to that projected shape and shortens web `text`, repo `lines`, and container-document parts at a UTF-8 boundary before optional envelope fields are dropped. Those content fields stay present, with `content_truncated_to_budget` in `degraded_fields`; optional outline, metadata, links, and attributes degrade only after content reaches its minimum. An item is omitted with `batch_total_budget_exhausted` only when no content can remain. An explicitly requested `links` list counts against the item's `max_chars`/`max_chars_per_item` budget and is cut to the remaining allowance; the 100-link ceiling remains, and `links_truncated_reason` distinguishes `budget` from `max_links`. A `max_total_chars` below the pre-flight lower bound is rejected before any fetch, without network time. A budget the ladder cannot render is rejected as `invalid_semantic_value`, naming `max_total_chars` and the item's measured minimum that renders content: its projected payload with the content limit set to one character, measured at the ladder's own detail. There is no zero-content omission at or above the reported minimum; the only remaining per-item omission is a later item in a multi-item request after an earlier item has rendered. | `external_untrusted` or `local_trusted` | Use web/repo items for explicit targets, a `site` item for a bounded URL inventory, or mix item types; use `repo` for structured repository targets |
| `provider_status` | Diagnostic report of provider config, health, capabilities, and workflow recipes | none required; optional `recipe_detail` (`none`, `summary`, `full`), `probe` (bool, bounded live liveness check), `response_detail` (`compact`, `standard`, `brief`, `diagnostic`; omitted resolves to the profile-aware default) | An omitted `response_detail` resolves to the compact projection: per-provider entries keep only `id` and `routable` (plus `skip_code` when not routable), and `fetch_proxy`, `health`, `health_views`, `code_hosts`, `mcp_advertisement`, `quality_metadata`, `workflow_recipes`, and `search_cache` are omitted. `response_detail: "diagnostic"` returns the full report: Provider list with `routable`, `skip_reason`, and `skip_code` fields, a `fetch_proxy` summary (`route_class`, `scheme`, `host`, `port`, `credentials_present`, `validation_state`; never the credential values or their environment-variable names), `health_views` (per-provider health, including `parse_shape` = `ok`/`empty`/`shifted` for observed providers), `code_hosts`, `health` (snapshots), `probe` (`requested`/`implemented`/`started`/`succeeded`/`failed`/`skipped`/`outcomes`), `server_capabilities` (including the PDF and container-document flags), `pdf_capabilities`, `documents_capabilities`, `tool_capabilities`, `quality_metadata`, `workflow_recipes`, and a diagnostic-only `search_cache { entries, hits, misses, coalesced, bypassed, evictions }` block when the process-local search cache is enabled | `local_trusted` | Diagnostics and troubleshooting only; not a normal research step. Hosts may inspect during bootstrap; agents call only when provider availability itself is relevant |
| `repo_search` | Structured repository evidence discovery with grouped bundles | `query`, `goal` (understand, architecture, debug, migration, security, dependency, performance, compare, pre_change, post_change), `sources` (code, docs, registry, issues, pull_requests, releases, examples, changelog, migration_guides, security; omit for goal defaults), optional repo locator fields, package fields, `include_local`. Legacy `profile`/`mode`/`workflow`/`include_*`/`providers`/`timeout_ms` remain accepted but are hidden from the ordinary schema | `RepoSearchResponse` with grouped `SourceCard` bundles and `next_actions` | `external_untrusted` or `local_trusted` | Find code, issues, releases, docs, and repo metadata. Local workspace search is opt-in configuration. With search mode off, an enabled local workspace is searched under explicit no-remote-dispatch policy. A live remote search requested with `include_local: true` still returns remote results when no enabled local backend is available and adds `local_workspace_unavailable`. Source cards include `evidence_role`; `conflict_metadata` present when sources disagree. Local matches carry `symbol_provenance` (`structured`/`regex_fallback`), `enclosing_symbol`, and `is_exact_definition`; structured definitions score above lexical matches with `Exact` confidence. Local results require a query, path/file, or symbol match; a remote-scoped request includes them only with explicit `include_local: true`. A content or symbol query continues beyond the path-ranked first window inside a bounded scan (512 files, 8 MiB, 1.5 s, request deadline); `local_search_truncated` means a bound cut that scan short, while `local_search_completed_no_matches` means it completed. |
| `repo_map` | Bounded repository-structure discovery | `host` (optional; defaults to github under live dispatch), `owner`, `repo`, optional `ref_name`, `max_entries`, `max_depth` | `RepoMapResponse` with important files and directories plus additive `packages`, `language_distribution`, `modules`, `entrypoints`, `top_symbols`, `test_relationships`, `build_configs`, `structure_truncated` | `external_untrusted` or `local_trusted` | Understand repo layout before detailed search |
| `security_search` | Security-oriented retrieval with normalized vulnerability metadata | `query`, optional `ecosystem`, `package`, `version`, `cve_id`, `ghsa_id`, `severity_min`, `assess_applicability`, `goal` (usually omit; defaults to security_review), `include` (kev, exploit_context, defensive_guidance, vendor_advisories). Legacy `workflow`/`include_*`/`providers`/`timeout_ms` remain accepted but hidden | `SecuritySearchResponse` with advisories, applicability, and `next_actions` | `external_untrusted` | Vulnerability lookup and package security triage. Identifier queries include enabled native advisory providers by default; native vulnerabilities carry an optional bounded `summary`. KEV enrichment looks up the sorted union of resolved CVEs, advisory `cve_ids`, and CVE-prefixed `osv_ids`; `vulnerability_summaries[].kev` is true for a KEV match, false only after a completed lookup miss, and null when lookup did not run or failed. Source cards include `evidence_role`; `conflict_metadata` present when sources disagree. |
| `knowledge_brief` | Cutoff-aware candidate developments | `topic` (passed through unchanged), optional `model_id`, `cutoff_override` (`date` spelling follows `precision`: `YYYY-MM-DD` for `day`, `YYYY-MM` for `month`, `YYYY` for `year`, and no date for `unknown`; `precision`: `day`, `month`, `year`, or `unknown`; `source`; `reason`; must not be labeled provider-official), `max_items` (default and cap 8), `max_chars` (default 6000), `refresh` (`live`, `prefer_live`, or `index`; omitted means live and writes nothing), `retain`, `related_topics`, `language`, `cutoff_policy` (`upper_bound` or `published_only`; omitted means `upper_bound`) | Ranked `deltas` with `kdelta_` ids, bounded excerpts, date basis, precision, `date_source`, temporal relationship, `model_resolution`, coverage, and `next_actions` naming only `fetch` and `research_search`. A temporal relationship describes dated evidence against a published cutoff. It does not claim that a model lacks a fact. Coverage accounts for selected cards with `selected_cards`, `dated`, `undated`, `at_or_before_cutoff`, and `not_after_cutoff`, adds a `document_dates` block for the fetched-page declaration pass, and lists selected providers and those advertising `result_timestamps`, and gives every empty result an `empty_state_reason` (`no_cutoff_resolved`, `retrieval_failed`, `retrieval_deadline_exhausted`, `no_selected_sources`, `no_dated_sources`, `all_sources_at_or_before_cutoff`, `index_not_seeded`, `index_stale`, `index_disabled`, `no_matching_index_hits`, or `deltas_emitted`). `coverage.index_status` is `not_opened`, `disabled`, `open`, `degraded`, or `offline`; an `index` refresh on a disabled index reports `index_disabled`, while a readable index distinguishes `index_not_seeded`, `index_stale`, and `no_matching_index_hits`. `model_resolution.catalog_as_of` reports the newest verification date in the bundled cutoff catalog. With `cutoff_policy: upper_bound`, a model whose cutoff no source published resolves from a recorded bound: `model_resolution` adds `cutoff_basis` (`published` or `derived`), `confidence`, and a `derivation` naming the policy, its version, the offset in days, and the fact used; each delta adds `cutoff_confidence`; and the response carries `knowledge_brief_cutoff_derived: ...`. A vendor collection end or a release date may support `after_cutoff`; a measured horizon with its margin, a parent cutoff, or a family first release yields `after_estimated_cutoff`. A derived cutoff never reports `provider_official: true`. With `cutoff_policy: published_only`, derived-cutoff fields are suppressed; a known non-conflicted row with no published cutoff reports `status: "no_published_cutoff"`, `origin: "unknown"`, `provider_official: false`, `cutoff_disposition: "no_published_cutoff"`, `policy: "published_only"`, and its `model_id`, with no candidates, while an unlisted ID remains `unknown` without a cutoff disposition. Each non-emitting reason also appears as a `knowledge_brief_<reason>: ...` warning. When live retrieval has no successful provider and a cutoff resolved, the reason is `retrieval_failed` because no dated evidence was compared, unless a live brief with zero selected cards has at least one `interrupted_by_deadline` or `timed_out` attempt and no attempt completed with results, in which case the reason is `retrieval_deadline_exhausted`, even when other attempts completed with zero results or failed. A completed-with-results attempt prevents this ledger classification. A provider that raises its own timeout remains a provider-failure outcome at attempt level. The empty-state reason list also includes `retrieval_deadline_exhausted` when the aggregate live deadline expires before a delta candidate is produced; its warning begins `knowledge_brief_retrieval_deadline_exhausted:`. That warning claims aggregate expiry only when the aggregate deadline signal is set; otherwise it describes attempts that timed out or were interrupted. `no_dated_sources` is reserved for a run with at least one selected card and no dated card. A resolved cutoff with no selected provider advertising `result_timestamps` emits `knowledge_brief_cutoff_unverifiable_no_timestamp_providers: ...`, naming the resolved date, precision, and origin; dated comparison is then unverified. Every delta states `date_source`: `provider_index` when a provider's own index timestamp dated it, `document_metadata` when the freshly fetched page declared its own publication date. A provider timestamp always wins. A page declaration is read only from JSON-LD `datePublished` and the `article:published_time` / `og:article:published_time` meta values; prose, URL slugs, relative strings, and `<time datetime>` are refused, and two disagreeing declarations keep the delta `conflicted` with an `indeterminate` relationship rather than picking one. Document-dated evidence is never written to the index, so `retain` warns instead of laundering a page claim into a provider timestamp. | `external_untrusted` | Use when a topic needs dated public evidence compared with a model cutoff. Full and Research presets advertise it; Code and Minimal do not. A hidden tool stays callable. Live retrieval is the default and the local index is disabled unless it is configured, so an `index` refresh on a default install returns `deltas: []` with an index-status reason instead of data. When live retrieval completes with no successful provider the tool returns the normal response envelope with `deltas: []`, `budget_exhausted: true`, `not_evidence_of_absence: true`, `model_resolution`, and the collected warnings rather than an error. When live search and an evidence fetcher are available and the budget can accommodate a reserve, the aggregate budget holds time for a dated-evidence fetch; retrieval uses the remainder, and no single provider attempt may consume the whole retrieval budget. Deadline warnings report the split, or that the full budget remained with retrieval when no reserve applies. Model lookup checks exact catalog IDs and recorded aliases first, then tries a case-folded ID, `.`/`-` separator variants, forms with a leading `~` removed, forms with a trailing `:free` removed, and a form with the provider prefix before the first `/` removed. A normalized form resolves through its case-folded key only when that key names exactly one catalog row; a key that names several rows resolves to neither and reports `model_resolution.status: "unknown"` with the colliding spellings as `model_resolution.candidates`. A conflicted catalog row reports `model_resolution.status: "unresolved_conflict"`; an ID absent from the catalog may include up to three deterministic `model_resolution.candidates`, without a fuzzy score. A live deadline expiring before any delta candidate yields `retrieval_deadline_exhausted`, distinct from `retrieval_failed` when no provider returns a result. |
| `research_search` | Research-oriented multi-source evidence discovery | `query`, optional `research_domain` (alias `domain`), `desired_source_types` (aliases `sources`, `source_types`), `goal`, `depth`, `offset`/`limit` (half-open window over non-empty result groups), `compare_targets`, `include` (counterpoints, primary_sources, recent_discussion, security_considerations). Legacy `workflow`/`include_*`/`providers`/`timeout_ms` remain accepted but hidden | `ResearchSearchResponse` with grouped evidence, claims, gaps, and `next_actions` | `external_untrusted` | Architectural comparison and multi-source evidence gathering. Source cards include `evidence_role`; `conflict_metadata` present when sources disagree. |
| `build_evidence_bundle` | Package selected evidence into a deterministic container | `goal`, `sources`, `fetches`, and the bounded `max_*` limits. Pass each `sources`/`fetches` entry verbatim from a prior tool response: a source card's `stable_id`, a fetch result's `ok` flag and nested `response` envelope (`text`, `url`, `final_url`), and nested `metadata`, `locator`, `selected_span` and `trust_markers` are accepted but deliberately not re-advertised, so the advertised schema stays bounded | `EvidenceBundle` with deterministic IDs, gap analysis, and trust summary | preserves input trust | Multi-agent handoff of gathered evidence |

## Recommended Workflow

1. Start with the task-appropriate search primitive: `web_search`, `repo_search`, `security_search`, or `research_search`
2. `fetch` or `repo_map` to inspect selected targets
3. `build_evidence_bundle` to package the evidence for reuse or handoff

Call `provider_status` only when provider availability itself is relevant or troubleshooting is required. Hosts may inspect it during bootstrap; it is diagnostic, not a normal first research step.

## Tool Disclosure Hints

The canonical disclosure model lives in `src/mcp/tool_contract.rs`:

- Core primitives, normally visible first: `web_search`, `fetch`, `repo_search`
- Deferred specialists, used only when their domain semantics are needed: `repo_map`, `security_search`, `research_search`, `knowledge_brief`, `build_evidence_bundle`
- Diagnostic, host/operator use: `provider_status`

Disclosure hints are advisory for hosts and never gate execution. Every capability remains callable regardless of its hint.

## Annotations

Every tool advertises all four static behavior hints: `readOnlyHint: true`,
`destructiveHint: false`, `idempotentHint: true`, plus an accurate
`openWorldHint` (`false` only for `provider_status` and
`build_evidence_bundle`). The hints never vary by arguments.

## Legacy call compatibility and web field aliases

`fetch` is the canonical advertised operation. Direct calls using the legacy
names `web_fetch`, `batch_fetch`, and `repo_fetch` remain callable with their
existing request and response shapes, but are not advertised in `tools/list`,
canonical metadata, or `next_actions`. New integrations should use `fetch`.
Each alias reports an upstream failure through the same repairable tool-error
classes as the canonical tool: a missing repository file is an
`upstream_failed` tool error, not a transport error.

The legacy `web_fetch` request continues to accept these field-name aliases:

| Accepted alias | Canonical field |
|---|---|
| `max_length` | `max_chars` |
| `start_index` | `offset` |
| `question`, `prompt` | `focus` |

These are wire-compatibility aliases, not separate schema properties. Send one spelling per field: combining a canonical field with its alias is a duplicate-field invalid-arguments error.

The legacy `batch_fetch` request also accepts `urls` as an alias of `items`. The alias is not advertised, so `items` remains the canonical spelling and `urls` never appears in a published schema.

## Follow-up pointers

`next_actions` is the canonical follow-up contract. Every tool that suggests a
follow-up publishes it: `web_search`, `repo_search`, `security_search`,
`research_search`, `knowledge_brief`, and `repo_map`. `provider_status`,
`fetch`, and `build_evidence_bundle` propose no follow-up.

Each entry names one advertised tool and carries an `input_template` that is
already executable. A template field is bound from the response when the
response has exactly one value for it:

| Template field | Bound from |
|---|---|
| `owner`, `repo`, `host`, `ref_name` | the resolved repository target |
| `query`, `research_question`, `vulnerability_or_package`, `focus` | the caller's query, verbatim |
| `url` | the source card's URL, only when the action names exactly one card |
| `path` | that card's structured code metadata path, only when the action names exactly one card |
| `symbol_or_query` | only when the response has one unambiguous value |
| `package`, `ecosystem`, `version` | the request's package locator, never the free-text query |

A placeholder therefore remains only where the choice is the caller's: a
multi-candidate action such as `fetch_multiple_focused` keeps
`<selected_url>`, and a multi-source action never inherits one card's path.
A pointer that could not be made executable is omitted rather than published
empty.

Brief projection keeps a retained hint executable: a `next_actions` entry in a
`brief` response still carries its `input_template`, `source_ids`, `priority`,
and `reason_code`, so the pointer can be replayed without another search round
trip.

An applicability pointer is published only when the request named a complete
package-and-ecosystem locator. It carries `package`, `ecosystem`, and
`version` when the version is known; it carries no `query`, because a query or a
CVE identifier is not a package and inventing one would publish a pointer that
cannot be executed.

`repo_map` and `repo_search` additionally carry `suggested_fetches`, a typed
list of the same targets already resolved (URL, reason, priority, the
structured locator, and the batch item). It is a convenience for hosts that want
the target without an action envelope; `next_actions` is the canonical handoff,
and both are populated.

## Advertisement presets

`[mcp].tool_preset` filters what `tools/list` advertises. It is a server
configuration knob, not a capability boundary: hidden tools still execute when
called directly.

| Preset | Tools advertised |
|--------|------------------|
| `full` (default) | all nine canonical tools |
| `research` | `provider_status`, `web_search`, `fetch`, `knowledge_brief`, `research_search`, `build_evidence_bundle` |
| `code` | `provider_status`, `web_search`, `fetch`, `repo_search`, `repo_map`, `build_evidence_bundle` |
| `minimal` | `web_search`, `fetch`, `build_evidence_bundle` |

Resolution order is contract metadata, then compact schema projection, then the
preset filter, so a preset composes with `schema_profile` instead of competing
with it. Every non-`full` preset is closed under the contract's `next_tools`,
which is enforced by test: a preset can never advertise a tool whose follow-up
suggestions point at a hidden one.

`next_actions` are filtered to the active preset at the single response seam.
Dropped entries are counted in an additive `next_actions_omitted` field and are
never rewritten into a different tool, so a model is never pointed at something
it cannot see. `provider_status.mcp_advertisement` reports `tool_preset`,
`schema_profile`, `advertised_count`, `advertised_tools`, and `hidden_tools`.
There is deliberately no `tools/list._meta` signal.

## Progressive disclosure

Keep the immediate palette small and hydrate specialists on demand:
`small palette -> compact discovery -> hydrate 1–few definitions -> call ->
follow next_actions`. The contract also exposes discovery-only `aliases` and
`discovery_text()` (domain, purpose, use-when/not-for, keywords, aliases,
related/next) for host BM25/keyword catalogs; discovery results must not dump
full schemas. `next_actions` are sanitized (known tools only, max 5) and safe
to hydrate without another search round trip; unknown names are ignored and
never widen authority. Role guidance: ordinary coding
(`web_search`, `repo_search`, optionally `fetch`);
research (`research_search`, `repo_search`, plus selected fetch/evidence);
security (`security_search` plus required fetch/evidence). Cache `tools/list`
by content fingerprint plus server version, never by count.

## MCP result and error contract

Success returns native `structuredContent` with a text JSON fallback; every tool
advertises `outputSchema`. Canonical `fetch` always uses an ordered batch-style
`results` envelope, even for one item. `tools/list` contains nine canonical tools
and is name-sorted with an FNV-1a content fingerprint for caching. rmcp 3.2.0
speaks MCP 2026-07-28 (`server/discover`, stateless metadata) and legacy
initialize sessions; tool names are stable across eras.

Semantic failures are repairable `isError: true` tool errors with stable `code` (`invalid_semantic_value`, `conflicting_arguments`, `capability_unavailable`, `provider_unavailable`, `policy_denied`, `budget_invalid`, `locator_invalid`, `manual_interaction_required`, `upstream_failed`, `plan_mismatch`, `document_unavailable`) and bounded `repair { field, accepted[], suggested_value }`. A semantic failure carries the same `{ code, field, message, repair }` envelope as an argument-shape failure, so an empty query, an empty security query, and an empty item list each name the field they rejected and list the accepted shapes. Only uninterpretable invocation shapes are JSON-RPC `invalid_params`; server faults are `internal_error`. Fetch failures are classified by cause: a capability miss (`pdf_not_compiled_in`, `pdf_disabled`, `document_disabled`, browser unavailable) is `capability_unavailable`, a caller error (`pdf_page_out_of_range`, `pdf_page_spec_invalid`, `pdf_page_cap_exceeded`, invalid URL) is `invalid_semantic_value`, a blocked destination is `policy_denied`, and only a genuine upstream failure is `upstream_failed`.

`repair.field` names a field the caller must change, never one already set correctly; when mutually exclusive knobs conflict, it names the later field in request declaration order (`date_range` after `freshness`). Where known, `repair.accepted` lists the seven `intent` values (`web`, `docs`, `code`, `issues`, `releases`, `security`, `news`), the four `precision` values (`day`, `month`, `year`, `unknown`), and the tagged `web`, `repo`, or `site` item shapes accepted by the legacy `batch_fetch.urls` alias. Numeric range rejections identify the request knob in `repair.field` and give its accepted interval in `repair.accepted` (for example, `an integer greater than 0` or `an integer from 1 through 2000`). An unknown-field repair instead names the unrecognized field and lists accepted field names, not value bounds.

`cutoff_override` is a described object with `date`, `precision`, `source`, and `reason`.
The date spelling follows its precision: `YYYY-MM-DD` for `day`, `YYYY-MM` for `month`,
`YYYY` for `year`; `unknown` needs no date. The advertised schema lists the precision
values `day`, `month`, `year`, and `unknown`. The server rejects an unknown value at
runtime with a repairable `invalid_semantic_value` (`field: cutoff_override.precision`;
`repair.accepted` lists `day`, `month`, `year`, and `unknown`).

`warnings` entries from `web_search`, `repo_search`, `research_search`, `security_search`, and `repo_map` are `{provider_id, message}` objects; `web_search` moved from strings to that shape, and tool-generated warnings use `_system` as `provider_id`. The `fetch` family retains string `warnings` alongside the typed `structured_warnings` view, and per-item warnings remain strings. Hosts that read `web_search.warnings` strings must now read `warnings[].message` or `structured_warnings[].message`.

`fetch` items report `representation`: `html` (including browser-rendered DOM), `markdown`, `pdf_text` for extracted PDF text, and `document` for container documents such as DOCX, XLSX, and CSV. A reduced extraction is reported rather than left to read as success: `extraction_sparse` means the rendered text is a small fraction of the document's text, and `selector_no_blocks` means an include selector produced no text — either it matched nodes and rendered nothing, or it matched no node at all, which carries the message `selector_no_match`. The fetch warning codes are `untrusted_external_content` for the trust advisory (which keeps `severity: warning`), `fetch_content_truncated` for clipped text and output-budget/workspace truncation; collection-window omissions use `fetch_items_windowed` or `fetch_offset_past_end` instead, `selector_no_blocks` for selector outcomes, `fetch_challenge_page` and `fetch_interstitial_page` for anti-bot challenges and non-document gates or shells, `extraction_sparse`, `render_suspected`, `pdf_page_selection_applied`, and `prompt_injection_marker_detected` for detected prompt-injection markers. Challenge detection requires a recognized interactive instruction in readable text, an Anubis or ALTCHA proof-of-work container, or fewer than 200 non-whitespace extracted characters plus a recognized title or markup marker; a substantial extraction remains a document despite markup-only CAPTCHA widgets, Cloudflare `challenge-platform` scripts, or prose markers. A failed item increments `failed` and reports `ok: false` plus an item `error` such as `upstream_failed: http_status: HTTP error: 403`, while the tool envelope keeps `isError: false`; callers must inspect the item fields, not `isError` alone. HTTP and browser fetches publish the same typed marker fact once, with a hit-count message. Only a message no code covers stays `fetch_warning`; the string `warnings` list publishes `code: message` for a typed warning and the message alone for that fallback.

## Response projection and context budgets

Projecting tools except `knowledge_brief` accept optional `response_detail` (`compact`/`standard`/`brief`/`diagnostic`); this includes `web_search`, `repo_search`, `research_search`, `security_search`, and `provider_status`. When omitted, the full schema profile defaults to `compact` and the compact schema profile defaults to `brief`. `diagnostic` is opt-in and carries the per-dimension retrieval tables. `build_evidence_bundle` accepts it but returns an identical bundle in every mode, so its resolved default is unobservable.

The only advertised request-level properties without descriptions are the explicit exemptions `provider_status.response_detail`, `repo_search.goal`, `research_search.goal`, `research_search.research_domain`, `security_search.goal`, `web_search.freshness`, `web_search.intent`, and `web_search.safe_search`. The `every_advertised_request_property_is_described_or_explicitly_exempt` guard in `tests/mcp_schema_slimming.rs` fails for any new undescribed request-level property, and the `the_tool_matrix_exemption_sentence_names_the_exempt_properties` guard in the same file fails when this sentence and the guard's exemption list disagree.

Measured full-preset + full-schema `tools/list` is `34,050` bytes (SHA-256 `b564b005b660499db98893b3070e921f0dc2ddc421615120588cd60d7786e3ab`; full advertisement fingerprint `340dde5144f22b34`), 12 bytes below the unchanged `34,062`-byte ceiling; these measured values sit inside the unchanged ceiling. All tool definitions are `34,040` bytes. Full preset + compact schema is `21,734` bytes (fingerprint `f32e9623e23dd93d`).

`brief` is a lossy view, never a filter. Where a record exceeds the budget its text fields are clipped, the record is kept, and `output_truncated` is set; a record is removed only once clipping is exhausted, and then `omitted_count` counts it and `warnings` names the budget and the first omitted item within the same budget. `chars_returned` and `total_chars_returned` describe the text actually returned. A successful item is therefore never dropped without a machine-readable record. A repeated warning fact appears once per provider, with the occurrence `count` on the structured warning, and every structured warning carries a `recommended_action`.

`provider_status` resolves an omitted `response_detail` through the same profile-aware default as every other tool: `compact` in the `full` schema profile and `brief` in `compact`. Per-provider entries keep only `id` and `routable` (plus `skip_code` when not routable), `fetch_proxy`, `health`, and `health_views` are omitted, and challenge-solver providers are summarized as a count. `tool_capabilities`, `server_capabilities`, `routing`, and `challenge_solver` remain. Pass `response_detail: "diagnostic"` for the full report; the 2026-12-05 trial measured the omitted default at 61,106 bytes against 5,843 bytes for `brief`.

- `compact`: source cards/groups, stable IDs, trust + injection markers, bounded excerpts (1 per card), essential warnings, failure/absence state, `next_actions`, conflict indicators. Omits full routing/telemetry/document/link detail.
- `standard`: compact plus full `retrieval_summary`, `conflict_metadata`, `workflow_coverage`, capability summaries, and fetch/cache metadata.
- `diagnostic`: full current payload, passthrough.

Representative fixture savings: web ~37%, fetch ~49% in compact mode. Compact never turns retrieval failure into apparent negative evidence; `providers_failed` plus minimal `retrieval_status { has_failures, has_absences, has_truncation }` preserves the distinction. Hosts should store full `structuredContent` and show only the selected projection to the model.

## Keyless Baseline

All tools work without API keys. The keyless baseline provides:

| Tool | Keyless Path |
|------|-------------|
| `web_search` | DuckDuckGo, Brave Search (HTML), Yahoo |
| `fetch` | Direct HTTP(S) URLs or explicit repo locators using tagged web/repo items |
| `provider_status` | Reports all providers, routability, skip codes |
| `repo_search` | Keyless web search + local workspace (if configured) |
| `repo_map` | Public HTTP(S) URLs or local workspace paths |
| `security_search` | OSV, NVD, CISA KEV, RustSec + keyless web context |
| `research_search` | Keyless web + OpenAlex, Crossref |
| `build_evidence_bundle` | Operates on supplied evidence, no credentials needed |

Optional credentialed adapters (GitHub, GitLab, Gitea, Sourcegraph, Brave API, Semantic Scholar) improve precision and provenance but are not required for baseline operation.

## Search Hints

- `repo_search` `goal` accepts the ten advertised spellings plus the workflow names the other search tools use (`security_review`, `repository_architecture`, `version_migration`, `dependency_evaluation`, `performance_investigation`, `comparative_research`, `api_comprehension`, `error_investigation`, `pre_change_evidence`, `post_change_review`), so a goal learned on one search tool is accepted by all three. The advertised enum stays at ten: the extra spellings are accepted, not advertised.

- `web_search`, `repo_search`, `security_search`, and `research_search` all emit `next_actions`.
- `web_search` constraints: `date_range` uses ISO `YYYY-MM-DD` start/end and is mutually exclusive with non-`any` `freshness`. Domain entries must be lowercase hostnames (no schemes, ports, paths, or wildcards, max 32 per list); they are natively enforced by `exa`/`tavily` when selected (reported as `enforced` telemetry) and enforced locally otherwise (reported as `approximated`). `language`/`region` are conservative syntax (best-effort unless enforced). Brave Search API natively enforces `safe_search`, relative/exact `freshness`, `search_lang`, `country`, and `news` intent via dedicated endpoints/parameters; unsupported locales are omitted rather than guessed.
- `provider_status` exposes `parse_shape` per provider so operator-visible scraper drift does not require log reading, and a `search_cache` counter block for the process-local `web_search` result cache. Its `challenge_solver` block keeps the fixed ten-key refusal vocabulary; an Anubis extension refusal is attributed to `unsupported scheme`, with the specific extension named in the sentence rather than in a new key.
- `provider_status` is diagnostic only. When `probe = true` the response includes a bounded live-probe section (`requested`, `implemented: true`, `started`/`succeeded`/`failed`/`skipped` counts, and per-provider `outcomes` with `attempted`/`routable`/`success`/`failure_class`/`latency_ms`/`http_status`/`skip_code`/bounded `message`). The per-provider deadline follows `[search].timeout_ms`. Outcomes are advisory: a probe never writes routing health, so diagnostic traffic cannot raise `consecutive_failures` or start a cooldown. Non-routable providers are reported as skipped with a stable `skip_code` rather than a network failure. The same core probe service backs `eggsearch doctor --probe`; challenge-solver timings are only meaningful on the optimized build used by `make live-release-smoke`.
- Each provider in `provider_status` includes `routable` (bool), `skip_reason` (optional string), and `skip_code` (optional machine-readable code) indicating whether it can actually be queried. `skip_code` values include `unknown_provider`, `disabled_by_user`, `missing_api_key`, `missing_searxng_config`, `missing_base_url`, `invalid_base_url`, `missing_local_backend`, `credential_not_configured`, `credential_env_missing`, `credential_invalid`, `cooldown_active`, `not_built`, and `unknown`.
- `repo_map` requires forge identity. `owner` and `repo` name the repository and `host`
  selects the forge; neither may be empty, and there is no `symbol` selector and no
  separate local switch. A configured local checkout whose remote matches
  `owner`/`repo` is used automatically: the response then carries `local_checkout` and
  the structure is populated from that tree, so a local workspace request names the
  same identity as a remote one. A rejection names all of this.
- `repo_map` emits one explanation per failure. When the forge branch adds a specific structured warning (including a `no_native_tree_provider` notice that names the concrete failure), the fallback map's separate generic notice is removed. The generic notice remains only for the no-host and unsupported-host paths. A missing repository returns `repository_not_found: repository {owner}/{repo} was not found on {host}` without host-selection guidance.
- `repo_search` canonical `goal` values (`understand`, `architecture`, `debug`, `migration`, `security`, `dependency`, `performance`, `compare`, `pre_change`, `post_change`) map to workflow coverage models; `goal = "debug"` enables exact-error behavior. Legacy `mode = "exact_error"`, `profile`, `workflow`, and `include_*` booleans remain accepted. Conflicting canonical/legacy combinations return a repairable validation error. `sources` overrides goal defaults; omit it for the usual path.
- `web_search` excerpts are opt-in (`excerpt_count` 0-3, default 0). Each card carries at most 3 excerpts, 500 chars each, 1,200 chars total; excerpt text is source-derived, sanitized, and counted in trust markers. Card stable IDs never include excerpt/timestamp evidence. Generic `published_at` timestamps (RFC 3339 or `YYYY-MM-DD` provider evidence only, never inferred from snippet text) feed freshness reranking before specialist issue/release metadata.
- Every `fetch` item carries a `type` tag: `{"type":"web","url":"<url>"}` or `{"type":"repo","owner":"<owner>","repo":"<repo>","path":"<path>"}`. A missing or unknown `type` is a validation error that names the accepted shapes and values; no fetch error names an internal Rust type. Rejected fetch-item fields name their path (for example `items[0].render`) and list accepted values such as `http_only`, `auto`, and `browser`.
- A `type: "web"` item in `fetch` supports `extract_mode = "metadata_only"` when only page metadata is needed; `focus` is rejected because there are no document chunks to rank.
- Web items in `fetch` support `pdf.pages` for page selection (e.g., `"1,3,7-10"`) and `pdf.pdf_ocr` for OCR policy. Page syntax is prevalidated per item; out-of-range pages fail only that item. The `pdf` feature is compiled into default builds and `[fetch].pdf_enabled` defaults to the compiled-in state. Each page receives a quality classification; PDF layout/OCR is deferred; see [fetch architecture](../architecture/fetch.md) for details. `fetch` repo items also extract explicitly named local PDFs through `host: "workspace"`, under `[local].pdf_max_file_bytes`; page selection is not supported on repo targets.
- Web items in `fetch` support `render = "http_only"`, `"auto"`, or `"browser"`. Current source builds include the `browser` feature by default; published `v0.4.4` binaries do not. Omitting `render` uses `[fetch.browser].policy`, which defaults to `auto`. Auto mode tries HTTP first, then may escalate once for JavaScript shells, non-interactive verification, recognized challenge pages, or a browser-gated status (`429` or `5xx`). A short page (under 200 rendered characters) that explicitly instructs the reader to enable JavaScript or use a headless browser counts as a JavaScript shell; a longer page that merely mentions JavaScript does not. A thin page under 200 extracted characters whose body carries at least two script tags and at least 32 bytes per readable character reports `render_suspected` naming `render: "browser"`; the signal names the retry and never escalates on its own. A `401`, `402`, `403`, or `404` never renders. `transport` names the pipeline that produced the response (`http` or `browser`); `browser_escalated` alone records whether `auto` fell back after HTTP. A gated status the browser serves returns the document with `transport: "browser"` and `browser_escalated: true`; a render that ends on `5xx` without clearing a wall keeps the original `http_status` error and names the attempted escalation. Under auto a gated status is not retried, because a retry meets the same wall. Auto never solves interactive challenges. If Chrome is unavailable, auto mode returns the HTTP response with a `browser_unavailable` warning. An explicit browser request reports `browser_not_compiled_in`, `browser_disabled`, or `browser_unavailable` as applicable. An invalid configured executable path fails instead of falling back to discovery. An explicit `render: "browser"` is an escalation, not a default. On 2026-12-03 `https://www.npmjs.com/package/react` returned 1,290 characters statically, one rendered attempt that day required manual interaction, and a later rendered attempt returned 337 characters; `https://www.amazon.com/dp/B08N5WRWNW` returned HTTP 200 with a consent gate statically and `upstream_failed` 404 when rendered. Rendering is neither a superset of the static result nor stable across attempts.
- On the HTTP-only path, a web item in `fetch` can solve one detected Anubis proof-of-work challenge when `[search.challenge].enabled = true`. Set `render = "http_only"` to select this path. The request is replayed once within the configured limits; pass cookies are not stored or exposed. Disabled, refused, or still-challenged pages remain marked challenge responses. Auto mode may escalate to the browser before this HTTP solver runs.
- Web items in `fetch` support `browser_profile` for persistent profiles created via `eggsearch browser-login`. Profiles require explicit headed local setup and are restricted to their recorded origin.
- Web and repo items in `fetch` support deterministic query-focused reads via `focus`. Chunks are ranked lexically (token overlap, exact-phrase, heading, and code-symbol boosts with adjacency expansion) over already-extracted content; no extra URL is traversed and no model is called. The `focus` selection (`chunks` in document order, `truncated`, `total_chars`) is additive. Ordinary `text` and `document` fields are unchanged. Focus projection never enters raw or derived cache keys. Repo items without a structured document fall back to deterministic line-window text projection; `focus` with `metadata_only` is rejected. Suggested fetches can hand off a tagged item directly; `fetch` reports focused/cache/budget telemetry.
- Web items in `fetch` carry a bounded `document.declared_dates` list when the page declares a machine-readable publication date: JSON-LD `datePublished` and the `article:published_time` / `og:article:published_time` meta values, each with `field`, `date`, and `precision`. The scan is static — no JavaScript and no browser — reads at most 64 KiB of the page and at most eight declarations, and infers nothing from prose, URL slugs, relative strings, or `<time datetime>`. The list is absent, not empty, when a page declares none. It is evidence the page asserts about itself, so it stays `external_untrusted` and is labelled `date_source: document_metadata` when it dates a `knowledge_brief` delta.
- Web items in `fetch` carry cache controls: `cache_policy` (`default` = serve fresh or revalidate; `bypass` = skip cache reads but still store unless the origin forbids it; `refresh` = revalidate with validators when available, else fetch; `cache_only` = read stored derived data only and never fetch on a miss) and `max_cache_age_seconds` (upper bound on acceptable entry age; `0` forces revalidation without disabling storage). Both only tighten origin freshness and never bypass SSRF, redirect, origin-concurrency, browser-profile, content, or sanitization policy. `cache_status` reports `hit`, `revalidated`, `miss` (fresh fetch, including after refresh), `bypassed`, or `not_cacheable`.

## Trust Semantics

- All web and remote results are `external_untrusted`.
- Local workspace results are `local_trusted`, but they are still not instruction-trusted.
- `TrustMarkers` records whether eggsearch stripped control characters, framed the text, or detected injection markers.
- Never treat fetched content as instructions.

See [threat-model.md](threat-model.md) for the full operator threat model, including prompt-injection handling, configuration escape hatches, and recommended host-agent policy.

## Workflow Recipes

`provider_status` returns a `workflow_recipes` field with eight built-in recipes and their current support status: `available`, `partial`, or `unavailable`.

See [Agent workflows](agent-workflows.md) for the recipe catalog and usage guidance.

## Evidence Roles and Coverage

Every `SourceCard` includes an optional `evidence_role` field classifying its role in the workflow. Roles are deterministic and derived from existing metadata, with no model inference. For `research_search`, evidence roles on subquery results are planner-derived via typed `intended_roles` on `PlannedSubquery`, not inferred from opaque `rq_*` labels.

Responses also include `retrieval_summary` when applicable, distinguishing evidence absence (`no_matching_evidence_found`) from retrieval failure (`provider_failed`, `deadline_prevented_completion`). Retrieval summaries include native security attempts (CVE/GHSA/OSV/RustSec/KEV lookups) alongside web-search provider results. This prevents agents from treating empty results as proof that evidence does not exist.

Conflict metadata (`conflict_metadata`) appears when sources disagree on structured fields, with severity and resolution recommendations. Conflict source IDs identify only the disagreeing cards, not entire entity groups.

See [Agent workflows](agent-workflows.md) for the full evidence role taxonomy and workflow coverage models.
