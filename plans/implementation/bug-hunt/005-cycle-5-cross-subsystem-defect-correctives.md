# M005 — Cycle 5 cross-subsystem defect correctives

Status: closed
Date: 2027-01-01
Owner: repository bug-hunt maintainers
Subsystem: repository bug hunt
Planning baseline: `d5b6b2a8ad6404efdf6c27f328850ff4084d32cf` on `release/v0.4.5` (`eggsearch 0.4.5`)

Why active and not proposed: cycle-5 interrogation confirmed 38 concrete defects
(C5-F1–C5-F38) against the baseline source through read-only verifier audits
(meta engines/workflows, fetch transport/browser, fetch content/PDF), the core
applicability pass, and the MCP/CLI audit follow-up. All have deterministic
expected behavior, reproducible code paths, and no policy choice or external
dependency blocking the fix. The temporary interrogation file `bugs.md` is
deleted once this plan absorbs the inventory below.

## Source roadmap and milestone

`plans/subsystems/repository-bug-hunt-roadmap.md` (active). This is M005. The
corrective work spans existing closed subsystem areas without reopening their
plans or roadmaps.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 (stable MCP contract), §4 (trust and
  safety bounds), §6 (distribution and operations), and §9 (verification gates).
- `plans/001-terminology-and-domain-model.md` §§1 and 3 (typed evidence
  semantics, availability, and applicability distinctions).
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, and 9.

## Applicable ADRs

- ADR-0002 (eggfetch transport ownership; no transport dependency changes).
- ADR-0004 (typed dependency evidence semantics).
- ADR-0006 (deterministic retrieval/identity and ordering).
- ADR-0014 (browser artifact/render bounds).
- ADR-0018 (challenge pass-cookie reuse bounds).
- ADR-0022 (nine-tool MCP surface and response contract).
- ADR-0030 (browser backend/resource posture).

## Primary class

Invariant. The fixes correct parser, version/range, dependency-line, forge
summary/preview/policy, provider wire-shape, repo-scope, package-path, browser
navigation/capture/lifecycle, cache freshness/scope, snapshot store, PDF
bounds/sanitization, Markdown line tracking, content classification, and
renderer truncation truth so malformed, boundary, or adversarial inputs cannot
silently drop, duplicate, misclassify, misattribute, misorder, or leak work.

## Current implementation evidence at `d5b6b2a`

Cycle-5 interrogation inspected the owning modules, their tests, and the
architecture contracts. Findings were confirmed by source tracing, existing
focused tests, upstream API documentation (GitLab blob search, Brave web search,
Go module proxy, Semantic Scholar/OpenAlex limits), and read-only probes of the
Go proxy. Existing tests miss these cases because they encode incomplete
fixtures, assert only partial behavior, or never exercise the failure/boundary
paths. The defect inventory below records each location, observed behavior, and
required correction.

## Defect inventory and required corrections

| ID | Location | Defect and required correction |
|---|---|---|
| C5-F1 | `src/meta/knowledge_delta/discovery.rs` (`GENERIC`, `is_generic`) | `GENERIC` is not sorted but `is_generic` binary-searches it, so `"changelog"` is missed. Restore sorted order and test generic-token classification. |
| C5-F2 | `src/meta/version_compare.rs` (`parse_version_suffix`, `compare_version_suffixes`) | Hyphenated numeric prereleases discard their number and take an alphabetic-prerelease rank, misordering `-10` vs `-2`/rc. Preserve the numeric identifier and rank numeric prereleases below named prereleases/release; regress ordering. |
| C5-F3 | `src/meta/version_compare.rs` (`evaluate_range`) | Comma-only ranges return `Some(true)` and unknown clauses before false clauses yield `None`. Require at least one clause and implement false > unknown > true conjunction semantics independent of order. |
| C5-F4 | `src/meta/advisory_range.rs` (`evaluate_range_expression`) | The clause fallback short-circuits on unknown with `?`, so order changes the result. Aggregate false/unknown/true across all clauses consistently with C5-F3. |
| C5-F5 | `src/meta/dependency_parse/python.rs` (`parse_requirements_txt`) | Trailing backslash at EOF drops the pending requirement, comments/blank lines mid-continuation leak state, and findings report the ending line. Assemble logical lines with a start line, flush at EOF, and finalize on comments/blanks. |
| C5-F6 | `src/meta/dependency_parse/mod.rs` (`clamp_source_lines`) | Out-of-range source lines are rewritten to `Some(line_count)`, fabricating a location. Set invalid lines to `None` and test directly. |
| C5-F7 | `src/meta/forge_adapter/gitea.rs`, `gitlab.rs` | A short final page reaching exactly `max_entries` falsely warns truncated; Gitea duplicates and GitLab can omit `aggregate_budget_exhausted`. Track short-page completion and emit exactly one budget warning after the loop. |
| C5-F8 | `src/meta/forge_adapter/mod.rs` (`build_response`) | `root_entries` uses unsorted/truncated-inconsistent entries, summary path lists preserve provider order, and `security_dir` is nondeterministic. Derive summaries from sorted/truncated entries and sort path lists deterministically. |
| C5-F9 | `src/meta/forge_adapter/budget.rs` (`read_error_body_preview`) | Oversized first chunks produce an empty preview and stream-failure markers can exceed small caps. Bound chunks to remaining room and cap the marker consistently. |
| C5-F10 | `src/meta/forge_adapter/policy.rs` | `::ffff:0.0.0.0` is classified Public instead of Reserved and IPv6 site-local `fec0::/10` is unclassified. Correct both classifications and extend policy tests. |
| C5-F11 | `src/meta/engines/gitlab_code.rs` | Live GitLab blob results have no `url`; `convert` skips every item. Construct the blob URL from base/project/ref/path when absent and update conformance fixtures to the documented no-`url` shape. |
| C5-F12 | `src/meta/engines/brave_api.rs` | Only human-readable `age` is parsed; structured `page_age` is ignored. Deserialize and prefer `page_age`, keeping `age` as fallback only when parseable. |
| C5-F13 | `src/core/package.rs` (`PackageEcosystem::registry_api_url`) | Go proxy paths need Go uppercase `!lower` escaping; percent-encoding makes uppercase modules 404. Apply Go escape rules while preserving segment traversal protection. |
| C5-F14 | `src/meta/engines/duckduckgo.rs` | Manual non-2xx check bypasses shared challenge/429 classification. Route through `read_search_body` so blocked markers and Retry-After are preserved. |
| C5-F15 | `src/meta/engines/semantic_scholar.rs`, `openalex.rs` | Request limits are unclamped to provider maxima (100/200). Clamp request parameters while preserving requested output limits. |
| C5-F16 | `src/meta/suggested_fetches.rs` (`find_manifest_in_repo`) | Always returns `Cargo.toml` for every path. Infer manifest from path extension (Rust/JS/Python/Go) and omit when unknown; add per-language tests. |
| C5-F17 | `src/meta/adapter/repo.rs`, `src/meta/engines/mod.rs`, GitHub/Gitea engines | `has_native_code` suppresses `repo:` fallback for every engine while GitHub/Gitea wrappers ignore `repo_scope`; GitHub/Gitea releases return empty and code/issues run globally. Add per-engine scope handling (GitHub qualifies search queries; Gitea filters/scopes; releases consume scope) and gate fallback per engine. |
| C5-F18 | `src/meta/challenge/anubis.rs` (`verify`) | Pass cookies on 4xx/5xx are accepted as Solved. Accept issued cookies only on success/redirect; otherwise return `Refused` with the rejected bound. |
| C5-F19 | `src/fetch/browser/navigate.rs` | `final_url` is read/policy-checked once before verification and never refreshed after challenge navigation. Re-read `page.url()` after verification and re-run policy validation before extraction/response. |
| C5-F20 | `src/fetch/client.rs` (`fetch_once`, `fetch_conditional`), `src/mcp/tools/web_fetch.rs` | Route decision/fingerprint is computed from the original URL before the code-host raw rewrite. Compute route from the effective fetch URL for request routing, mismatch checks, cache fingerprint, and response route metadata. |
| C5-F21 | `src/fetch/browser/navigate.rs` (`browser_result_to_response`) | Browser responses set `accept_policy: Some(Html)`, storing cache entries under html1 while HTML lookups use md1. Leave `accept_policy: None` so the requested policy key is used. |
| C5-F22 | `src/fetch/browser/navigate.rs` | Main-document CDP response headers are discarded. Capture cache-relevant headers into `TransportResponse.headers` and surface them as `response_headers` so Cache-Control/Vary/Expires/ETag work. |
| C5-F23 | `src/mcp/tools/web_fetch.rs` | Cached insertion stores unsolved challenge and interstitial gate pages under default TTL, so cache hits skip challenge replay and share a gate across URLs. Treat `manual_interaction_required`, challenge warnings, and consent-gate interstitials as not cacheable while keeping empty-shell documents cacheable, and regress with mock challenge and consent-gate pages. |
| C5-F24 | `src/fetch/snapshot/store.rs` (`observe_removed_sync`) | Removed-content probes only html/markdown/other. Probe `pdf_text` and `document` as well and test removal via a PDF/document representation. |
| C5-F25 | `src/fetch/snapshot/store.rs` | `max_page_count` lacks schema/index overhead and `compare_text` inserts before pruning, risking SQLITE_FULL and a stuck store at small limits. Reserve schema overhead pages, prune before put (and prune after), and regress small/near-cap limits. |
| C5-F26 | `src/fetch/cache.rs` (`CacheFreshness`) | `s-maxage` is collapsed into `max_age` for all scopes, including private Profile entries. Store s-maxage separately and resolve effective lifetime by cache scope. |
| C5-F27 | `src/fetch/cache.rs` | Freshness ignores `Age`/`Date`, serving stale upstream responses fresh. Parse initial age, subtract it from effective lifetimes, and carry it through 304 header merges. |
| C5-F28 | `src/fetch/browser/navigate.rs` | Interceptor/collector setup swallows listener/enable errors and fails open. Return typed setup errors from `enforce_policy_per_request`/`capture_main_response_status` and fail the render before navigation. |
| C5-F29 | `src/fetch/browser/lifecycle.rs` | Crash handler clears the browser slot without deleting the ephemeral user-data-dir; relaunch leaks it. Remove the launch-specific ephemeral directory when the handler exits, without racing new launches. |
| C5-F30 | `src/fetch/browser/profiles.rs` (`load_metadata`) | Metadata `id` is trusted without matching the directory or validating components. Validate the id and require it to match the directory, returning `ProfileError::MetadataCorrupt` otherwise. |
| C5-F31 | `src/fetch/pdf.rs` (`collect_outline_entries`) | Long `/Next` chains of untitled outline objects recurse without bound. Bound total visited outline nodes independent of emitted entries and mark truncation. |
| C5-F32 | `src/fetch/pdf.rs` (`try_extract_page_labels`) | Large `/P` prefixes are cloned for every page. Bound and sanitize the prefix and cap total generated label bytes/pages. |
| C5-F33 | `src/fetch/pdf.rs` | Outline titles and page-label prefixes bypass control/bidi stripping. Apply `strip_control_chars` before bounding and regress UTF-16 control/bidi inputs. |
| C5-F34 | `src/fetch/render/markdown_source.rs` | Block line ranges ignore newlines in text/HTML/fenced code and blank lines. Derive line numbers from parser source offsets and regress exact ranges. |
| C5-F35 | `src/fetch/classify.rs` | HTML detection is case-sensitive and misses `application/xhtml+xml`. Normalize the media type with a shared predicate and regress mixed-case/XHTML challenge and 429 classification. |
| C5-F36 | `src/fetch/pdf.rs` | Character budgets and `extracted_chars` count pre-sanitization text and ignore bound truncation. Strip/bound first, then count and propagate truncation. |
| C5-F37 | `src/fetch/render/csv.rs`, `notebook.rs` | Row/cell caps only set `text_truncated` and budget cuts only set `block_truncated`, allowing `document_truncated` to stay false. Set both flags for every drop condition and regress. |
| C5-F38 | `src/fetch/detect.rs` (`charset_from_content_type`) | Charset parser only reads the second segment with case-sensitive prefix and no unquoting. Parse parameters case-insensitively, unquote, normalize, and test. |

## Non-goals

- No change to advertised MCP tool names, tool descriptions, response schema,
  provider inventory/routing policy, fetch safety bounds, or deterministic
  content-derived ID semantics beyond the corrections above.
- No new dependencies, no production `reqwest`, and no live-network requirement
  in tests.
- No reopening or amendment of closed subsystem plans/roadmaps; closure is a
  new record under `plans/closure/bug-hunt/`.

## Invariants that cannot regress

- Version/range/dependency-line results stay deterministic and order-independent;
  forge summaries and warnings are sorted and accurate; forge policy rejects
  non-public addresses exactly.
- Meta providers decode real upstream wire shapes, honor documented request
  limits, apply repo scope natively, and never fabricate repository scope;
  challenge solvers accept pass cookies only from successful responses.
- Fetch transport applies the same proxy route to rewritten code-host URLs,
  browser responses preserve cache identity/headers, cache freshness honors
  scope and Age/Date, challenge pages are not cached as final content, snapshot
  stores stay usable at small limits and track all representation classes, and
  browser lifecycle never leaks ephemeral directories or trusts metadata ids.
- PDF extraction stays bounded and sanitized; Markdown line ranges match source;
  HTML classification is media-type-correct; renderer truncation flags agree.
- Existing tool surface pins, warning/provider inventories, docs guards, style
  ratchets, and keyless tests stay green; canonical `make check` and
  `packaging/check-planning-consistency.py` pass on the closing tree.

## Work packages

1. **WP1 — Core/meta parsing, ranges, dependency lines, forge adapter (C5-F1–C5-F10).**
   Fix generic token ordering, version suffix/range semantics, advisory fallback,
   requirements continuation, source-line clamping, forge truncation/budget
   warnings, deterministic summaries, bounded previews, and address policy.
   Add unit/property tests in owning modules and `tests/forge_adapter.rs`.
2. **WP2 — Meta engines, repo scope, package paths, suggestions, challenge (C5-F11–C5-F18).**
   Fix GitLab blob URL construction/fixtures, Brave `page_age`, Go path escaping,
   DuckDuckGo classification, academic limit clamps, manifest inference, per-engine
   repo-scope enforcement, and Anubis status checks. Update conformance fixtures
   and add mock/httpmock regressions.
3. **WP3 — Fetch transport, browser, cache, snapshot (C5-F19–C5-F30).**
   Refresh/revalidate browser final URL, compute code-host routes from the rewritten
   URL, preserve browser cache accept policy and headers, exclude challenge pages
   from caching, extend snapshot removal/bounds/prune behavior, make cache freshness
   scope/Age/Date-aware, fail closed on interceptor/collector setup, clean ephemeral
   browser dirs on crash, and validate profile metadata ids.
4. **WP4 — Fetch content, PDF, rendering, classification (C5-F31–C5-F38).**
   Bound PDF outline traversal and page labels, sanitize PDF strings, fix PDF char
   accounting, derive Markdown line ranges from offsets, normalize HTML detection,
   correct CSV/notebook truncation flags, and parse charset parameters.
5. **WP5 — Docs, inventory, gate, and closure.**
   Update `architecture/` docs, `docs/`, `architecture/test-inventory.md`,
   `architecture/maintenance.md` ceiling notes as needed, and `CHANGELOG.md`.
   Run focused suites, canonical `make check`, planning consistency, and
   re-measure test totals. Record closure evidence mapping every finding to its
   fix and regression test; commit and push to `release/v0.4.5`.
