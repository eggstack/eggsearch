# Fetch Deep Dive

**Location:** `src/fetch/` (11 top-level files + `browser/` + `render/`, 8 files each)
**Purpose:** Bounded single-URL HTTP(S) fetch with SSRF enforcement, two-tier
cache, origin control, content detection, structural rendering, and sanitized
output. Independent of `meta`; consumed by canonical `fetch` web/repo items,
`web_fetch`, `batch_fetch`, `repo_fetch` follow-ups, and CLI `fetch`. Entry: `src/fetch/mod.rs`.

---

## 1. Bounded Pipeline

One URL flows through seven stages. Every stage is bounded; truncation is
recorded, never silent.

```
validate_fetch_target (SSRF)
  -> cache lookup (raw tier -> derived tier)
  -> FetchClient bounded HTTP (manual redirects + address pinning)
  -> content detection (classify_content_type + detect::classify)
  -> extraction / rendering (render/*, extract, pdf)
  -> span / focus projection (span.rs, core/focus.rs via core/fetch_policy.rs)
  -> sanitize (core/sanitize.rs, three tiers)
```

### Typed target routing

Canonical `fetch` repo items and the direct-call compatibility aliases keep their
request and response contracts. Shared internal `FetchLocator` resolution
distinguishes the route before handing work to its owning handler:

| Locator | Owning path | Boundary |
|---|---|---|
| `WebUrl` | `web_fetch` or a batch web item through the bounded fetch path | HTTP(S) validation, `FetchClient` SSRF/redirect policy, content detection, and existing PDF/HTML/browser behavior remain authoritative. |
| `Repo` | Repo-item handler (canonical `fetch` and `repo_fetch` alias) | Structured host/owner/repo/ref/path and source-span semantics remain authoritative; a detected PDF retains the fetch document outcome and is not decoded as source code. |
| `Local` | Repo-item workspace handler (canonical `fetch` and `repo_fetch` alias) | Root name and relative path only; authorized workspace resolution and `safe_read_file` remain the read boundary. Local PDF extraction belongs to PDF M008. |

Resolution is classification, not a transport shortcut: it cannot bypass the
owning handler's validation or security policy. Canonical `fetch` exposes tagged
web and repo items; batch preflight uses the same typed resolution before any
fetch starts. Web items carry `pdf`, `render`, and `browser_profile` controls
through the shared web-fetch path, alongside per-item cache and focus options;
repo items carry source selection through the repo-item handler. The trusted
`codegg/host-local-scope` metadata is forwarded unchanged to repo items, so
workspace reads retain the authorized root and root-relative path boundary. A repo item with no
`ref_name` resolves the host default branch (`HEAD` on GitHub, GitLab, and Codeberg; `main` on
Gitea and Forgejo), and `ref_resolved` names the ref used. A span, line-range, symbol, or
character-clamped repo response carries the selected span in `text` and `lines` and omits the
whole-file `document`; a full-file repo response keeps it. Batch order, per-item failures, and
aggregate budgets remain owned by the batch envelope.

### Batch returned-character and emitted-payload budgets

The unified `fetch` envelope keeps the M036 readable measure, `chars_returned`,
unchanged: Unicode scalar values in top-level `text`, plus `title`,
`description`, visible link URL/text metadata, and for repo items string-valued
locator and returned URL fields. Repo `document` and `lines` are structural copies
of the text and are not counted again in this readable measure.

The aggregate `max_total_chars` budget is enforced against each item’s selected
response-detail projection. `payload_chars` is the Unicode scalar count of
`serde_json::to_string(&response_value)`, where `response_value` is the item’s
`response` after the same per-item projection used by the final output. Diagnostic
keeps the full response; standard, compact, and brief use their respective item
projections. `total_payload_chars` sums the projected payloads returned, with
omitted items contributing zero. Counters are refreshed after the final envelope
projection so brief-mode trimming and omitted results are reflected exactly.
The budget covers the sum of these response values, not the complete serialized
envelope: item wrappers, the results array, aggregate counts and telemetry,
warnings, addressing fields, and projection stamps are overhead outside the
measure.

When an item exceeds the remaining aggregate budget, shorten content first: web
`text`, repo `lines`, and container-document `document.parts[].text` are clipped
on UTF-8 boundaries until the projected response fits the remaining allowance.
The content fields stay present while any content can fit. A content cut is
recorded in `degraded_fields` as `content_truncated_to_budget` and sets
`truncated`. Only after content has been reduced to its minimum do optional
envelope fields such as `document.outline`, `document.metadata`, `links`, and
`attributes` degrade. Compact and brief projections may remove optional fields
before budgeting; those presentation choices are not budget drops and are not
listed in `degraded_fields`. The floor validation below rejects a first item the
ladder cannot render; `batch_total_budget_exhausted` is reserved for a later item
after an earlier item has rendered, not a successful empty-content result.

For web items with `include_links`, the explicitly requested link list is
charged against the caller's `max_chars` or batch `max_chars_per_item`
projected-content allowance and is trimmed to what remains. `links_truncated`
marks a cut; `links_truncated_reason` is `budget` for a budget cut or
`max_links` when the unchanged 100-link hard ceiling applies.

Before dispatch, a supplied `max_total_chars` below the pre-flight lower bound
is rejected with `invalid_semantic_value` for `max_total_chars`; that check
consumes no network time and the bound is not the item's rendering minimum. If
the request clears that check but the ladder cannot render content, post-dispatch
validation rejects it with `invalid_semantic_value` naming `max_total_chars`, the
requested value, and the measured minimum that renders content: the item's
projected payload with the content limit set to one character, measured at the
ladder's own detail.

Each degraded item emits one `batch_payload_budget_degraded` legacy warning naming
the sanitized item label, comma-separated `degraded_fields` markers, measured
`payload_chars`, the item allowance, and `max_total_chars`; the structured warning
uses the existing `fetch_content_truncated` code. A successful degraded item emits no
`batch_total_budget_exhausted` warning; that batch-level warning names the first
omitted, failed, or budget-skipped item, or a batch that reached the aggregate limit
with no degraded item, and a skipped item reports its actual remaining allowance.
`total_chars_returned` continues to sum the M036 readable measure and is distinct
from `total_payload_chars`.

The request-level `fetch` collection `offset`/`limit` address a zero-based half-open window over request `items`; `item_from`, `item_to`, and `item_total` report that window. `fetch_items_windowed` marks omitted request items, while `fetch_offset_past_end` marks an offset at or beyond the total. These warnings are distinct from per-web-item document-character windows; `fetch_content_truncated` is not the collection-window omission signal.

In compact projection, requested `include_links` retains the bounded links list and sets `links_truncated` if that list is clipped. When links were not requested and compact omits them, it sets `links_omitted_in_compact` instead.

1. **Validate.** `limits::validate_url` (sync shape check) runs first;
   `limits::validate_fetch_target` / `validate_fetch_target_with_resolved_addrs`
   (async full check + DNS) runs per attempt and per redirect hop.
2. **Cache.** Raw hit with fresh validators short-circuits the network; a fresh
   raw body under changed extraction params re-derives locally via
   `FetchClient::derive_from_raw` without refetching (§3).
3. **Transport.** `FetchClient::fetch` (or `fetch_conditional` for revalidation)
   performs the bounded HTTP exchange (§2).
4. **Detect.** `classify_content_type` (HTML / PDF / text gate) decides whether
   the body is even readable; `detect::classify` picks the document kind,
   language, and line-preserving flag for the renderer (§5).
5. **Render.** HTML goes through `render/blocks.rs`; code, CSV, notebooks, and
   Markdown sources go through their dedicated renderers; PDFs take the
   feature-gated `pdf.rs` path (§6, §7).
6. **Project.** Repo-item line/symbol selection uses `span::select_span`;
   `web_fetch` / `batch_fetch` focus queries project over the extracted
   `FetchDocument` via `core/fetch_policy.rs`. Both are post-extraction
   projections: they never change what is cached.
7. **Sanitize.** `client::sanitize_field` applies Tier 1 (control-char strip +
   length bound, always on) plus Tier 2 framing and Tier 3 injection-marker
   scan when `sanitize_output` is true. Every field records `TrustMarkers`;
   every response carries the `external_untrusted` warning.

Code-host source URLs are rewritten to raw content URLs before fetching; the
rewritten URL passes through the same validation pipeline, and the rewrite is
reported via `FetchTransform`.

---

## 2. FetchClient (`client.rs`)

`FetchClient { client, limits, user_agent, sanitize_output }` owns one shared
`eggfetch_core::Client` built by `build_transport_client`:

- `follow_redirects(false)` — redirects are **disabled** in transport and
  followed **manually**, one hop at a time.
- `client_timeout(timeout_ms)` sets pool / connect / write / read / total to the
  same budget, and each request builder re-applies it from the effective limits.
- Every hop resolves via `validate_fetch_target_with_resolved_addrs` and pins
  the request to that validated address snapshot, so the connect path cannot
  drift to a different DNS answer mid-attempt. DNS validation and SSRF
  authorization stay in `limits.rs`; eggfetch's resolved-route cache is
  transport reuse only.

### Per-fetch loop (`fetch`)

1. `validate_url` on the initial URL, then optional code-host rewrite.
2. Resolve two budgets: extraction runs at the document budget
   `document_chars = max_chars_cap`, while the returned `text` is projected at
   `window_chars = caller max_chars` (or `max_chars_default`), clamped to
   `max_chars_cap`. `raw_text` stays at `max_chars_cap` so internal consumers
   (repo-item line/span selection) see full source text.
   `document.document_truncated` reports extraction stopping at the document
   budget; `document.text_truncated` reports window clipping. `document.blocks`
   / `document.chunks` can therefore cover a document larger than one `text`
   window.
3. Loop: validate current URL with resolved addresses → send (with the selected `Accept` policy on
   every hop; conditional `ETag`/`Last-Modified` stay first-hop-only) → on 3xx require a non-empty
   `Location`, resolve relative targets, reject past `redirect_limit`, re-validate the target
   (failures map to `RedirectTargetBlocked`), continue.
4. On the final response, harvest `etag` / `last-modified` / `cache-control` /
   `expires` / `vary` for the cache layer.
5. `Content-Length` pre-check: a declared length above the effective body cap
   fails fast with `ContentTooLarge`. Unparseable lengths warn and fall through
   to the authoritative streaming cap.
6. Non-2xx becomes `HttpStatus`. Content-type gating runs twice from one source
   of truth: pre-body on headers + URL extension, then post-body with `%PDF-`
   magic sniff for mis-served PDFs.
7. Body streams through `append_bounded` (cap `FetchLimits::body_cap`, UTF-8-safe,
   sets `truncated`); `derive_from_raw` then builds the response, so cache raw
   hits reuse the exact rendering path as network fetches. A PDF body that was
   truncated at the cap is refused there as `ContentTooLarge` with the
   configured cap, never handed to the parser.

`fetch_conditional` repeats the loop with caller conditional headers for stale
revalidation; a 304 returns empty-body status so the cache layer can refresh
validators in place. Revalidation uses the representation-aware body cap
(`body_cap(is_pdf, is_document)`), joins repeated `Cache-Control` and `Vary`
header lines with commas before policy parsing, and holds the same per-hop
origin permit and circuit accounting as a normal fetch. Redirected raw-cache
entries are returned under the requested URL key while preserving the final
URL and redirect count for re-derivation.

### Representation negotiation (`accept.rs`, `negotiate.rs`)

Every HTML-ish fetch asks for Markdown first, because the efficient representation is the happy
path:

`Accept: text/markdown;q=1.0, text/html;q=0.9, */*;q=0.1`

`accept.rs` classifies the target before the request: extension-less and unknown targets, plus
ordinary `.html`/`.php`-style pages, use the Markdown policy; PDF and binary/media/archive targets,
JSON/XML/CSV/YAML/TOML and source/config extensions, code-host URLs rewritten to raw content, and
`metadata_only` fetches use the plain HTML policy. `metadata_only` is excluded because page metadata
lives in the HTML head. Browser transport is unchanged.

`AcceptPolicy` (`md1` / `html1`) is the short policy token carried into the raw cache key.
`negotiate.rs` owns the bounded fallback: a Markdown attempt that returns 406/415, an unsupported
content type, or an empty extracted body is retried **once** with the HTML policy on the same
origin-permit and redirect-safety path. Two requests maximum per fetch; `attempt_count` records the
real count. An origin that ignores the header and answers HTML or plain text is already usable and
is not retried — retrying 404/5xx under a second policy would only double traffic. The discarded
Markdown attempt is never stored.

Responses carry `representation: markdown | html`, and `FetchRenderMetadata` surfaces
`x-markdown-tokens` / `x-original-tokens` when the origin sends them.

### Timeout / byte / redirect / content-type policy

| Policy | Rule |
|--------|------|
| Timeout | `FetchLimits::timeout_ms` (default 8000). DNS phase consumes at most half (1500 ms floor); the remainder covers the HTTP round-trip plus body streaming. Send errors mapping to timeout become `FetchError::Timeout(timeout_ms)`. |
| Bytes | `FetchLimits::body_cap` caps the streamed body: `pdf_max_bytes` (default 16,777,216) when the response is PDF-identified by Content-Type or a `.pdf` path, `max_bytes` (default 2,000,000) otherwise. `max_chars_default` (12,000) is the returned-text window when a caller omits `max_chars`, and `max_chars_cap` (50,000) is both the document-extraction budget and the `raw_text` bound. `max_url_len` is 8192 bytes, enforced for the initial URL and every redirect target. |
| Redirects | `redirect_limit` (default 5) counts followed hops; exceeding it returns `RedirectLimitExceeded`. Missing/empty `Location` is `InvalidRedirectLocation`. Every hop re-runs target validation, including the `max_url_len` check. |
| Content-type | HTML (`text/html`, `application/xhtml+xml`), text (`text/*`, JSON/TOML/YAML/JS/XML families), and PDF (by type, `.pdf` extension, or magic) are accepted; anything else is `UnsupportedContentType`. PDF additionally requires the compile feature **and** `pdf_enabled` (`PdfNotCompiledIn` / `PdfDisabled`). |

### Site discovery redirect rule

Site inventory discovery (`site_map.rs`) reads the entry page under the ordinary
fetch policy, so every hop is re-validated and a cross-origin hop is refused
with `site_map_cross_origin_redirect`. One exception: a hop that changes only a
`www.` prefix on the same registrable domain, with the same scheme and the same
port, is followed, because the www-to-apex redirect is the ordinary public-web
case. The exception is one hop, never crosses a scheme or port change, and never
widens the origin beyond that registrable domain; every other cross-origin
redirect stays refused with the same code. Candidate admission applies the
same twin rule to the URLs a sitemap lists, not only to the hop that fetched it.

The normalized entry URL path is the inventory `scope` when deeper than `/`; a root entry has no scope. Sitemap candidates are admitted only at the scoped path or beneath it. When one-page link discovery is enabled and no scoped sitemap URL is found, bounded entry-page link discovery is tried under the same scope. An empty `site_map` can report `no_links_found`, `all_links_cross_origin`, `sitemap_empty`, `entry_unavailable`, `parse_break`, or `sitemap_format_unsupported` as `empty_state_reason`. The sitemap classifier is BOM-tolerant and root-tag aware: it checks a bounded 4 KiB prefix for `<urlset` or `<sitemapindex` before trying text. Plain-text sitemap documents are parsed as one absolute HTTP(S) URL per line, skipping blank lines and `#` comments; a comment-first URL list is still text. Empty or whitespace-only documents are counted as successful zero-entry documents and reach the normal `sitemap_empty` no-links outcome rather than `sitemap_format_unsupported`. `parse_break` is reserved for XML-shaped content that fails to parse, while a non-XML document with no admissible URL line reports `sitemap_format_unsupported`.

Each sitemap document is read under a 64 KiB byte cap, and at most 8 sitemap
documents are read. A cut increments `counts.sitemap_documents_truncated`.
When no sitemap-sourced candidate was admitted, `empty_state_reason` is
`sitemap_read_truncated` and the per-item warning begins
`site_map_sitemap_read_truncated:`; its message names the 64 KiB document cap
and the number of truncated documents. If a scoped sitemap candidate was
admitted, no read-truncation reason is set; `counts.sitemap_documents_truncated`
and the existing `truncated` flag disclose the partial inventory. These read
bounds are unchanged.

### Widened-client reuse rule (`with_timeout_ms`)

`TimeoutOverrideMode::Shared` vs `Widened` compares requested against base
`timeout_ms`:

- Equal or shorter: clone the shared eggfetch client and tighten only the
  logical `FetchLimits.timeout_ms`; the request-level `client_timeout()` enforces
  the stricter deadline without rebuilding transport.
- Longer: build one widened client through the same `build_transport_client`
  helper, because the wider client-scoped connect timeout is required by
  eggfetch's resolved-route transport.

Batch setup resolves this adjusted client once per batch before spawning item
futures — one adjustment per call, not per item.

## 3. Two-Tier Cache (`cache.rs`)

`FetchCache` holds two independent LRU tiers behind an `operation_gate` plus
per-tier byte budgets with exact accounting (drift self-heals in `stats()`).

### Raw tier: transport bytes

- `RawCacheKey { url, scope, accept_policy }` where `url` is the canonicalized form from
  `core::identity::canonicalize_url` (`build_raw_cache_key`) and `accept_policy` is `md1` or
  `html1`. The policy is a cache dimension, so a Markdown body can never be served for an HTML key
  or vice versa, including after a 304 revalidation.
- `RawFetchCacheEntry` stores `final_url`, `status`, filtered headers, `body:
  Arc<[u8]>`, `fetched_at`, `freshness`, `validators`, `scope`, content-type,
  content-length, redirect count, `representation` (`Http` vs `BrowserDom`),
  `truncated`, and `browser_escalated`.
- Either bounded HTTP bytes or the bounded rendered browser DOM can populate
  the tier; both re-derive through the same rendering path.
- Over-size bodies are refused, not partially stored.

### Derived tier: extracted documents

- `DerivedCacheKey { scope, raw_content_hash, extraction_key }` where the hash
  is `xxh3_64(body)` (`build_raw_response_hash`) and `ExtractionCacheKey`
  covers `extract_mode`, exact `max_chars`, `include_links`, `pdf_pages`,
  `pdf_ocr`, `include_media`, `renderer_version: 11`, `sanitize_output`,
  the selector-scope and route fingerprints, and the computed extraction
  classification shape. The classification descriptor carries URL-derived
  extraction shape (for example `source_extension`- or URL-language-driven
  language hints, container format/TSV shape, and text/HTML/PDF kind), never
  the full request or final URL; entries whose fresh-miss classification
  differs stay separate, while URLs whose fresh-miss classification agrees
  still share one derived entry. Version 11 stores URL-neutral pre-framing
  title, description, text, container parts, and document-identity inputs,
  clears URL-derived links, HTML Markdown-mode rendered blocks/chunks, and
  URL/header-derived metadata, and reconstructs every field on a hit from the
  hit raw entry and `final_url`: title, description, text, and container part
  title/text are re-framed, part character counts match the rendered text,
  links are re-extracted with the hit base URL (including `same_domain`,
  `link_kind`, counts, caps, and over-long filtering), HTML Markdown-mode
  blocks, chunks, and caller window are re-rendered with the hit base URL,
  URL-derived metadata (`source_extension`, `detected_language`) and
  header-derived metadata (`charset`, `markdown_tokens`, `original_tokens`)
  are refreshed, and document and chunk identities are recomputed from the hit
  `final_url`, neutral title, and identity kind. Version 10 stored title,
  description, text, container parts, and identity neutrally but kept
  miss-URL links, rendered Markdown targets, and URL-derived
  metadata/classification. Version 9 stored only title and description
  URL-neutrally. Version 8 adds the bounded declared-publication-date scan to
  the derived payload. Version 6 covers the extraction-fidelity and bound changes and invalidates
  every derived-cache entry class, not only container-document entries. Version
  5 isolated document-scoped extraction; version 4 isolates the encrypted-PDF
  refusal behavior; version 3 isolates entries derived before PDF page
  classification stopped depending on `include_media`; version 2 isolated
  entries written before representation negotiation existed.
- `DerivedDocumentCacheEntry` stores the URL-neutral extracted title,
  description, text, container parts, and identity inputs (neutral title and
  identity kind), `raw_text`, truncation flags, the structured
  `FetchDocument` (blocks, outline, chunks with URL-derived `doc_id`,
  non-PDF chunk IDs, links, and HTML Markdown-mode blocks/chunks cleared),
  trust markers, legacy and structured warnings, the manual-interaction flag,
  and transport tag. Every cache hit recomputes links and HTML Markdown-mode
  rendered blocks/chunks with the hit `final_url`, refreshes URL- and
  header-derived metadata and classification from the hit raw entry, and
  frames and projects neutral values through the same sanitization/framing
  helpers as a miss, preserving caller windows, truncation flags, trust
  markers, and warnings; a same-URL hit equals a fresh miss after normalizing
  cache-status fields.
- Internal hot paths share entries as `Arc` (`get_derived_shared`); the owned
  `get_derived` is a compatibility wrapper.
- A fresh raw hit under changed extraction params re-derives locally: same
  bytes, new derived key, no network I/O.

### Scopes and freshness

- `CacheScope::Anonymous` is the shared default; `CacheScope::Profile(ProfileId)`
  partitions browser-profile fetches by **opaque** profile ID (`prof_<fnv>`),
  never the display name. `invalidate_scope` scans both tiers under a write gate
  so profile deletion cannot leave a half-invalidated view.
- `CacheFreshness::from_headers` parses `cache-control` (`max-age`,
  `s-maxage`, `no-store`, `no-cache`, `private`), `expires` (RFC 2822 /
  3339 / legacy-zone HTTP dates), `age`, `date`, `etag`, `last-modified`,
  and `vary`. Scope-aware freshness (`is_fresh_for_scope`,
  `effective_max_age`) applies `s-maxage` only to `CacheScope::Anonymous`
  shared entries and `max-age` to private `Profile` entries, and subtracts
  `Age` and the apparent age from `Date`. Entries without an explicit origin
  lifetime are stale (no default TTL).
- `should_cache_response` refuses `no-store`, non-2xx, `private` in anonymous
  scope, any `Vary` token besides `Accept-Encoding` and `Accept`, and image/audio/video plus
  `application/octet-stream` bodies. `Accept` is supported because the request value is fixed
  server policy carried in the cache key, not caller input.
- Stale entries with validators revalidate with `If-None-Match` (preferred) or
  `If-Modified-Since` (`build_request_conditional_headers`); 304 merges only
  supplied fields per RFC 9111 §4.3.4 (`apply_304_headers`), including refreshed
  `s-maxage`, `Age`, and `Date`. `CacheStatus` reports `Hit`,
  `Revalidated`, `Miss`, `Bypassed`, or `NotCacheable`.

### Cache policy: reuse tightens only

Agent-visible `FetchCachePolicy` (`core/fetch.rs`, validated by
`core/fetch_policy.rs::validate_cache_age`) plus `max_cache_age_seconds`
(0–2,592,000) ride on `web_fetch` and per `batch_fetch` web item:

| Policy | Behavior |
|--------|----------|
| `default` | Serve a fresh eligible entry; else revalidate with validators when available, else fetch. |
| `bypass` | Skip cache reads; the network fetch still populates the cache unless the origin forbids storage. |
| `refresh` | Never serve on local freshness alone; revalidate with `ETag` / `Last-Modified` when available, else fetch. |

`max_cache_age_seconds` is an upper bound on acceptable entry age (`0` forces
revalidation without disabling storage). Neither control bypasses SSRF,
redirect, origin-concurrency, profile-isolation, content, or sanitization
policy. Conditional revalidation treats HTTP 304 as a revalidation signal, not
a redirect.

### Durable snapshots (`snapshot/`, opt-in)

`FetchCache` is memory-only by design: it bounds bytes and dies with the
process. Change comparison needs the opposite property — the same document must
be addressable across restarts — so it lives in a separate, opt-in SQLite store
under `src/fetch/snapshot/`, never in the two-tier cache.

- `store.rs` opens `<data_local_dir>/eggsearch/snapshots.sqlite3` (or the
  `[fetch.snapshots].path` override) with the same hardening as the local
  evidence index: `secure_delete`, `journal_mode = DELETE`, a
  `max_page_count` derived from `max_bytes` with a fixed eight-page schema
  overhead reservation above content capacity, `busy_timeout = 5000`, a `0700`
  directory, and a `0600` file. `user_version` is the schema version; a newer
  schema fails with `snapshot_store_schema_unsupported` and a corrupt file with
  `snapshot_store_corrupt`. Neither resets the store. Removed-entry probing
  checks all five representation classes (`html`, `markdown`, `pdf_text`,
  `document`, `other`), and a near-cap insert projects incoming bytes and rows
  to prune before storing, then prunes again after the write.
- `diff.rs` normalises the extracted text, hashes it with SHA-256 for equality,
  and produces a `similar` Patience diff with three context lines. The cost
  guard is size-based on line counts, never wall-clock, so repeated runs are
  byte-identical.
- `mod.rs` resolves the key, drives the store, and builds the `change` object
  outside the MCP handler, because `mcp/tools/web_fetch.rs` sits against its
  ordinary 1,600-line ceiling.

The key includes `CacheScope`, so a snapshot written under a browser profile is
invisible to anonymous requests and to other profiles. Only sanitised extracted
text and metadata are stored — no raw body, headers, credentials, or profile
data — and browser-rendered responses are excluded. Degradation is explicit: a
disabled store reports `snapshot_store_disabled` and omits `change`; a store
error reports `snapshot_store_unavailable` and still returns the fetched
document.

---

## 4. OriginController (`origin.rs`)

Per-origin (`OriginKey { scheme, host, port }`) concurrency, retry, and circuit
breaking shared by the fetch path:

- `OriginPolicy` defaults: `http_concurrency` 2, `browser_concurrency` 1,
  `retry_max_attempts` 2, `retry_base_delay_ms` 250, `retry_max_delay_ms` 4000,
  `circuit_failure_threshold` 3, `circuit_duration_ms` 60,000.
- `acquire` takes an owned semaphore permit after rejecting open circuits
  (`CircuitOpen { remaining_ms }`); `record_success` clears consecutive failures
  and any open circuit; `record_failure` applies jittered exponential backoff
  (`base * 2^count`, capped) and opens the circuit at the threshold (capped at
  120 s). `NonRetryable` resets the counter and returns `NoBackoff`.
- `acquire_bounded(key, wait)` wraps `acquire` in a deadline and returns
  `AcquireTimedOut { wait_ms }` instead of waiting forever, so a limiter can
  never outlive the request budget.
- The redirect loop holds **at most one** permit, for the origin currently being
  contacted: it is released and re-acquired only when the next hop changes
  origin. Holding one permit per hop would let a chain that revisits one
  cross-origin host consume the whole per-origin semaphore (`http_concurrency`
  2 by default, `redirect_limit` 5) and block permanently on the next acquire.
- Classification: `classify_http_status` (429 → `RateLimited`, 502–504 →
  `Retryable`), `classify_network_error` (reset/refused/DNS/broken-pipe/EOF →
  `Retryable`), plus typed eggfetch classifiers so timeouts and refused/DNS
  failures drive retryable backoff.
- `parse_retry_after` accepts delta-seconds or HTTP dates clamped to 300 s;
  `should_retry` enforces the attempt cap for `Retryable` / `RateLimited` only.
  State is LRU-capped by `max_entries` (oldest last-access evicted).

---

## 5. Content Detection and Link Extraction

### `detect.rs`

`classify(content_type, url, body) -> DetectedContent { kind, language,
line_preserving }` with strict priority: Content-Type header → URL extension →
byte heuristics. Header and extension tables cover Markdown, JSON (`+json`
suffix included), TOML, YAML, diff/patch, CSV/TSV, XML/RSS/Atom/SOAP, notebook
(`.ipynb`), AsciiDoc, RST, and per-language code types with language hints.
Unknown or `text/plain` bodies fall to an 8 KB / 200-line heuristic (shebang,
imports, `fn`/`def`/`func`/`struct`/`class` signals, brace depth) returning
`Code` or `PlainText`. Shebang detection reads the interpreter token, mapping
Node interpreters to JavaScript and shell interpreters to Bash rather than
matching substrings in the script. Extension checks inspect the parsed URL path
(so query strings and fragments do not hide `.tsv` or another suffix), and
source-extension metadata comes only from a dot in the final path segment. The
`line_preserving` flag selects the line-preserving renderer in `FetchClient`.

### Container documents (`documents/`, feature `documents`)

`DocumentKind` describes text-shaped content and is matched exhaustively across
the renderer, so container formats do not extend it. A separate
`DocumentFormat` (`Csv`, `Epub`, `Docx`, `Xlsx`, `Pptx`) is detected by
content type, then URL extension, then container introspection — `mimetype` for
EPUB and `[Content_Types].xml` for OOXML, because a `PK` signature alone
matches every ZIP. A `text/*` content type that is not itself a recognized
container type stops the detection before the URL extension is consulted, so a
CSV served as `text/plain` is rendered as text rather than extracted as a
container. ODF, legacy binary Office, and RTF resolve to
`document_unsupported`; password-protected OOXML (CFB `EncryptedPackage`)
resolves to `document_encrypted`.

`FetchClient` mirrors its PDF early return with a document path: the pre-body
gate admits a supported format only when the feature is compiled in. The
extractor input ceiling is 16 MiB (`MAX_INPUT_BYTES`), additionally clamped by
`[fetch].max_bytes` (2,000,000 bytes by default); extraction sees only the
admitted body. The same extraction runs from a fresh response and from
raw-cache re-derivation. With the feature off, every path behaves exactly as
before.

Bounds are enforced on real inflated bytes, not on central-directory sizes,
which the archive controls: `MAX_DECOMPRESSED_BYTES` is 64 MiB, the inflation
ratio is 100:1, and the archive-entry and part bounds are 4,096 each.
`MAX_DOCUMENT_CHARS` caps extracted text at 200,000 characters per document.
The rendered per-part budget defaults to 12,000 characters
(`[fetch].max_chars_default`) and can be addressed up to `[fetch].max_chars_cap`
(50,000 by default); those budget defaults are not the hard extracted-text
ceiling. XML nesting depth is 64. `MAX_XML_TOKENS` is 262,144 for the
token-scanned DOCX body, PPTX slide documents, and EPUB spine documents.

Workbook extraction bounds 200,000 observed cells (`MAX_CELL_COUNT`) across
the workbook. Because the spreadsheet reader allocates a dense rectangle over
observed cells, the bounding rectangle spanned by those cells is bounded too.
The sheet-size scan streams sheet XML and counts observed `<c>` elements
instead of collecting a token vector; declared `<dimension>` and the
column-times-row product are not treated as content. Thus a sheet declaring
`A1:XFD1048576` but populating one cell extracts normally, while a genuinely
over-cap sheet is refused. CSV has the same 200,000-cell bound and enforces it
incrementally during the scan, refusing at the cap rather than after building
a row.

For XML text extraction, the five predefined XML entities (`&amp;`, `&lt;`,
`&gt;`, `&quot;`, `&apos;`) and decimal and hexadecimal character references
are decoded into the surrounding text run. An undeclared named reference such
as `&nbsp;` is preserved as its literal source text, neither dropped nor
expanded; there is deliberately no HTML entity table, so output never depends
on a table version. Adjacent character data, CDATA, and references merge into
one text run, so no separator is inserted inside a word.

A plain `<!DOCTYPE html>` with no internal subset and no `SYSTEM` or `PUBLIC`
identifier is accepted. A doctype body containing `[`, `SYSTEM`, or `PUBLIC`
(case-insensitive) is refused as `document_malformed`. No entity is ever
resolved from a doctype, and no external entity, `XInclude`, or external
relationship is resolved. Manifest `href` values are percent-decoded as UTF-8
before the path-safety checks and archive lookup. Entries are never extracted
to disk, and absolute and parent-traversal names are rejected. A malformed
container returns `document_malformed`, never an empty success.

Ordering is fixed and independent of ZIP directory order: DOCX body order, PPTX
`presentation.xml` slide order, workbook sheet order, EPUB spine order, and
fixed 100-row CSV blocks. `FetchDocument` carries `format`, `parts`, and
`parts_total` additively; the response-level `text` remains the bounded
concatenation, so an agent that never reads `parts` still sees the document.
Each part carries its extractor truncation flag: the part that reaches its
character budget is flagged, later parts are not, and `document_truncated` is
true when any part was cut.
The document path is admitted before the ordinary HTML/text/PDF rejection, so a
container format is no longer refused as an unsupported content type when the
feature is compiled in; with the feature off, that rejection is unchanged.
Part selection is not a request control in this version: there is no
web-fetch part selector, so every part is returned and `parts_total` reports
the count.

In a build that has the feature, `[fetch].documents_enabled` (defaulting to the
compiled-in state) is an operator switch. Both the pre-body path and raw-cache
re-derivation refuse a detected container with `document_disabled` before
parsing, so a cached body cannot bypass it. `provider_status` reports
`documents_capabilities { compiled, configured, usable, formats }` and
`server_capabilities.container_documents`: `compiled` reads the build, and
`configured` requires both the feature and the setting, so a build without the
feature reports all three false even if the setting is `true`.

### `extract.rs`

Legacy HTML helpers kept alongside the block pipeline: `HtmlExtractor` /
`extract_content` (title, meta description, body text with chrome-element
stripping, depth-capped recursion, non-UTF-8 lossy fallback with
`NON_UTF8_WARNING`) and `extract_links_from_html`. Link collection caps at
`MAX_LINKS = 100` and reports `(links, total_seen, truncated)`, setting
`truncated` only when an otherwise-admissible link is omitted;
`classify_link` assigns `SamePageAnchor`, `Pdf`, `Image`, `SourceCode`,
`Download`, `Feed`, GitHub/GitLab `Issue` / `PullRequest` / `Release`,
`SecurityAdvisory`, `Documentation` / `ApiReference`, `SameDomain`, or
`External`, plus `same_domain` and `rel` fields.

`extract_links_from_markdown` mirrors that contract for a negotiated Markdown
representation: `pulldown-cmark` link events, the same resolution and
classification rules, the same `MAX_LINKS` cap, and the same
`(links, total_seen, truncated)` triple. Without it `include_links` would
silently return an empty list on every origin that honours `Accept:
text/markdown`. Both extractors resolve relative targets, `same_domain`, and
host-sensitive `link_kind` against the page `final_url`; a derived-cache hit
therefore re-runs extraction from the hit raw entry and `final_url` rather
than reusing miss-URL links.

---

## 6. Render Subsystem (`render/`, 9 files)

| File | Responsibility |
|------|---------------|
| `mod.rs` | Re-exports; `render_blocks` / `RenderedBlocks` entry |
| `blocks.rs` | HTML → `Vec<RenderedBlock>` + outline (headings, paragraphs, lists, code, tables, quotes, definitions) |
| `text.rs` | `render_blocks_text` — blocks → plain text |
| `markdown.rs` | `render_blocks_markdown` — blocks → Markdown (`#` headings, fenced code, `[text](url)` links) |
| `code.rs` | `render_code` / `render_diff` / `render_plaintext` — line-preserving renderers with 1-based line ranges; truncation flags are set only when content is omitted |
| `csv.rs` | `render_csv` — bounded table preview (100-row cap, column-count header); row and budget truncation set both truncation flags |
| `notebook.rs` | `render_notebook` — Jupyter cells to `[cell N (type)]` blocks; never executes code, outputs skipped; cell and budget truncation set both truncation flags |
| `markdown_source.rs` | `render_markdown_source` — pulldown-cmark parse of `.md` sources (tables, tight/loose list items, strikethrough); emits flat and nested list items once each in source order; headings preserve inline code, including code-only headings; block line ranges come from parser source offsets across blank lines, fenced code, HTML blocks, and tables |
| `streaming.rs` | React streamed placeholder relocation — finds the `$RC`/`$RS` calls in inline script text and places the streamed nodes |

`blocks::render_blocks(html, base_url, max_chars, markdown)` returns
`(title, description, RenderedBlocks, warnings, non_utf8)`:

- Content-root selection probes `main`, `article`, `[role=main]`, `body` in
  order and takes the first root yielding ≥1 block and ≥50 chars; sparse roots
  fall back to `body`.
- Skips chrome subtrees (`script`/`style`/`nav`/`header`/`footer`/`aside`,
  `hidden` / `aria-hidden`); headings build blocks plus outline entries with
  slug anchors; `<pre>` preserves whitespace with language detection; tables
  render as pipe Markdown with an irregular-row warning, honor Markdown mode and
  `base_url` for cell links and inline code, and nested tables render only the
  rows they own.
- Truncation is block-boundary-aware: whole blocks are kept while the character
  budget lasts, code blocks snap to a newline when past the halfway point, and
  stale outline entries are pruned. `text` vs `markdown` modes differ only in
  the final projection plus inline `` `code` `` / `[text](url)` collection.
- Inline collection preserves source whitespace boundaries around inline text,
  links, and code in both text and Markdown modes. Final normalization collapses
  repeated whitespace without joining adjacent words or inventing separators;
  raw code-block whitespace is unchanged. Markdown-mode inline link targets
  resolve against the render `base_url`, so a derived-cache hit re-renders
  blocks and chunks with the hit `final_url`.

### React streamed placeholders (`streaming.rs`)

React's streaming server rendering emits late content into place with an inline script call: the
server writes a placeholder and a script that relocates the real nodes, so the content is in the
HTML but not where a DOM-order walk reads it. `src/fetch/render/streaming.rs` collects the inline
script text (bounded to 64 script nodes and 512 KiB), finds the `$RC(a,b)` and `$RS(a,b)` calls
with a literal scanner, and relocates the node with id `b` into the position of the node with id
`a`. `$RC` also drops the loading fallback from `a` up to the matching `<!--/$-->` comment,
counting the `$`, `$?`, `$!`, and `/$` boundary comments for depth, and skips the content
node it just placed while detaching fallback nodes. The pass runs once on the
parsed document, before content-root selection, so a relocated node can itself be the content root,
and it stops at 256 moves. A missing id, a self-referential pair, or a malformed depth count skips
that pair and leaves the document unmodified; the pass never removes content it could not place and
never evaluates JavaScript. The relocated content loses its `hidden` attribute, as the client
runtime does, so the block walk sees it.

Non-HTML bodies dispatch on `detect.rs`: notebooks, CSV, XML/RST/AsciiDoc,
Markdown sources, diffs, line-preserving code, or plain paragraphs. Code/diff
renderers split at 200 lines per block with per-block line ranges; CSV caps at
100 rows with a column/row header; notebooks cap at 200 cells and degrade to a
single `RawText` block for non-notebook JSON. CSV and notebook renderers raise
both `text_truncated` and `block_truncated` for row/cell caps and character-budget
cuts so a truncated document never stays reported as untruncated.

---

## 7. PDF Gate (`pdf.rs` + `pdf_quality.rs`, feature `pdf`)

Double-gated: the `pdf` Cargo feature must be compiled in **and**
`FetchLimits::pdf_enabled` must be true, else `PdfNotCompiledIn` / `PdfDisabled`
before any body bytes are retained. `PdfNotCompiledIn` names the feature, the
`docs/features.md#pdf-extraction` anchor, and `cargo build --features pdf`.

Detection combines Content-Type, `.pdf` URL extension, and `%PDF-` magic. The
first two also pick the body cap (`FetchLimits::body_cap` in `limits.rs`): such a
response is read under `pdf_max_bytes` (default 16 MiB, validated to
`1..=268_435_456`), everything else under `max_bytes`. A PDF recognised only by
magic reaches the body read without either signal and therefore stays under
`max_bytes`; the cap cannot be widened after bytes have been consumed. That
asymmetry is deliberate and documented, not widened.

Size is reported as size: a PDF refused by the `Content-Length` pre-check, or
truncated at the effective cap, returns `FetchError::ContentTooLarge` naming the
cap. A truncated body never reaches the parser, so a budget problem cannot be
reported as `PdfParseError`.

`detect.rs::classify` gained the `application/pdf` arm in the same change, so the
document classifier and the fetch gate cannot disagree about a PDF.

`extract_pdf_text(bytes, max_chars, PdfLimits, PdfExtractOptions)` via `lopdf`:

- `PdfLimits { max_pages` (25), `max_chars_per_page` (12,000),
  `max_total_chars` (50,000), `max_decompressed_bytes` (67,108,864) `}` bound
  pages, per-page text, the running total (exceeding the total stops after the
  current page with a warning), and the document's total stream expansion.
- Page selection parses `1-3,5` specs (`parse_pdf_page_spec`:
  1-indexed, sorted, deduplicated, range and `max_pages` caps) and validates
  against the real page count (`PdfPageOutOfRange`, `PdfPageCapExceeded`,
  `PdfPageSpecInvalid`).
- Encrypted documents fail with `PdfEncrypted` before any page access,
  whether or not `password` (`RedactedString`) is supplied; unparseable bytes
  fail with `PdfParseError`.
- `pdf_quality.rs` owns `classify_page_quality`, `count_cid_tokens`, and
  `count_page_images`. Image presence is computed for every extracted page
  regardless of `include_media`, so an image-only page classifies as
  `ScannedOrImageOnly` (0.10) at default settings; `include_media` only decides
  whether `image_count` is populated in page metadata. Image counting resolves
  `/Resources` inherited from page-tree ancestors and counts only XObjects
  whose resolved `/Subtype` is `/Image`.
- OCR policy: `Never` and `Auto` both extract, and `Auto` adds a per-page
  `PdfOcrUnavailable` structured warning for scanned pages. `Always` fails
  closed with `PdfOcrUnavailable` because it demands a capability the build does
  not have. No build performs OCR.
- Output is page-indexed `Paragraph` blocks plus a `Page N` outline, legacy
  `--- Page N ---` text, Info-dictionary metadata, outline extraction, and
  per-page quality (`CleanText` 1.0 down to `Blank` 0.0) rolled into
  `quality_score` and `content_ok`. All-blank documents return
  `PdfNoExtractableText`. Page labels follow ISO 32000-1 Table 159 with fresh
  per-dictionary defaults (an absent `/S` omits the numeric suffix); label
  prefixes are control-stripped and bounded at 200 characters, generated labels
  are capped at 1,024 pages and 100,000 characters total, and outline titles are
  control-stripped before the 200-character bound. Outline traversal visits at
  most 1,024 nodes independent of emitted entries and walks `/Next` siblings
  iteratively, warning only when an entry or node is actually omitted (a 201st
  entry, a depth cut, or the visit budget). Page text is sanitized and bounded
  before character accounting, so per-page and total budgets, `extracted_chars`,
  the running totals, and the truncation flag reflect the post-sanitization
  bounded text; a total-character cutoff still emits its `Page N` outline entry
  and page metadata and updates the running totals.
- `MetadataOnly` extract mode skips text extraction and returns fetch metadata
  with an empty PDF document shell.

`provider_status.pdf_capabilities` keeps its `{ compiled, configured, usable,
layout, ocr }` shape: `usable` is `compiled && configured`. The budget is a
limit, not a usability term, so it does not appear there.

### Bounded stream scan (`pdf_stream.rs`)

`scan_stream_budget(bytes, budget)` runs as the first statement of
`extract_pdf_text`, before `Document::load_mem`, and refuses the document at the
first breach. It is one forward pass over the raw buffer: no hash iteration, no
second parser, and identical bytes with identical configuration produce the
identical outcome.

- It finds each `stream` keyword (excluding `endstream`), takes the dictionary
  immediately before it, and reads `/Length`, `/Filter`, `/DecodeParms`,
  `/Type`, and `/W` from that dictionary only.
- The content region uses the declared `/Length` when it is a direct integer
  and `endstream` follows; otherwise it falls back to the next `endstream`. An
  indirect `/Length` is resolved first by locating its `N G obj` header and
  reading the integer that follows it. If the reference resolves, the direct
  rule applies; if it cannot be resolved, a filtered stream is still refused
  instead of falling back, because `lopdf` resolves the reference and inflates
  the full declared extent, which the `endstream` fallback can under-measure
  when the compressed bytes contain that keyword.
- `FlateDecode` is inflated through a reader capped at the stream's remaining
  allowance plus one inflate block, including `lopdf`'s raw-deflate retry for a
  zlib stream that produces nothing. `ASCII85Decode`, `ASCIIHexDecode`, and
  `RunLengthDecode` are decoded under the same cap. A filter name `lopdf`
  cannot decode stops the chain: when it is the first stage the stream
  contributes nothing, because `decompressed_content` returns `Unimplemented`
  and every caller then uses the raw, input-bounded bytes; when it follows a
  decoded stage, the stages before it are still counted because `lopdf`
  inflates them before returning that error. `LZWDecode` and `BrotliDecode`
  cannot be measured without a second decompressor, so a stream using either
  is refused.
- The per-stream limit is `min(configured, remaining document allowance)`; the
  per-document limit is the configured total, so no distribution across streams
  can evade it.
- Declared geometry is checked before it is allocated: an xref stream whose
  `/W` field width exceeds eight bytes, or whose widest declared row exceeds
  the remaining allowance, is refused, because `decode_xref_stream` allocates
  `vec![0u8; width]` per field before reading an entry. A `/DecodeParms`
  predictor row (`Predictor` 10–15) that exceeds the remaining allowance is
  refused for the same reason, with row size computed by ceiling division of
  `columns * colors * max(1, bits)` by 8 to match lopdf's allocation.
- A breach is `FetchError::PdfDecompressionBoundExceeded { measured, budget }`
  with kind `pdf_decompression_bound_exceeded`. `measured` always exceeds
  `budget`: it is the accounted bytes for a measurement breach, and
  `budget + 1` for a structural refusal (an unmeasurable `LZWDecode` or
  `BrotliDecode` stream, an unresolvable indirect `/Length` on a filtered stream,
  or a width beyond eight bytes). No
  page metadata, text, or blocks are produced.

An `/Encrypt` document is refused before decryption is ever considered:
`Document::authenticate_password` validated a password but never replaced
ciphertext, and ciphertext cannot be measured by the scan. `pdf_password` stays
in the tool schema for wire compatibility and is documented as unsupported.
That outcome narrowing advanced the derived-cache renderer version to 4; the current version is 5 after document-scoped extraction.

---

## 8. Egress Route (`egress.rs`, feature `egress`)

Opt-in listener-free HTTP/SOCKS proxy-chain dialer beneath eggfetch.
`EggressDialer` implements eggfetch's `Dialer` with
`OutboundConnector::connect_tcp_detailed` and typed error mapping
(Timeout→Timeout, Authentication→Authentication, Policy→Rejected,
DNS/refused/unreachable→Connection, TLS/protocol/other→Other).

- `build_connector` validates the `[egress]` chain: `http` / `socks4` /
  `socks5` schemes only, proxy passwords resolve from `password_env` at build
  time (missing/empty/incomplete credentials fail), and diagnostics stay
  redacted (`route_summary` never leaks usernames or env names).
- `apply_route` leaves direct builders untouched when no route is configured
  and **fails closed** when a route is configured without the `egress`
  feature (rebuild with `--features egress` or disable `[egress]`).
- Scope is provider search-engine upstreams only. Dynamic SSRF-pinned
  `FetchClient` paths never use this module; forge, package-resolver, updater,
  loopback health, rmcp, and browser traffic stay direct. Eggfetch keeps owning
  HTTP, pooling, destination TLS/SNI, decompression, redirect mechanics, and
  deadlines above the dialer. Prebuilt/default binaries exclude the feature.


### Dynamic-fetch proxy route (native eggfetch `proxy`)

Dynamic web fetch gains a single-endpoint proxy route through eggfetch's own
`proxy` feature (`src/fetch/proxy.rs`), never through `egress.rs`.
`FetchClient::with_proxy_route` clones the direct client; the `fetch` and
`batch_fetch` web-item handlers call it, and knowledge-brief web fetches reach
the same handler. `repo_fetch`, site discovery, and browser traffic stay direct.

The route decision is selected once from the initial URL and must stay
identical for every redirect hop; a hop that would change it fails with
`proxy_route_changed_by_redirect`. Each hop still runs
`validate_fetch_target_with_resolved_addrs`, and a proxied hop applies the
per-request `proxy_target_addresses` pin instead of `resolved_addresses`.
Plaintext targets under a proxy route are refused before I/O, as are SOCKS5H
and `https://` proxy endpoints. Proxy environment variables are never read.

Cache identity carries `route_fingerprint` on both the raw and derived keys, so
a direct entry never serves a proxied request. `cache_only` computes the
fingerprint without any network access. `provider_status` exposes a redacted
summary. See ADR-0025 and `docs/features.md` § Dynamic-Fetch Proxy Routing.

---

## 9. Browser Rendering (`browser/`, 8 files, feature `browser`)

Headless Chrome/Chromium over CDP. The `browser` feature is in the default set, so
the capability is compiled into default binaries and `[fetch.browser].policy`
defaults to `auto`; HTTP remains the hot path and rendering is escalation. A
system Chrome/Chromium executable is a runtime dependency and is never bundled.
Its absence does not block process startup, search, or HTTP-only fetch. Rendering
resolves two executables: a **render slot** that serves anonymous escalation and
explicit rendering (and accepts a headless-only `chrome-headless-shell`), and a
**headed slot** that serves `browser-login` and persistent profiles and requires
a headed-capable Chrome/Chromium.
An explicit `render = "browser"` or `browser_profile` request reports the stable
codes `browser_not_compiled_in` (feature absent), `browser_disabled`
(`enabled = false`), and `browser_unavailable` (no discovered executable)
instead of silently performing an HTTP fetch. For `browser_unavailable`, the
structured tool error carries the discovery or launch cause in its message. The
tool-level codes are the agent contract; the fetch-layer error variants of the
same names remain reserved for direct library use. `RenderPolicy::Auto` never
errors: when escalation was warranted but unavailable, the call returns the HTTP
document with the `browser_unavailable` structured warning and
`browser_escalated: false`; no warning is added when rendering is not warranted.
Escalation is triggered by wall-shaped `2xx` content or by a browser-gated status
(`429` or `5xx`); § Browser challenge completion states the status seam, the
return rule, and the retry interaction.

### No-Chrome seam audit

| Entry point | Outcome with no discovered browser |
|---|---|
| CLI `mcp serve` / Python import and client initialization | Startup and import do not require a usable browser and continue normally. |
| CLI `search` / MCP `web_search` | Search remains available through providers that do not need browser rendering; a missing browser does not disable search. |
| CLI `fetch` | HTTP-only fetch returns normally. `auto` returns the HTTP document with `browser_unavailable` when a wall warrants rendering; a configured explicit `browser` policy fails with `browser_unavailable` and the discovery reason. |
| MCP `web_fetch`, `batch_fetch`, unified `fetch` web items | `auto` keeps HTTP content and adds a `browser_unavailable` structured warning only when escalation is warranted. Explicit browser requests return a structured `browser_unavailable` error with the discovery or launch cause; disabled and uncompiled cases retain `browser_disabled` and `browser_not_compiled_in`. |
| MCP `provider_status` | `browser_capabilities` retains its existing fields and reports `usable: false` with a discovery reason. |
| CLI `doctor` | Does not probe Chrome; ordinary diagnostics remain available. |
| CLI `browser_login` | Refuses with `browser_unavailable` naming the headed requirement and creates no profile. |
| CLI `browser_profiles` | List/remove remain local profile-store operations. Inspect reports browser compatibility only when a browser is discovered. |
| Python `AsyncEggsearch` | Delegates canonical calls through the native execution bridge; explicit browser failures raise `EggsearchError` with the same `code` and cause message. |

The CI `browser-absence` job configures a deterministic nonexistent executable, so its
contract tests do not depend on whether the hosted image happens to contain Chrome. A launch error
after successful discovery is reported as `browser_unavailable` for explicit rendering, or as the
original HTTP response plus a reasoned warning for `auto`. The browser launch retains `--no-sandbox`
for container runtimes; remaining launch diagnostics name the underlying failure and never trigger
an extra HTTP request.

| File | Responsibility |
|------|---------------|
| `mod.rs` | Module declarations + re-exports |
| `types.rs` | `BrowserConfig`, `RenderPolicy`, availability/discovery states, transport types, limits |
| `discover.rs` | `discover_browser_slots` — render-slot and headed-slot discovery |
| `lifecycle.rs` | `BrowserLifecycle` — process launch, restart budget, ephemeral cleanup |
| `navigate.rs` | `browser_fetch` / `browser_fetch_with_policy` + DOM→response conversion |
| `intercept.rs` | SSRF request interception (`is_request_allowed[_with_dns]`) |
| `classify.rs` | `classify_response` → `FetchDisposition` |
| `profiles.rs` | `ProfileManager` — persistent origin-scoped profiles |

### Discovery: two slots, explicit paths never fall back

`discover_browser_slots(render_configured, headed_configured)` returns a
`BrowserSlots { render, headed }`, each a `BrowserDiscoveryState`:

- **Render slot.** A non-empty `[fetch.browser].executable` is validated first;
  success → `Available(Configured)`, anything else → `ExplicitPathInvalid {
  path }` with no fallback. Otherwise it probes the headed candidates below and
  then `chrome-headless-shell` candidates: `/usr/bin`, `/usr/local/bin`,
  `/opt/homebrew/bin`, `/opt/chrome-headless-shell`, the Chrome for Testing
  archive layout `/opt/chrome-headless-shell-linux64`, the `PATH` name, and
  the versioned cache layouts below.
- **Headed slot.** A non-empty `[fetch.browser].headed_executable` is validated
  first; a valid binary that is headless-only → `NotHeadedCapable { path }`, and
  an invalid path → `ExplicitPathInvalid { path }`. Otherwise the render
  discovery is reused when it is headed-capable, and failing that the slot
  probes the headed candidates only.
- **Headed candidates.** Linux well-known paths, macOS bundles (`~` expanded),
  then `PATH` binaries named `google-chrome-stable`, `google-chrome`,
  `chromium`, `chromium-browser`, `chrome`, then the versioned cache layouts.
- **Versioned cache layouts.** `~/.cache/ms-playwright/chromium-*/chrome-linux64/chrome`
  and `~/.cache/puppeteer/chrome/linux-*/chrome-linux64/chrome` for full
  Chrome, `~/.cache/ms-playwright/chromium_headless_shell-*/chrome-headless-shell-linux64/chrome-headless-shell`
  for the shell, and the Chrome for Testing archive layout
  `/opt/chrome-linux64/chrome`. These are appended to the end of each family,
  so every pre-existing candidate keeps its position and the ADR-0030 order
  (full Chrome/Chromium ahead of `chrome-headless-shell` for the render slot)
  is unchanged.
- Every candidate must exist, be a file, and survive a 5 s `--version` probe.
  Nothing found → `NotFound`. A probe that could not run is **not** an absent
  browser: it is `ProbeFailed { path, reason }`, and the discovery reason says
  so instead of telling the operator to install a browser they already have.
  The exact candidate order and the two escape hatches are documented in
  [Configuration](../docs/config.md#executable-discovery-and-override).

### Version probe and browser family

- The `--version` probe is bounded by `VERSION_PROBE_TIMEOUT` (5 s) and the
  8 KiB stdout / 1 KiB stderr capture caps. It runs on the no-session bounded
  runner, so it does not fork the parent address space and does not create a
  process group; the browser launch keeps `configure_new_session` and its
  process-group kill.
- A failed spawn is retried: `VERSION_PROBE_SPAWN_ATTEMPTS` (3) attempts
  with `VERSION_PROBE_SPAWN_RETRY_DELAY` (75 ms) between them, because a spawn
  can fail transiently when the host is out of memory. The added latency is
  bounded by two delays; the per-attempt bound stays `VERSION_PROBE_TIMEOUT`.
- A probe failure is named: the spawn failure, the timeout, the capture-cap
  breach, the non-zero exit, and the empty output each produce their own
  reason, and the discovery state is `ProbeFailed`, never `NotFound`. The
  spawn failure carries the operating-system error text, so the operator sees
  why the executable could not be started.
- The family is classified from the **canonicalised** target of the candidate,
  with the candidate's own file name as the fallback. A `chromium`-named
  symlink to `chrome-headless-shell` is therefore classified
  `BrowserFamily::HeadlessShell` and is never offered to the headed slot. The
  reported and launched path stays the candidate the operator would recognise.
  The product string cannot arbitrate the family: a headless shell and a full
  Chrome for Testing build both report `Google Chrome for Testing`.

### Browser availability outranks profile-lock contention

A profile-scoped request consults the browser slot before the profile lock, so
a host with no headed-capable browser refuses the request with the browser
reason rather than the lock reason. The precedence is deliberate: a profile
request cannot be served without a browser, whatever the state of the profile.
With a browser present, a held profile lock refuses the request with the lock
contention reason instead. Both branches are asserted.

### Lifecycle: ephemeral vs persistent

- **Anonymous ephemeral** (`BrowserLifecycle::new`): incognito launch with a
  fresh `ctx-<nanos^pid^counter>` user-data dir (0700); `close`/drop removes
  the directory. Each navigation additionally mints and disposes an isolated
  browser context.
- **Profile-scoped persistent** (`for_persistent_profile`): launches against
  an existing profile `chrome-data` directory (must be a directory or launch
  fails); no per-navigation context isolation, no directory cleanup on close.
- Hardening flags are fixed: `--no-sandbox`, `--disable-default-args`, media
  autoplay gated by `block_media`, plus background-networking/sync/extension
  suppressions. `--headless=new` is passed only when the executable is
  headed-capable; a headless-only build is launched without it. A
  `[fetch.browser].js_heap_mb` value adds
  `--js-flags=--max-old-space-size=<N>`.
- A persistent-profile launch requires a headed-capable executable. Discovery
  is the primary guard, and `BrowserLifecycle` refuses the launch with a named
  error if a headless-only discovery reaches it.
- A planned `Idle`/`SessionCap` teardown resets its planned restart state, while
  `ensure_browser`'s failed-launch restart limit is preserved; it is safe under
  concurrent cold starts. `BrowserConfig` clamps timeouts (`startup` 10 s / max 60 s,
  `navigation` 20 s / max 120 s, `post_load` 1.5 s / max 30 s, `verification`
  10 s / max 60 s), `max_requests` (100 / 1000), `max_dom_bytes` (4 M / 50 M),
  and global/per-origin concurrency (1 / 4). `idle_timeout_ms` has a 90 s default
  and a hard 5 s floor enforced by configuration validation, not by clamping.
- **Shared bounded lifecycle**: one `BrowserLifecycle` per process, not one per
  call. `begin_render` takes the read side of the render gate and counts the
  overall render attempt. Only after `ensure_browser` succeeds is the attempt
  counted against that browser session; therefore the cold-starting render is
  request one, while a failed launch consumes no session capacity. `finish_render`
  drops the gate, touches activity, and — once
  `requests_this_session` reaches `max_requests` — takes the write side and
  closes the session for `SessionCap`, so the next render relaunches. Planned
  `Idle`/`SessionCap` teardown resets planned restart state while failed-launch
  retry limits stay in force. An idle
  timer closes the browser and cancels its handler after
  `[fetch.browser].idle_timeout_ms` with no render in flight, which returns the
  process to its HTTP-only memory baseline instead of holding a browser for the
  process lifetime. Teardown is safe against a concurrent render and never
  disables the lifecycle.
- **Observable counters**: `BrowserLifecycleStatus` reports `resident`,
  `session_launches`, `renders`, `idle_teardowns`, `session_cap_teardowns`, and
  `blocked_subresources` (`images`, `media`, `fonts`, `total`) as
  `provider_status.browser_capabilities.lifecycle`; the object is `null` when
  the feature is not compiled or `[fetch.browser].enabled = false`. The brief and
  compact projections omit `lifecycle` and reduce each slot to its executable path
  plus a headless-only flag, to stay inside the payload budget.

### Navigation with per-request SSRF

`browser_fetch_with_policy` rejects `RenderPolicy::HttpOnly`, validates the
initial URL with `is_request_allowed_with_dns`, then:

1. Installs a CDP `Fetch.requestPaused` interceptor that re-validates **every**
   request with a fresh DNS check (navigation, redirects, subresources) without
   caching hostname decisions — Chromium resolves DNS and
   follows redirects internally, so initial-URL validation alone would leave
   rebinding escapes. Under `resource_policy = "text_only"` an image, media, or
   font request is failed with `BlockedByClient` **before** the SSRF check, so a
   blocked type never triggers a DNS lookup; the decision can only deny.
2. Captures only the main frame's `Document` response status/content-type
   (iframe `Document` events are ignored), then `goto` +
   `wait_for_navigation` under `navigation_timeout_ms`, sleeps
   `post_load_wait_ms`, and re-checks the post-redirect final URL before
   reading content.
3. `classify_response` maps status/title/text-length/body-snippet to
   `UsefulContent`, `JavascriptShell`, `NonInteractiveVerification`,
   `InteractiveChallenge`, and HTTP error dispositions. A wall marker outranks
   the document status, because an interstitial is commonly served with a
   non-success status (Brave answers 429 with its proof-of-work page); after
   client-side rendering the DOM is authoritative, so `202`/`429` carrying a real
   page and no wall marker is `UsefulContent`, while `403`, `404`, and other
   `5xx` keep their meaning. Interactive challenges error immediately, and their
   markers are specific (`cf-turnstile`, `g-recaptcha`, `h-captcha`,
   `challenge-platform`), so a page that merely offers a traditional CAPTCHA
   beside its scripted challenge is not refused. A script-driven wall polls the
   live classification every 500 ms, clicks the page's own `Verify` control at
   most once, and is returned marked when it does not resolve; see
   § Browser challenge completion.
4. DOM length is checked before and after `page.content()` against
   `max_dom_bytes`; the DOM converts through `browser_result_to_response` — the
   same render + detect + link + sanitize pipeline as HTTP, tagged
   `transport: "browser"`.

`intercept.rs` policy is fail-closed public-only: scheme allowlist, no
credentials, private-hostname/IP literal rejection (including IPv4-mapped and
IPv4-compatible IPv6 via the shared `limits::classify_ip`), and a 3 s DNS
resolution check rejecting private resolutions. It does not take
`allow_localhost` / `allow_private_network` overrides.

### Resource posture

`[fetch.browser].resource_policy` is `full` (default) or `text_only`.
`text_only` blocks images, media, and fonts for anonymous renders only; the
main `Document`, stylesheets, scripts, `XHR`, `Fetch`, `EventSource`,
`WebSocket`, and `Preflight` requests are never blocked, because layout,
challenge detection, and the `Verify` click path depend on them. A
profile-scoped render is forced to `full`, because a profile session exists to
reproduce a state. The shipped default stays `full` until a corpus text
comparison and a measured delta support a flip; blocked requests are counted per
type and published under `provider_status.browser_capabilities.lifecycle`.

Measured 2026-12-02 through `scripts/browser_memory_probe.py`: `text_only`
denied 0 images on `example.com`, 19 images on the Chromium article, and 9 fonts
plus 1 image on `react.dev/learn`, while median peak tree RSS moved −1.0 %, +4.7 %,
and +1.2 % and the resident tail moved within ±2.3 MB. Those deltas sit inside the
run-to-run spread of one configuration, so no memory reduction is attributable to
filtering on this fixture set and the default stays `full`. Text projections were
identical across policy pairs measured in the same backend window; the 13-character
spread on `react.dev/learn` appears between backends and between runs of the same
backend, and predates filtering. The switch ships for operators who want those
subrequests denied, not as a memory default.

### Browser identity

The launched browser presents the identity of the Chrome build it actually is. Chromium's headless
mode announces itself with a `HeadlessChrome/` token that origins gate on: Yahoo answers that user
agent with HTTP 500 and a zero-byte body, and the same Chrome with an ordinary identity with its
results page. `lifecycle.rs` therefore passes `--user-agent` built from the discovered major
version and the host platform, so the version in the header is the version running. This is
ADR-0019 §5's browser-like identity, never a third party's. An unparseable discovered version leaves
the flag off rather than claiming a build that was not detected.

Flags reach Chromium as `(key, value)` pairs. chromiumoxide renders the pair itself, so a literal
`"--key=value"` argument becomes `----key=value` and is silently ignored by Chrome; every flag
with a value, including `--user-agent` and `--user-data-dir`, is passed as a pair for that reason.
The same lifecycle also serves provider result pages; see `architecture/engines.md`
§ Browser-rendered access.

### Viewport screenshot capture

`include_screenshot = true` on `web_fetch` or a `batch_fetch` web item forces
`RenderPolicy::Browser`, even when the configured policy is `http_only`; an
explicit per-call `render = "http_only"` is a pre-I/O conflict. Capture runs
after normal DOM extraction and before the page closes, using the existing
1280×720 viewport and its own positive timeout rather than the consumed
navigation budget. It requests PNG with no full-page extension, scrolling, input,
or other interaction. The PNG signature, IHDR dimensions, and encoded size are
checked before result assembly; width and height may not exceed 1280×720 and the
PNG may not exceed 4 MiB. Capture failures are explicit errors, not text-only
successes. Recognized PDF main responses skip capture and add a warning; repo
and local workspace targets never enter this browser path.

Screenshot requests bypass both cache reads and writes, regardless of the
requested cache policy. Image bytes travel outside `WebFetchResponse` and the
cache structures. The ordinary JSON response and its output schema are unchanged.

### Challenge pages on the HTTP path

Plain HTTP responses are classified before they are returned. `src/fetch/challenge.rs` recognises
Anubis (`anubis_challenge`, `anubis_version`, `anubis_base_prefix`, or the "could not load its
JavaScript" message), ALTCHA (`captcha-wrap` and the challenge phrase), generic interactive walls
(Turnstile, reCAPTCHA, hCaptcha markers), and verification interstitials. A detected page keeps its
bounded body, `status`, and `fetched: true` — it is not a transport failure — but the response sets
`manual_interaction_required: true` and carries one `fetch_challenge_page` structured warning naming
the family. Detection adds no request, retry, or delay, and ordinary pages, markdown bodies, and
PDFs are never marked. Under `render: "auto"` the same classification is an escalation trigger, so
a detected Anubis or ALTCHA wall is rendered by the browser when one is available instead of being
returned as a stub; `render: "http_only"` keeps the marked body. Remote repo-item results always serialize `manual_interaction_required`; when a
challenge page is returned, `fetch_challenge_page` is surfaced through
`structured_warnings`. The workspace path always sets the flag to false.

Challenge labeling in `src/fetch/challenge.rs` follows `CHALLENGE_TEXT_FLOOR` (200 non-whitespace readable characters). A recognized interactive instruction in the readable extraction or an Anubis/ALTCHA proof-of-work container in the body markup is sufficient; otherwise a recognized title or markup marker counts only below that floor. A substantial extraction remains a document despite markup-only CAPTCHA widgets, Cloudflare `challenge-platform` scripts, or prose markers.

`classify_interstitial` in `src/fetch/classify.rs` emits `fetch_interstitial_page` only for successful 2xx HTML responses: no readable extracted text is an empty shell, and a `CONSENT_GATE_MARKERS` instruction in fewer than 400 readable characters is a consent gate. The warning names the kind: `interstitial page detected (consent gate): the response is a consent gate, not the requested document` or `interstitial page detected (empty shell): the response carried no readable document text`; its recommended action is `The response is a gate or shell, not the document; do not treat it as page content.` The fetch client checks challenge detection first, so a challenge is never also reported as an interstitial. A challenge page or consent-gate interstitial is not inserted into the fetch cache and reports `cache_status: not_cacheable`, because a cached gate would hide the document and, on the URL-free derived key, share the gate across URLs; an empty-shell document keeps its cache entry and reprojects per URL.

When `[search.challenge].enabled` is true, a detected Anubis or ALTCHA page can be solved
and replayed once. `src/challenge_replay/` owns the shared fetch-path detect → solve → replay →
classify sequence, combining the bounded fetch client with the solvers in
`src/meta/challenge/anubis.rs` and `src/meta/challenge/altcha.rs`. `web_fetch`, `batch_fetch`, and unified `fetch` web items delegate through the
shared web-fetch handler; canonical `fetch` repo items and CLI `eggsearch fetch`
use the same orchestration. Each fetch-path solve
uses the ledger label `fetch` and is bounded by `max_attempts`, `timeout_ms`, and the remaining
call deadline. Challenge detection derives readable text from the extracted or raw document
before applying the 200-character floor, and every replay request (solved or cached) is bounded
by the remaining call deadline and issues no request after expiry, preserving the original
response. `max_difficulty` gates the Anubis family only; an ALTCHA solve publishes no
difficulty and is bounded by its PBKDF2 `cost`, the attempt ceiling, and the wall clock.

The solve replays the same request once with the cookie pairs the pass response issued, joined with
`; `. The pair set is opaque — its names are whatever the deployment publishes (`spchal-auth`,
`techaro.lol-anubis-auth`, or a dynamic suffix), never a name the client formats — and is sent on
the first hop only, so a redirect cannot forward it to another origin. It is never written to
disk; a pair set a fetch issued is reused from the process-local origin-keyed cache described
below. An
ALTCHA solve replays with the `chllg` pass cookie its verification endpoint issued. A
successful replay returns the document with `manual_interaction_required: false` and no
`fetch_challenge_page` warning. Solving disabled, no parseable published challenge, a refusal at
any ceiling, an error, an exhausted deadline, or a replay that is itself a challenge all leave the
original response marking unchanged, with at most one solve and one replay per call. For web fetch
the solver keeps priority: under `render: "auto"` a solvable Anubis or ALTCHA wall is solved and
replayed before any browser escalation is considered, and the browser receives only what the solver
left unsolved. `batch_fetch` inherits solve behavior through the shared web-fetch handler.

### Refusal classification on the HTTP path

A refusal that arrives with a non-success status is classified from a bounded body prefix before
the error is built. `src/fetch/client.rs` reads at most `WALL_SNIFF_BYTES` (8192) of an HTML
body when the status is `202`, `403`, `405`, or `429`, and never for `402`, `404`, or any
other status. `src/fetch/challenge.rs` owns the classification: a body carrying a network-refusal
marker (`your network appears to be sending automated queries`, the marker M049 established for the
engine path) is a **block**, and a body carrying a challenge marker is a **challenge** whose family
is `interactive` or `verification`. Two response headers classify the response with no body marker
at all: `x-amzn-waf-action: challenge` (AWS WAF) and `cf-mitigated: challenge` (Cloudflare). The
header decides the family before the body does.

The error keeps the `HttpStatus` kind and the `http_status` wire code. An unclassified refusal is
byte-identical to before: `http_status: HTTP error: 403`. A classified one carries a detail naming
the family or the marker — `challenge page detected (verification) on HTTP 403` or `blocked by
your network appears to be sending automated queries on HTTP 403`. The sniffed prefix is untrusted
and never reaches the caller: it is not logged, not attached to the message, not cached, and not
serialized into diagnostics. Only the classification does.

The split between the two challenge families is what makes the correction useful. `challenge-platform`
and `cf-chl` name a script-completed shell that a browser clears by running JavaScript, so they
classify as `verification` and are eligible for the existing render-and-wait path. A widget marker
— `cf-turnstile`, `g-recaptcha`, `h-captcha`, `hcaptcha.com`, `recaptcha/api` — or the
`access denied`, `security check`, and `verify you are human` titles name an interactive wall
that needs a human, so they stay `interactive`. `src/fetch/challenge.rs` owns both marker tables
and `src/fetch/classify.rs` consumes them, so the two classifiers cannot disagree; a table test
asserts the agreement over every fixture either classifier uses.

Escalation follows the classification, not the status. Under `render: "auto"` a classified challenge
gates the browser exactly once, including a `403`; a classified block never does, for any status,
because a browser on the same egress receives the same refusal. `render: "http_only"` escalates
nothing. The `429`/`5xx` status gate is unchanged, and `is_browser_gated_status` still admits no
`403`.

### ALTCHA endpoint derivation

An ALTCHA wall publishes its proof-of-work material in the widget markup, so a general fetch has to
derive two things from the page itself: the challenge document, and the endpoint that verifies a
solution. `src/challenge_replay/altcha.rs` owns both. The rule is fixed and bounded, and every
refusal happens before a request is issued.

**Accepted publication.** The page must carry an `altcha-widget` element, the upstream web
component. Two attributes are read from it:

| Purpose | Accepted attributes |
|---|---|
| Challenge material | `challenge` (upstream v2+: inline JSON or a URL), `challengeurl` (upstream v1) |
| Verification endpoint | `verifyurl` (upstream v1), `data-verify-url` |

A `challenge` value that starts with `{` is the published challenge document itself, read inline
and bounded to 64 KiB. Any other `challenge` value, and any `challengeurl` value, is a published
challenge endpoint. A page that publishes neither carries no solvable challenge.

**Endpoint form.** A published endpoint is accepted only when every one of these holds:

1. The trimmed value is at most 256 characters.
2. It resolves — with `Url::join` against the challenge page's own URL, never by string
   concatenation — to an absolute URL.
3. The resolved scheme is the challenge page's own scheme, and that scheme is `http` or `https`.
   A scheme change fails closed.
4. The resolved URL carries no credentials, no query, and no fragment.
5. The resolved origin — host and effective port — is the challenge page's own origin. A
   cross-origin target fails closed, which is what stops a page from steering a solve at another
   site.
6. The resolved path matches the fixed allowed shape: one to four segments, each at most 32
   characters drawn from `[A-Za-z0-9._~-]`, whose last segment is exactly `challenge` for a
   challenge endpoint and exactly `verify` for a verification endpoint.

A challenge endpoint that passes is requested with `Accept: application/json` and a bounded body of
at most 64 KiB.

**Verification endpoint.** A published verification endpoint is used as published, under the same
six rules. When the page publishes none, the verification endpoint is derived from the published
challenge endpoint by replacing its final `challenge` segment with `verify`, keeping the origin
and the prefix; a page that publishes an inline challenge and no verification endpoint falls back
to the canonical `/captcha/verify` on its own origin. The request URL is rebuilt from the
resolved URL's own parsed components; no page text is spliced into a URL string.

**Refusals.** A cross-origin, scheme-changing, credentialed, query-bearing, unparseable, or
over-long endpoint, and an unsupported published algorithm, fail closed as `unsupported scheme`. A
published challenge document that does not parse into the documented parameter set fails closed as
`malformed parameters`. The published PBKDF2 `cost` is part of that parameter set: it is the work
factor of one counter iteration, so a cost above the solver's ceiling is refused rather than
started. Both are existing refusal keys; the vocabulary does not grow. Every refusal leaves the
original response exactly as it was.

### Fetch-side pass-cookie reuse

A pass cookie the fetch path is issued is reused for a later fetch to the same origin instead of
being solved again every time. The reuse window is the same rule the search side already uses, and
the reuse itself is bounded by the same origin rule the ALTCHA derivation uses.

**Owner.** `src/challenge_replay/cache.rs` owns the cache. It is process-local: a stored pair set
lives in memory for the life of the process and is never written to disk, never persisted to a
cache directory, and never serialized into a response, a diagnostic, or a fixture. The cache is the
only place a fetch-path pair set is retained, and only `src/challenge_replay/` may reach it.

**Origin key.** The key is the origin of the *request* URL: scheme, host, and effective port. It is
derived without following a redirect. An entry is stored and looked up only when the origin that
served the challenge page is that same origin. A fetch that crossed an origin — a redirect to
another host, another scheme, or another port — has no reusable key, because the issuing origin
cannot be established without following the redirect; such a fetch stores nothing and reuses
nothing. A cached pair set is therefore never replayed to an origin other than the one that issued
it, and the replay itself still travels on the first hop only.

**Reuse window.** The window is M014's rule, unchanged. `src/meta/challenge/cookie.rs` resolves the
lifetime the upstream published — `Max-Age` over `Expires`, `Expires` in the past never usable —
and clamps it to `[search.challenge].cookie_ttl_seconds`. `cookie_ttl_seconds = 0` stores
nothing; an unstated lifetime falls back to the ceiling; a malformed lifetime, a zero lifetime, or
an expiry at or before now stores nothing. The shipped default is unchanged.

**Sequence.** On a detected Anubis or ALTCHA page the shared module consults the cache before it
solves. A hit replays the request once with the stored pair set and performs no solve. A miss
solves as usual and, when the replay returns the document, stores the issued pair set under its
published lifetime. The one-solve-one-replay rule is unchanged: a fetch never solves and replays
twice, and it never uses a cached cookie to avoid a solve inside the same call.

**Stale pair set.** A stored pair set the upstream refuses is not a final outcome for the call that
found it. When the replay comes back as a challenge page, the entry is evicted and the same call
falls through to the ordinary solve path, inside the same budget. The rejected pair set is never
presented a second time, and the call still performs at most one solve and one replay: the replay
budget is spent on the fresh pair set, not on the refused one. ADR-0018 records that bound.

The eviction is unconditional and happens before the solve, so a refused pair set is never offered
to the upstream again, and the entry a fresh solve stores is the only entry the origin holds.

A refusal is a challenge page, and nothing else. A transport error, a timeout, and a non-2xx
status are not refusals: the stored pair set is kept, no solve is attempted, and the call leaves
the original response exactly as it was. A transient failure therefore never spends the call's
solve budget, and a usable pair set is never discarded because of one.

This bounds the degradation M033 removed. A stale pair set used to cost one degraded fetch: the
call returned the marked challenge page, the entry was evicted, and the *next* fetch solved. Now the
call that discovers the stale pair set solves it, so a caller never has to await a second fetch to
get a document. The cost is one extra upstream request in that call — the refused replay — which
the ordinary solve path would have spent on the challenge page anyway.

The budget is unchanged and still binds. The refused replay and the fresh solve share the call's
single solve: a refused pair set costs no solve attempt of its own, because no solve was performed
for it. A solve that then refuses, errors, exhausts the deadline, or replays into another challenge
page leaves the original response exactly as it was, and the origin is left with no entry. The
fresh pair set is stored under the same published-lifetime and ceiling rules as any other, so the
reuse window is never extended by the recovery.

**Bounds.** The cache holds at most 32 origins and at most 64 KiB of stored pair-set bytes. Both
bounds are explicit: an insertion that would exceed either bound evicts the entry closest to
expiry first, and an insertion larger than the byte ceiling on its own is not stored at all.

### Browser challenge completion

The browser is a completion mechanism for script-driven walls. It is neither a replacement for the
cheap solver nor a way to return a wall as a document. Three rules fix the order and the outcome.

**Order of mechanisms.** When a plain HTTP fetch returns a wall and `render: "auto"` is in effect,
the solver runs first. `src/challenge_replay/` decides whether the response is a solvable Anubis or
ALTCHA page, and a solve that returns the document ends the call before any browser work is
considered. Only a response that is still a wall — solving disabled, no parseable challenge, a
refusal at a ceiling, a failed replay, or a family the solver does not own — reaches the browser,
under the same `browser` feature, availability check, and remaining-deadline floor as any other
auto escalation. A call therefore performs at most one solve-and-replay and at most one escalation,
in that order, and a solvable puzzle never reaches Chrome. `render: "http_only"` keeps the marked
body and never escalates; an explicit `render: "browser"` stays a direct render with its existing
semantics.

**Thin-page signal.** Under `auto`, a page whose readable text is thin while its body is large is
reported rather than silently returned as a short document. The rule fires when the extracted text is
below `SCRIPT_GATED_TEXT_FLOOR` (200 characters), the raw body carries at least two `<script` tags, and
the body carries at least `SCRIPT_MOUNTED_BYTES_PER_TEXT_CHAR` (32) bytes per readable character; the
response then carries `render_suspected: retry with render: "browser"`. The predicate uses the
extracted text length and body it is given, and computes the case-insensitive script-marker count
from that body itself rather than reading a render-path count. It scans the supplied body and allocates
one ASCII-lowercased copy per call; the pre-M069 predicate also decoded the same body with the
heavier `to_lowercase()` and performed a second `<` scan, so describing this work is a documentation
correction, not a cost regression. No second parse or dependency is added, and there is no per-page
exception or domain rule. The signal never escalates on the caller's behalf: escalation stays a
separate decision, and the warning names the retry and stops there.

**Gated statuses.** `src/fetch/client.rs` rejects any status outside `200..300` with
`FetchError::HttpStatus` before a response exists to classify, so the wall-shaped trigger above
cannot fire for the class these origins actually serve: Brave answers `429` with its proof-of-work
page, and Yahoo answers `500` with an empty body. Under `render: "auto"` the tool escalates at that
error seam instead: once per call, before any origin failure is recorded, when
`fetch::challenge::is_browser_gated_status` holds (`429`, `500..=599`), a browser is available, and
at least 2 s of the call budget remain. Search escalation calls the same predicate through
`meta::engines::render::is_browser_gated`, so the two surfaces cannot disagree about the class;
`401`, `402`, `403`, and `404` never match it.

A rendered document replaces the error only when `rendered_result_serves` accepts it: the render
ended on `200..400`, or it completed a recognised wall. A `5xx` page the browser merely
re-rendered is still the origin's outage, so the original `http_status` error is returned with the
attempted escalation named in its message. Under `auto`, a gated status leaves the retry loop to
the escalation, because an automated retry meets the same wall; `http_only` keeps its retry
behaviour unchanged. An origin the browser served is recorded as a success, never as an HTTP
failure, and `browser_completions` increments only when the render completed a wall.

**Completion rule.** After the page loads and `post_load_wait_ms` elapses, the render classifies the
live page with `classify_response` over the current status, content type, title,
`document.body.innerText` length, and bounded body. A page classified `JavascriptShell` or
`NonInteractiveVerification`, or one `src/fetch/challenge.rs` recognises as a challenge family, is
treated as a script-driven wall: the render polls the same live state every 500 ms until the page
stops being one of those two dispositions, bounded by `verification_wait_ms` and the call deadline.
A wall that gates its challenge script behind a button the page renders (`Verify`) is clicked once
per render inside that wait: the click starts the page's own script, so it is the same act as
letting it run rather than a human judgement, and the label set is limited to scripted-verification
wording (`verify`, `start verification`, `verify now`, `continue verification`). A wall whose
only control is an interactive CAPTCHA never matches that set and stays an error.
Completion is decided by that classification, never by the title, so a page that clears without
changing its title is no longer treated as unresolved and a legitimate page whose title happens to
carry a verification phrase is no longer treated as a wall. `InteractiveChallenge` remains an
immediate `manual_interaction_required` error and is never polled.

**Completed or marked.** A wall that resolves inside the wait returns the document. A wall that does
not resolve is returned, not errored: the response carries the rendered body,
`manual_interaction_required: true`, and the existing `fetch_challenge_page` structured warning when
`src/fetch/challenge.rs` recognises the family. A page that was never a wall keeps today's response
and `manual_interaction_required: false`, so a legitimate document is never reported as a
challenge. A wall completed by the browser is counted once in
`provider_status.challenge_solver.providers.fetch.browser_completions`; the counter is a count only
and carries no cookie, nonce, challenge id, pass token, or profile path.

A wall whose own failure page presents ordinary content is indistinguishable from a document once
rendered, so it is returned as one. That case is recorded as residual risk in the milestone closure
rather than guessed at from a title or a status code.

### Profiles: opaque IDs, origin-scoped logins

`ProfileManager` owns persistent logins under a 0700 root with per-profile
`chrome-data`, atomic `profile.toml` writes, persistent std advisory file locks
(`ProfileBusy`), symlink and path-escape rejection, an `allowed_profiles` allowlist, a
32-profile cap, and schema version 1 with browser-major compatibility checks.

- Display names are 1–64 ASCII `[A-Za-z0-9_-]`; origins must be bare
  `http(s)://host:port` (no paths, credentials, localhost, or loopback).
- The on-disk directory and every cache scope use the **opaque** ID
  `prof_<16-hex-fnv(display, origin)>` — display names never appear in paths
  or `CacheScope::Profile`. `resolve_for_origin` additionally binds each use to
  the profile's registered origin.

---

## 10. Span and Focus Projection

### `span.rs`: symbol-aware block expansion for repo items

`select_span(lines, language, symbol, symbol_kind, match_text, explicit range,
expand_to_block, max_block_lines)` is deterministic and lexical — regex
definition matchers per language family (Rust, Python, JS/TS, Go, generic
brace-class for the rest), case-sensitive, with `Exact` / `Strong` / `Weak`
confidence and human-readable `reasons`:

- Explicit range without expansion → `ExplicitRange` verbatim; a start-only
  range runs to EOF and an end-only range starts at line 1.
- Explicit range with expansion → midpoint expanded to the enclosing block.
- Symbol hit → enclosing block (`SymbolDefinition`, or `SymbolReference` when
  the kind is unknown), including Rust attributes/doc-comments and Python
  decorators/comments above the definition.
- `match_text` → first case-insensitive hit plus a bounded context window
  (capped at 20 lines of context).
- Nothing provided → `WholeFileBounded`; provided-but-unfound → `None` (no
  match), never a silent whole-file fallback.

In `compact` and `brief`, a whole-file repository item carries `text` and omits
the duplicate `lines` array; `lines` stays for a span, symbol, or explicit line
range.

Expansion is structural: brace counting (Rust/Go/C-family/JS-with-braces),
indentation (Python), statement boundaries (braceless JS arrows), Markdown
heading sections, TOML tables, YAML key subtrees. Results clamp to
`max_block_lines` with `truncated_by_max_block_lines` recorded.

### Focus: deterministic lexical projection (`core/focus.rs` + `core/fetch_policy.rs` + `core/fetch_locator.rs`)

`select_focus_chunks` ranks the already-extracted `FetchDocument` chunks
against a caller `focus` query with dependency-free lexical scoring
(normalized token overlap, exact-phrase boost, heading-path overlap,
case-sensitive code-symbol boost, document-order tie-break), expands picks to
scoring neighbors within the chunk cap, and enforces chunk/character budgets in
document order. No embeddings, no model calls, no extra URL traversal. The
`FocusedFetchSelection` (`chunks`, `truncated`, `total_chars`) is **additive**
on `WebFetchResponse` and per-item `batch_fetch` payloads.

- Shared validation/projection lives in `core/fetch_policy.rs`:
  `validate_focus_query` (non-empty, length-capped),
  `validate_focus_max_chunks` / `validate_focus_max_chars`,
  `validate_focus_for_extract_mode` (focus with `metadata_only` is rejected),
  `focus_max_*_or_default`, and `apply_focus_to_document` (requires a fetched
  document plus a query). Batch repo items without a document project over
  deterministic line-window text.
- Shared locator semantics live in `core/fetch_locator.rs` (`FetchLocator ::
  WebUrl | Repo | Local` plus path/host validation) so batch, repo, and
  suggested-fetch conversions agree without collapsing into one generic tool.
- Focus projection **never enters raw or derived cache keys**: identical URLs
  share cache entries regardless of focus query, and different focus windows
  re-project from the same stored document.

---

## 10. Deterministic Change Snapshots (`snapshot/`)

`[fetch.snapshots]` is disabled by default, and `compare = "none"` does not
open or write the store. For `compare = "line"`, the `snapshot/` helper persists
normalized extracted content in the bounded SQLite store. Identity includes the
cache scope (anonymous or opaque profile ID), normalized URL, extraction mode,
selector-scoping fingerprint, representation class, and optional caller key;
one caller label never crosses URLs or profiles.

The snapshot source is Tier-1-sanitized document content: `FetchDocument.blocks`
projected with `project_document_text` under the raw text cap, or — for a container
document, which populates `parts` and leaves `blocks` empty — the part texts joined
with a blank line by `project_parts_text`. A container document that projected an
empty block list stored an empty baseline and compared as `same` for every change,
so the parts path is required. Truncated documents, blocks, or projections are
refused with `snapshot_content_limit_exceeded`; `response.text` is used only when a
document carries neither blocks nor parts, and a document with no comparable text
reports `snapshot_content_unavailable` instead of storing an empty baseline. The path
deliberately avoids `raw_text`,
which is derived from decoded transport bytes and may contain HTML. Browser
rendered responses are excluded. HTTP 404/410 is observed before ordinary
fetch-error conversion and reports `removed` without deleting the prior entry.

SHA-256 over normalized text decides equality; `similar` Patience diff produces
three context lines with stable ordering and no clock-based budget. Stored
content is capped at 1 MiB and 4,096 lines; diff work is capped at 20,000
combined lines / 4,000,000 cells, with caller caps of 100 hunks and 32,768 diff
characters. SQLite schema refusal, corruption, write/prune failures, and a
disabled store degrade to warnings rather than failing a successful fetch. The
`change` field is retained by brief response projection.

## 11. Errors (`types.rs`) and Safety Invariants

`FetchError` (33 variants) with a payload-free `FetchErrorKind` mirror and
`error_code()` strings for MCP mapping: URL/SSRF (5: `InvalidUrl`,
`UnsupportedScheme`, `PrivateNetworkBlocked`, `UrlTooLong`,
`EmbeddedCredentialsBlocked`), redirects (3: `RedirectLimitExceeded`,
`RedirectTargetBlocked`, `InvalidRedirectLocation`), transport (6: `Timeout`,
`HttpStatus`, `NetworkError`, `ContentTooLarge`, `UnsupportedContentType`,
`ExtractError`), PDF (10 variants), browser (8 variants), and `Unknown` —
5 + 3 + 6 + 10 + 8 + 1 = 33. `pdf_decompression_bound_exceeded` is additive;
`pdf_parse_error` and every other PDF or fetch string keep their meaning.

For `repo_map`, successful native tree retrieval returns the normal map. If native retrieval fails but fallback search returns content, the response keeps `mode: "fallback_search"` and adds the cause as a warning. If fallback search has no content, it returns `upstream_failed` with the cause. Missing repositories use `repository_not_found: repository {owner}/{repo} was not found on {host}` without host-selection guidance. Other causes use `forge tree adapter failed: {cause}`; when the host was inferred, the message appends `; host was not supplied, so github was tried; pass host for gitlab, codeberg, gitea, or forgejo`.

Invariants that hold across the subsystem:

- SSRF first: validation blocks localhost/private IPs and credentials before
  any socket, on the initial URL and every redirect, browser navigation,
  subresource, and final URL.
- Bounded I/O: streamed bodies cap at `max_bytes` with UTF-8-safe truncation
  (`append_bounded`); git work uses `run_bounded_command()` with process-group
  kill. The crate's other outbound bodies stay bounded outside this module —
  engine responses through `read_bounded_body()`, forge responses through
  `read_with_budget()` under `ForgeReadBudget`; no bare `.text()` / `.bytes()`
  / `.json()`.
- No direct reqwest: every outbound HTTP request is an `eggfetch_core::Client`
  built here, so eggfetch keeps owning pooling, TLS/SNI, decompression,
  redirects, and deadlines. Enforced by the
  `no_direct_reqwest_in_production_source` static guard.
- PDF inflation is bounded before parse: `scan_stream_budget` measures stream
  expansion against `[fetch].pdf_max_decompressed_bytes`, and non-test
  `src/fetch/pdf.rs` contains no `decompressed_content` or `.decompress(` call
  (enforced by the `pdf_inflation_enters_only_through_the_bounded_scanner`
  static guard).
- All untrusted text passes `sanitize_field()`; stable IDs stay content-derived
  FNV-1a (`fetch_id`, `doc_id`); `CacheScope::Profile` uses opaque IDs; invalid
  explicit browser paths are `ExplicitPathInvalid` with no fallback.

---

- [Overview](overview.md) | [Core](core.md) | [Metasearch](meta.md) |
  [Engines](engines.md) | [MCP](mcp.md) | [Commands](commands.md) |
  [Config](config.md) | [Evidence & Workflow](evidence-workflow.md) |
  [Hardening](hardening.md) | [Testing](testing.md) | [Build](build.md) |
  [Maintenance](maintenance.md)
