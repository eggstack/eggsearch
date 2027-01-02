# M074 — A Cache Hit Still Returns Miss-URL Links, Rendered Link Targets, and URL-Derived Classification

Status: closed
Date: 2026-12-15
Owner: `fetch` derived-cache projection, link extraction, block rendering, and URL-derived document metadata
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `ec59899` on `release/v0.4.5` (`eggsearch 0.4.5`), dirty working tree carrying the 15 uncommitted M005 files plus the delivered M062-M073 changes
Predecessor (closed, not reopened): M070 (`plans/closure/mcp-tool-surface/070-status.md`), cache-hit projection completeness for non-HTML and document identity; M062 (`plans/closure/mcp-tool-surface/062-status.md`), cache-hit fetch title and description provenance. This plan preserves M070's neutral content storage, renderer-version discipline, and miss-equivalent framing and identity while closing the URL-derived outputs M070 continued to store from the miss.
Registered by: the 2026-12-15 post-closure review of M070-M073 on the working tree at `ec59899`; findings and retained probe evidence are recorded below and in `~/eggsearch-evidence/2026-12-15/review/`.

Why ready and not proposed: the leak is reproducible with loopback probes for HTML links, Markdown-mode inline links, and URL-derived metadata/classification, and the miss path already defines the correct URL-dependent behavior for every affected field. The fix keeps the derived cache and its neutral-storage model; no product policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M074.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: untrusted content keeps its provenance and URL, and optimization is optimization-with-equivalence.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a response field names the document, URL, and classification it qualifies; cached derived content is not a new source.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. `DerivedCacheKey` excludes the request and final URLs, so one derived entry serves distinct URLs with identical bytes and extraction settings. M070 neutralized title, description, text, container parts, and document identity, but the entry still stores miss-URL-resolved `links`, miss-URL-resolved Markdown inline link targets inside rendered blocks, and URL-derived metadata and classification. A hit for another URL therefore returns link destinations, rendered text, or document metadata that describe the miss URL rather than the hit URL.

## Current implementation evidence at `ec59899` plus M062-M073

### A1 — links are stored and returned as miss-URL-resolved values

- `src/mcp/tools/common/cache_projection.rs:224` stores `links: response.links.clone()` in the derived entry, with `links_seen`, `links_truncated`, and the stored document's `link_truncated`. `src/mcp/tools/common/cache_projection.rs:140` returns `document.links.clone()` unchanged in `cached_document_response`.
- `src/fetch/extract.rs:382-390` and `:451-459` resolve every href against `base_url` and compute `same_domain` and `link_kind` relative to the page URL. `src/fetch/client.rs:1421`, `:1469`, and `:1505` call HTML or Markdown extraction with the miss `final_url`; `src/fetch/browser/navigate.rs:754` does the same for browser bodies. `same_domain`, `link_kind` (`SamePageAnchor`, `SameDomain`, `External`, and host-sensitive kinds), and over-long-URL filtering depend on the miss base URL.
- The derived key is URL-free, so identical bytes served at two URLs share one entry; the retained loopback probe `~/eggsearch-evidence/2026-12-15/review-link-leak/` served identical HTML and Markdown at ports 41990 and 41991 with a relative link `/relative-target`. `html_hit_a` and `md_hit_a` (final URLs on 41990) returned `http://127.0.0.1:41991/relative-target`, while the same-URL misses returned 41990.

### A2 — Markdown-mode rendered blocks embed miss-URL link targets in hit text

- `src/fetch/render/blocks.rs:712` resolves each anchor through `resolve_url(href, base_url)` and emits `[text](resolved_url)` into the rendered block text when Markdown rendering is active (`src/fetch/render/blocks.rs:974`). `src/fetch/client.rs:1457` and `:1654` plus `src/fetch/browser/navigate.rs:743` pass the miss `final_url` to rendering.
- `project_cached_response` reuses the stored `document.blocks` and projects legacy text from them (`src/mcp/tools/common/cache_projection.rs:1-90`), so a cross-URL hit's top-level `text`, `document.blocks[].text`, and `document.chunks[].text` carry the miss URL's resolved target.
- The retained probe `~/eggsearch-evidence/2026-12-15/review-derived-fields/out-markdown/` used `extract_mode: markdown` with identical HTML at ports 42020 and 42021. `md_hit_a` (final 42020) returned text, blocks, and chunks containing `http://127.0.0.1:42021/relative-target`; its same-URL miss returned 42020.

### A3 — URL-derived metadata and classification are stored from the miss

- `src/fetch/client.rs:1608` calls `detect::classify(content_type, final_url, body)`, whose priority is content type, then URL extension, then byte heuristics. `src/fetch/client.rs:1629` derives `metadata.source_extension` from the final URL path, and `:800` calls `detect_document_format(content_type, final_url)` with a URL-extension fallback for containers. `src/fetch/client.rs:1793` stores `document.link_truncated` from the miss link result; `navigate.rs:846,852,853` stores browser link truncation and detection metadata.
- `cached_document_response` refreshes only `metadata.content_length` and `metadata.redirects_followed` from the hit raw entry; it returns the stored `source_extension`, `detected_language`, `kind`, `format`, render/text formats, blocks, chunks, and header-derived metadata (`charset`, `markdown_tokens`, `original_tokens`) unchanged.
- The retained probe `~/eggsearch-evidence/2026-12-15/review-derived-fields/` served identical HTML at `127.0.0.1:42010/page.html` and `127.0.0.1:42011/page.rs`: `html_hit_a` (final 42010 `page.html`) returned `source_extension: "rs"`, `detected_language: "rust"`, and a 42011 link from miss B, while miss A had `html`/`html`. Identical plain text at `notes.txt` and `notes.md` showed `text_hit_a` returning `kind: markdown`, `source_extension: "md"`, and `detected_language: "markdown"` from miss B; fresh miss A was `plain_text`, `txt`, and `null`.

### A4 — why M070 and M062 verification did not catch it

- The `derived_cache_projection` fixtures in `tests/mcp_tools.rs:2700-3270` contain no anchors and never enable `include_links` or `extract_mode: markdown`; links are empty and plain-text rendering omits resolved link targets. The probe URLs in `m070` used matching path/extension shapes (`/links.html`, `/doc.md`, `/data.csv`, `/empty`) across ports, so `source_extension`, `detected_language`, and document classification matched by construction.
- M070 acceptance criterion 1 enumerated title, description, text, part title/text frames, `doc_id`, and `chunk_id`; `other_url_appears` checks did not inspect `links`, Markdown-rendered link targets, or URL-derived metadata/classification. The M070 closure's known-limitation sentence says it does not re-extract different semantics from identical bytes, but did not name these URL-resolved response fields; returning another URL's resolved link or metadata is a wrong-URL response field, not an admitted equivalence choice.
- No parser test pinned base-URL-dependent `same_domain`, `link_kind`, URL-length filtering, or `MAX_LINKS` truncation under a shared derived entry, and no test pinned URL-extension classification divergence at a cache hit.

## Objective

1. Make every derived hit equal to a fresh miss for the hit's `final_url` across every URL-dependent response field: top-level `links`, `links_seen`, `links_truncated`, `document.link_truncated`, HTML Markdown-mode inline link targets in `text`/`blocks`/`chunks`, and URL-derived document metadata and classification (`source_extension`, `detected_language`, `kind`, `format`, render/text formats, and header-derived metadata).
2. Store URL-neutral link and rendering inputs or recompute the URL-dependent portion from the hit raw entry using shared helpers; never return miss-resolved link targets or miss-derived classification for another URL. Fresh-miss output for a given URL must stay unchanged.
3. If a fresh miss's extraction shape depends on URL classification (for example `text/plain` at `.txt` versus `.md`, or container-format extension fallback), do not serve a stale entry from a different classification. Either add the minimal URL-derived classification descriptor to the extraction key without putting the full URL in the key, or bypass/re-derive on mismatch; measure and record any reduction in cross-URL sharing.
4. Bump `renderer_version` from 10 to 11 because the stored derived shape and semantics change; version-10 entries must not be reused, and derived-entry memory accounting must include any new neutral fields.
5. Update `architecture/fetch.md` to state the neutral link/render inputs, hit-time URL-dependent recomputation, classification handling, and version 11; reconcile the M070 closure record under the M008/M022/M047 precedent without reopening M070.

## Non-goals

- Do not add tools, aliases, arguments, presets, providers, config keys, or `WarningCode` values; `tools/list` must stay byte-identical and advertised descriptions must not be re-pinned.
- Do not change fresh-miss link extraction rules, `LinkKind` classification, Markdown rendering format, budgets, focus projection, selector scoping, trust markers, sanitization policy, or FNV-1a identity semantics.
- Do not put the full requested or final URL in the derived key merely to hide URL-resolved output; do not create unbounded per-URL derived entries. Use a minimal classification descriptor or bounded recomputation only where a fresh miss's shape differs.
- Do not reopen M062 or M070; do not change M071, M072, or M073 scope.
- Do not change PDF/browser/container extraction behavior that is already URL-independent except where the shared URL-dependent helper requires a measured, recorded parity fix.

## Invariants that cannot regress

- For two URLs with identical bytes and extraction settings that share one derived entry, each hit response equals a fresh miss for its own `final_url` after normalizing cache-status fields, across title, description, text, blocks, chunks, links, document parts, metadata, kind/formats, truncation flags, trust markers, `doc_id`, and `chunk_id`.
- No miss URL, port, or path appears in hit `text`, `blocks[].text`, `chunks[].text`, `links[].url`, `metadata`, frames, `doc_id`, or `chunk_id`.
- With `include_links: true`, relative links resolve against the hit `final_url`, `same_domain` and `link_kind` match a fresh miss, and `links_seen`, `links_truncated`, and `document.link_truncated` match including the `MAX_LINKS` cap and over-long URL filter. With `include_links: false`, links remain empty with the same status as a fresh miss.
- `extract_mode: markdown` relative anchors render `[text](hit-resolved-target)` in text, blocks, and chunks; chunk count, boundaries, order, and document/chunk IDs stay consistent with the fresh miss and M070 identity semantics.
- URL-derived metadata and classification match the hit URL and raw entry; a classification mismatch never serves a document kind or render shape produced for a different URL.
- `renderer_version` is 11 and version-10 entries are invalidated; `sanitize_output` true and false, windows, focus, and trust markers remain correct; the advertised surface is byte-identical.

## Expected production changes

- `src/fetch/extract.rs`: factor link extraction into neutral raw acquisition and base-URL finalization for HTML and Markdown so hits can resolve/classify links for the hit URL with identical miss semantics; keep the public extraction output unchanged and add unit coverage for base-dependent `same_domain`, `link_kind`, URL-length filtering, and truncation.
- `src/fetch/render/blocks.rs`: provide shared URL-dependent inline link resolution for Markdown rendering, or a neutral block/link representation that can be re-rendered for the hit URL without changing miss output; cover relative anchors and Markdown links in plain and Markdown modes.
- `src/fetch/cache.rs`: store the neutral link/render inputs and any classification descriptor required to reproduce a fresh miss; bump `renderer_version` 10 to 11; extend `derived_entry_bytes` and version-invalidation tests.
- `src/mcp/tools/common/cache_projection.rs`: recompute `links`, `links_seen`, `links_truncated`, `document.link_truncated`, Markdown block/chunk/text inline link targets, and URL-derived metadata/classification from the hit raw entry and `final_url`; preserve window projection, focus, trust markers, and identity recomputation.
- `src/mcp/tools/web_fetch.rs`: supply the hit raw entry, selector/rendering context, and classification descriptor (if keyed) at every derived-hit call site; handle re-derivation when the hit classification differs from the stored extraction.
- `src/fetch/client.rs`, `src/fetch/browser/navigate.rs`, and `src/fetch/detect.rs`: populate neutral link/render inputs and URL-derived metadata inputs on misses through one shared classification/metadata helper; keep miss responses unchanged; ensure browser and container paths follow the same rule.
- Tests: `tests/mcp_tools.rs` shared-derived two-URL cases over HTML with blocks, Markdown extract mode, plain text, HTML empty blocks, container, PDF, and browser fixture; link resolution across ports/hosts/paths, host-sensitive `same_domain`/`link_kind`, `MAX_LINKS`/over-long filtering, URL-derived `source_extension`/`detected_language`, ambiguous content-type classification divergence (`notes.txt` versus `notes.md`), header-derived metadata differences, `sanitize_output` both ways, addressed `doc_id`/`chunk_id` parity, and renderer-version-10 non-reuse. `src/fetch/extract.rs`, `src/fetch/render/blocks.rs`, `src/fetch/cache/tests.rs`, and `cache_projection.rs` unit coverage for the neutral/finalization helpers and memory accounting.
- Docs and records: `architecture/fetch.md:283-315` and the link/render sections around `:519-531`; `docs/test-inventory.md` and `architecture/testing.md` when counts or coverage move; M070 closure reconciliation note; no advertised-schema byte change.

## Migration and compatibility

Cache format only. `renderer_version` moves from 10 to 11 and invalidates derived entries; they regenerate on the next fetch. Hit responses become miss-equivalent for the hit URL across links, Markdown inline targets, and URL-derived metadata/classification. Miss responses for a given URL keep their existing wire shape and values. If a minimal URL-derived classification descriptor is added to the extraction key, only entries whose fresh-miss classification differs stop sharing; the measured sharing effect is recorded in the closure. No new serialized fields, arguments, aliases, tools, presets, or `WarningCode` values.

## Ordered work packages

1. **WP1 — Regress.** Add failing two-URL shared-derived tests for relative links in HTML and Markdown modes, host/path-sensitive link classification, Markdown inline link targets in text/blocks/chunks, URL-derived `source_extension`/`detected_language`, and ambiguous content-type classification divergence; confirm the current hit returns miss-URL values.
2. **WP2 — Neutral links and rendering.** Factor shared extraction/finalization helpers, store neutral link/render inputs in the derived entry, and recompute links and Markdown inline targets for the hit URL, including counts, truncation flags, and `document.link_truncated`.
3. **WP3 — Metadata and classification.** Refresh URL-derived metadata from the hit raw entry and URL; handle classification divergence without serving a stale extraction shape, recording any sharing impact if a minimal descriptor enters the key.
4. **WP4 — Version and accounting.** Bump `renderer_version` 10 to 11, update derived-entry byte accounting, and prove version-10 entries are not reused.
5. **WP5 — Docs and record.** Update `architecture/fetch.md`, test inventory/testing coverage text, and the M070 closure record reconciliation without changing its `closed` status.
6. **WP6 — Mutation.** Restore stored miss links and miss-rendered Markdown blocks/metadata and observe the new tests fail; revert byte-identically and retain the log.
7. **WP7 — Verify and record.** Run focused suites and `make check`; write `plans/closure/mcp-tool-surface/074-status.md`; update the registry and addendum rows; retain evidence under `~/eggsearch-evidence/2026-12-15/m074/`.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tools
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib fetch::extract
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib fetch::render
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib fetch::cache
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib mcp::tools::common
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `architecture/fetch.md:283-315` (derived entry contents, URL-dependent hit recomputation, classification rule, version 11) and the link/Markdown rendering section at `:519-531`.
- `docs/test-inventory.md` and `architecture/testing.md` when test counts or coverage text move.
- Advertised-surface tests must confirm zero byte change (`full_preset_advertisement_is_byte_identical_to_the_pinned_surface`, `advertised_surface_figures_have_one_source_of_truth`).
- M070 closure record correction under the M008/M022/M047 precedent, without changing its `closed` status.

## Acceptance criteria

1. For two URLs sharing one derived entry with different ports/paths/extensions, every hit response equals a fresh miss for its own `final_url` after normalizing cache-status fields, including `text`, `document.blocks`, `document.chunks`, `links`, `document.metadata`, document kind/formats, truncation flags, trust markers, `doc_id`, and `chunk_id`; no miss URL, port, or path appears in any of those fields.
2. With `include_links: true`, relative links resolve to the hit origin/path and `same_domain`/`link_kind` match a fresh miss; `links_seen`, `links_truncated`, and `document.link_truncated` match including cap and over-long URL filtering; with `include_links: false`, the empty link state matches a fresh miss.
3. In `extract_mode: markdown`, hit `text`, `document.blocks[].text`, and `document.chunks[].text` contain the hit-resolved inline link target and never the miss target; chunk count, boundaries, and order match the fresh miss.
4. URL-derived `source_extension` and `detected_language` match the hit URL; identical `text/plain` bytes at `notes.txt` and `notes.md` hit the correct `plain_text` and `markdown` shapes respectively; container extension fallback and header-derived metadata (`charset`, `markdown_tokens`, `original_tokens`) match the hit raw entry.
5. The full request/final URL is not added to the derived key solely for projection; any minimal URL-derived classification descriptor keeps entries that differ in fresh-miss classification from serving each other, and the measured sharing impact is recorded.
6. `renderer_version` is 11 and version-10 entries are not reused; derived-entry memory accounting covers new neutral fields; `architecture/fetch.md` states the neutral/hit rules and version 11; the M070 closure record is reconciled; the advertised surface is byte-identical; `make check` exits 0.

## Stop conditions

- If neutral storage of complete raw anchor/rendering input would exceed the derived-entry budget or require unbounded memory, use a bounded neutral representation or bounded recomputation from the hit raw entry, document the bound, and preserve cap/truncation parity; do not silently drop links or weaken parity.
- If a classification descriptor reduces cross-URL sharing beyond entries whose fresh-miss URL classification differs, or changes fresh-miss output, stop and record the tradeoff rather than serving a stale classification.
- If a browser-origin hit cannot be made miss-equivalent for URL-dependent links/metadata, isolate and document that case per M070's stop condition; never label the response with another URL's link or metadata.
- If the fix would change the advertised surface, serialized schema, link extraction semantics for same-URL misses, or FNV-1a identity semantics, stop and record the conflict.

## Required closure evidence

- Before/after probe JSON for two URLs with different origins, paths, and extensions covering HTML links, Markdown `extract_mode` text/blocks/chunks, `source_extension`/`detected_language`, and ambiguous content-type classification; retain both the review baseline (`~/eggsearch-evidence/2026-12-15/review-link-leak/`, `review-derived-fields/`) and the after probes under `~/eggsearch-evidence/2026-12-15/m074/`.
- Focused test logs, mutation log with byte-identical restore hashes, renderer-version-11 invalidation and byte-accounting output, recorded sharing impact if the key changes, advertised-surface zero-byte proof, and the canonical gate log ending `GATE_EXIT: 0`.
- Closure record `plans/closure/mcp-tool-surface/074-status.md`, the M070 closure reconciliation, and the registry and addendum rows.
