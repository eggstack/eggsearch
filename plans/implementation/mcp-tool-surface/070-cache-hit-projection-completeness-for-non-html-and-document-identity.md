# M070 — A Cache Hit Does Not Re-Frame Non-HTML Text, Container Parts, or Document Identity

Status: closed
Date: 2026-12-15
Owner: `fetch` derived-cache projection, document framing, and hit identity
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `ec59899` on `release/v0.4.5` (`eggsearch 0.4.5`), dirty working tree carrying the 15 uncommitted M005 files plus the delivered M062-M069 changes
Predecessor (closed, not reopened): M062 (`plans/closure/mcp-tool-surface/062-status.md`), cache-hit fetch title and description provenance. This plan preserves M062's URL-free derived key, neutral title and description storage, renderer-version discipline, sanitization, and trust markers while closing the M062 invariant and acceptance-criterion-4 gap for text, container parts, and document identity.
Registered by: the 2026-12-15 post-closure review of M062-M069 on the working tree at `ec59899`; findings and current code evidence are recorded below.

Why ready and not proposed: the defect is reproducible from the URL-free derived key and the early return in `project_cached_response`; the miss path already defines the framing and identity rules for every kind. The corrective keeps the cache design and asks each hit to reproduce the miss for the hit's final URL; no product policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M070.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: untrusted text keeps its provenance label, and optimization is optimization-with-equivalence.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a trust frame names the document and URL it qualifies; cached derived content is not a new source; deterministic identities name the content and URL they describe.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. `DerivedCacheKey` excludes the request URL, so one derived entry serves distinct final URLs. M062 re-frames only title and description, then returns early unless the document is HTML with a non-empty block list. On every other hit the stored legacy text, container part fields, and URL-derived document and chunk identities still carry the miss URL, attributing one URL's frame and identity to another URL.

## Current implementation evidence at `ec59899` plus M062-M069

### A1 — the hit projection stops before non-HTML content and identity

- `src/mcp/tools/common.rs:1223 project_cached_response` re-frames `title` and `description` from the URL-neutral `unframed_title` and `unframed_description` for the hit's `final_url`; `:1248` then returns unless `document.kind == DocumentKind::Html && !document.blocks.is_empty()`. For HTML with blocks it re-projects `text` from the unframed blocks at `:1257`.
- `src/mcp/tools/common.rs:1340 derived_cache_entry` stores `text: response.text.clone()` (`:1351`) and `document: response.document.clone()` (`:1361`) from the miss response. `src/mcp/tools/common.rs:1262 cached_document_response` copies that stored text (`:1297`) and document into the hit response.
- On a miss, the miss path frames content with the miss `final_url` before the response reaches the cache:
  - Container document path `src/fetch/client.rs:855-876` sanitizes and frames each `document.parts[].title` and `[].text` through `sanitize_field(..., &final_url, ...)`; `:896-914` joins the framed parts and frames the legacy `text` again; `:929` derives `doc_id` from `final_url`, the framed title, and `format.as_str()`.
  - PDF path `src/fetch/client.rs:1266` derives `doc_id` from `final_url` and the document title; `:1297` frames legacy `text` with `final_url`; the stored PDF document blocks and chunks retain the miss identity.
  - Generic non-HTML path `src/fetch/client.rs:1532-1564` frames title, description, and legacy `text` with `final_url`; `:1747-1752` derives `doc_id` and builds `chunks` from `final_url`, `raw_title`, and `doc_kind`.
  - Browser path `src/fetch/browser/navigate.rs:780-787` frames title, description, and text with `final_url`; `:814-825` derives `doc_id` from `final_url` and the already-framed title and builds chunks from it.
- Document identity leaks through two response surfaces even though `FetchDocument.doc_id` is serde- and schema-skipped at `src/core/document.rs:464-469`: serialized `DocumentChunk.chunk_id` is derived from `doc_id` at `src/core/document.rs:265-282, 337`, and an addressed fetch inserts the top-level `doc_id` from `src/mcp/tools/web_fetch_window.rs:143` into the payload at `src/mcp/tools/web_fetch.rs:1547`. On a cross-URL hit both expose the miss URL's identity seed.
- `src/fetch/cache.rs:47-62 ExtractionBudgetClass::for_fetch` scopes HTML extraction to the document and non-HTML extraction to the caller window, but both classes use the URL-free derived key; `src/fetch/cache.rs:736` pins `renderer_version: 9`. Two URLs with identical bytes and the same budget share one derived entry, so a hit for the second URL receives the first URL's stored text or parts and identity until a new fetch overwrites the entry.

### A2 — why M062's verification did not catch it

- `tests/mcp_tools.rs:2565 shared_derived_entry_frames_each_url_for_title_description_and_text` uses a loopback HTML page with a non-empty body, so `project_cached_response` takes its HTML-block path and reprojects text for each hit URL. It asserts only top-level title, description, and text frames; it never asserts non-HTML kinds, container parts, empty-block HTML, `chunks[].chunk_id`, or the addressed `doc_id`.
- `src/mcp/tools/common.rs:1465 derived_cache_entry_stores_url_neutral_title_and_description` asserts only title and description; its fixture text is already neutral, masking the fact that production `derived_cache_entry` stores the miss-framed `response.text`. `:1476 cached_document_response_reframes_stored_metadata_for_the_hit_url` asserts only title and description.
- `normalized_cache_response` in `tests/mcp_tools.rs:2191` removes only cache-status fields, so its same-URL miss/hit equality can never expose a cross-URL frame or identity leak: the miss URL and hit URL are identical in that test.
- `src/fetch/cache/tests.rs:1054-1144` pins the renderer version and key sharing but checks no rendered hit fields. `architecture/fetch.md:287-300` says the stored title and description are URL-neutral and every hit frames them, while leaving text and document identity unstated.

## Objective

1. Make every cache-hit response for every document kind, including HTML with blocks, HTML with empty blocks, plain text and Markdown kinds, container documents with parts, and PDF, equivalent to a fresh miss for the hit's `final_url` across title, description, legacy text, container part fields, truncation metadata, and document identity.
2. Store URL-neutral data in the derived entry sufficient to reconstruct that miss-equivalent response for any hit URL. Do not attempt to strip frames from miss-stored strings; store pre-framing or neutral values (analogous to `unframed_title` and `unframed_description`) or an equivalent neutral representation.
3. On every hit, project and frame `text` for the hit's `final_url` for every kind, re-frame `document.parts[].title` and `document.parts[].text` and keep `document.parts[].chars` consistent, preserve `sanitize_output` true and false behavior, trust markers, window and character budgets, and truncation flags, and leave miss-path response content unchanged.
4. Recompute document identity for the hit URL from the hit's `final_url`, a URL-neutral title, and the document kind or container format through one shared helper used by misses and hits. Ensure `document.doc_id` and every serialized `chunks[].chunk_id` equal a fresh miss for the hit URL and never contain the miss URL or a title framed with it. Align the miss identity inputs in `src/fetch/client.rs:929` and `src/fetch/browser/navigate.rs:814`, which currently hash a framed title when `sanitize_output` is true, with the neutral title so same-URL hit and miss parity holds; ensure an addressed fetch publishes the recomputed `doc_id`.
5. Bump `renderer_version` from 9 to 10 because the stored derived content shape and identity inputs change; version-9 entries must not be reused. Keep the derived key URL-free and keep cache-entry memory accounting accurate for the stored neutral fields.
6. Update `architecture/fetch.md:283-300` to state what is stored neutrally, which kinds are re-projected and re-framed on hit, how hit identity is derived, and the version bump.

## Non-goals

- Do not include the URL in the derived cache key; sharing across URLs and caller windows stays.
- Do not change extraction, rendering, markdown or text projection, budgets, item windows, truncation rules, continuation, focus, aliases, or the advertised tool surface.
- Do not change miss-path response content, legacy container framing structure, trust markers, or sanitize policy; the only miss-path behavior change permitted is the shared neutral identity input required for hit/miss identity parity and it must be measured and recorded.
- Do not add serialized response or schema fields; any new unframed storage fields on `WebFetchResponse` must be hidden with serde and schemars skips like the M062 fields.
- Do not change FNV-1a identity semantics or introduce random IDs.

## Invariants that cannot regress

- On every cached hit for every kind, every frame id on title, description, text, container part title, and container part text equals the hit response's `final_url`; no frame id or identity component from another URL appears in a framed field, `doc_id`, or `chunk_id`.
- A same-URL hit and a fresh miss produce equal responses after normalizing `cache_status` and `cache_age_seconds`, including title, description, text, container parts, `document.parts[].chars`, document blocks and chunks, top-level addressed `doc_id`, truncation flags, and trust markers.
- Two distinct URLs sharing one derived entry each receive their own `final_url` frames and identity; chunk count, chunk boundaries, chunk text, and part indices stay identical to a fresh miss for each URL.
- `sanitize_output: true` and `sanitize_output: false` remain distinct and preserve their existing markers and framing behavior on miss and hit.
- Window and character budgets continue to bound per-caller output; HTML document-scoped and non-HTML caller-scoped extraction sharing is unchanged.
- Version-9 derived entries are invalidated and regenerated; no stale pre-framed text, part, or identity survives. The advertised `tools/list` surface is byte-identical.

## Expected production changes

- `src/fetch/cache.rs`: bump `renderer_version` 9 to 10; extend `CachedExtractedDocument` or its nested derived payload to carry URL-neutral pre-framing text, part title and text, and the neutral identity inputs (title and identity kind) needed to reconstruct a miss-equivalent response; update `derived_entry_bytes` accounting and the version pins in `src/fetch/cache/tests.rs`.
- `src/mcp/tools/common.rs`: store the neutral fields in `derived_cache_entry`; in `cached_document_response` and `project_cached_response` re-project and re-frame every kind, re-frame container parts and recompute their `chars`, and recompute `document.doc_id` and chunk IDs for the hit URL while preserving window projection, truncation flags, and trust markers; update the unit tests at `:1465-1498`.
- `src/fetch/client.rs` and `src/fetch/browser/navigate.rs`: produce the neutral text and part values alongside the rendered miss values without changing the miss response wire shape; route every `doc_id` derivation through one shared helper that takes the neutral title and identity kind, including container, PDF, generic, and browser paths; keep `sanitize_field_parts` and `frame_if_sanitized` as the single framing path.
- `src/mcp/tools/web_fetch.rs` and `src/mcp/tools/web_fetch_window.rs`: ensure addressed hits read the recomputed `document.doc_id`; add hit assertions for the top-level `doc_id` and serialized `chunk_id` values.
- Tests: `tests/mcp_tools.rs` for two-URL shared-derived coverage across HTML with blocks, HTML with empty blocks, plain text, container document or CSV with parts, and PDF, plus addressed offset hits asserting `doc_id` and `chunk_id` parity; `src/mcp/tools/common.rs` unit tests for neutral storage and hit reconstruction; `src/fetch/cache/tests.rs` for version-10 storage shape, invalidation, and key sharing; browser-path coverage through the existing mock browser fixture when the browser feature is available.
- Docs: `architecture/fetch.md:283-300`; `docs/test-inventory.md` and `architecture/testing.md` when suite counts or coverage descriptions move.
- Record reconciliation: under the M008, M022, and M047 precedent, correct the M062 closure record's overbroad hit-framing sentence and note that M070 closes the non-HTML, part, and identity scope; the record stays `closed`.

## Migration and compatibility

Cache format only. Bumping `renderer_version` from 9 to 10 invalidates version-9 and earlier derived entries; they regenerate on the next fetch. The hit path returns miss-equivalent content for every kind; no wire shape, argument, default, alias, or tool-list change. Unifying `doc_id` input on the neutral title changes `doc_id` and `chunk_id` values for container and browser misses when `sanitize_output` is true, where the old derivation hashed the URL-bearing framed title; IDs stay deterministic FNV-1a values over URL, neutral title, and document kind, and the before/after values must be recorded. Cache behavior on a plain miss is otherwise unchanged.

## Ordered work packages

1. **WP1 — Regress.** Add failing tests for two URLs sharing one derived entry across HTML empty-block, plain text, container parts, and PDF, plus addressed `doc_id` and `chunk_id` leakage; confirm the current hit shows miss-URL frames or identity before editing.
2. **WP2 — Store neutrally.** Make the derived payload store URL-neutral text, part title and text, and identity inputs; bump `renderer_version` to 10 and update memory accounting.
3. **WP3 — Project every kind.** Extend `project_cached_response` and `cached_document_response` to re-project and re-frame text, title, description, and document parts for every kind and for empty-block HTML, preserving `sanitize_output`, windows, truncation, and trust markers.
4. **WP4 — Identity.** Add the shared document-identity helper and use it on every miss path and hit projection; rebuild chunk IDs and addressed `doc_id` for the hit URL; measure any container or browser miss ID change.
5. **WP5 — Cover.** Add cross-URL, hit/miss equality, sanitize both ways, window and offset, container part, PDF, and version-invalidation tests.
6. **WP6 — Docs and record.** Correct `architecture/fetch.md` and reconcile the M062 closure record statements.
7. **WP7 — Mutation.** Restore the early return in `project_cached_response`, or restore URL-baked stored text or a stale stored `doc_id`; observe the new tests fail; revert byte-identically and retain the log.
8. **WP8 — Verify and record.** Run the focused suites and `make check`; write closure record `plans/closure/mcp-tool-surface/070-status.md` and update the registry and addendum rows; retain evidence under `~/eggsearch-evidence/2026-12-15/m070/`.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tools
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib fetch::cache
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib mcp::tools::common
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `architecture/fetch.md:283-300` (derived entry contents, per-kind hit projection, identity, version 10).
- `docs/test-inventory.md` and `architecture/testing.md` when suite counts or coverage text change.
- Advertised-surface tests must confirm zero byte change.
- The M062 closure record correction under the M008/M022/M047 precedent, without changing its `closed` status.

## Acceptance criteria

1. For HTML with blocks, HTML with empty blocks, plain text or Markdown, a container document with parts, and PDF, two URLs that share one derived entry each receive title, description, text, part-title, and part-text frame ids equal to the hit `final_url`; no miss URL appears in any framed field, part, `doc_id`, or `chunk_id`.
2. An addressed hit returns top-level `doc_id` and every `chunks[].chunk_id` equal to a fresh miss for the hit URL; chunk count, order, boundaries, and text match the miss and no miss-URL identity seed leaks.
3. Same-URL hit and miss responses are equal after normalizing cache-status fields for every exercised kind and window, including container parts and `chars`, document blocks, chunks, truncation flags, and trust markers, with `sanitize_output` both true and false.
4. Container part framing and legacy text framing match the miss for the hit URL without changing the miss-path framing structure; per-caller window and character budgets remain enforced.
5. `renderer_version` is 10 and version-9 entries are not reused; the derived key remains URL-free; derived-entry memory accounting includes the new neutral fields.
6. `architecture/fetch.md` states the neutral stored fields, per-kind hit projection, identity rule, and version 10; the M062 closure record is reconciled; the advertised surface is byte-identical; `make check` exits 0.

## Stop conditions

- If neutral storage would exceed the derived-entry budget or eviction accounting, store a compact neutral representation and update accounting rather than dropping the bounded cache or weakening parity.
- If unifying identity changes an unrelated pinned `doc_id` or chunk fixture, update that fixture with recorded before/after values and retained evidence instead of weakening the identity rule or FNV-1a semantics.
- If a browser-origin entry cannot be made miss-equivalent because its miss rendering differs from HTTP re-derivation, isolate and document that case rather than labeling a cross-URL response with another URL; do not drop the frame or the identity check silently.
- If a response field must stay framed in storage for a caller-visible reason, stop and record the compatibility conflict rather than adding an inverse-strip hack.

## Required closure evidence

- Before/after probe JSON for two URLs sharing one derived entry across HTML, non-HTML text, container parts, and PDF, plus an addressed window proving `doc_id` and `chunk_id`.
- Rendered frame ids, recorded identity before/after values where the neutral-title rule changes misses, renderer-version change, and hit/miss parity result.
- Mutation failure output with byte-identical restore, focused and `make check` logs under `~/eggsearch-evidence/2026-12-15/m070/`.
- Closure record `plans/closure/mcp-tool-surface/070-status.md`, the M062 record correction, and the registry and addendum rows.
