# M070 A Cache Hit Does Not Re-Frame Non-HTML Text, Container Parts, or Document Identity — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/070-cache-hit-projection-completeness-for-non-html-and-document-identity.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M070

Implementation: uncommitted working tree on `release/v0.4.5` at `ec59899` (planning baseline `ec59899`, `eggsearch 0.4.5`). The tree also carries pre-existing uncommitted M005 changes that are not part of M070.

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. The derived key stays URL-free and sharing across URLs and caller windows is unchanged; no wire shape, serialized field, argument, alias, or advertised-surface byte changes. The derived-cache renderer version advances from 9 to 10. Document identity remains deterministic FNV-1a over final URL, neutral title, and identity kind; container and browser misses with `sanitize_output: true` now hash the neutral title instead of the URL-framed title, and the before/after values are recorded below.

## Defect

Before probes (`m070/before/`, summarized in `m070/before-summary.json`) ran `miss_a` on `http://127.0.0.1:41970`, `miss_b` on `http://127.0.0.1:41971`, then `hit_a` and `hit_b` against identical bodies sharing one derived entry. All six kinds had `miss_a_vs_hit_a: false` (and `miss_b_vs_hit_b: true`):

| Kind | Before `hit_a` leak |
|---|---|
| HTML with blocks | `doc_id` and `chunk_id` came from URL B (`doc_96e0e4edcfb434bc`, `chunk_72b6153d1fc220ae`) while title/description/text framed URL A |
| Plain text | `doc_id` and `chunk_id` came from URL B (`doc_4f277a505f986232`, `chunk_46477345823e7c49`) while text framed URL A |
| Markdown | `doc_id` and `chunk_id` came from URL B (`doc_4829f59d3efac55d`, `chunk_d2e0e5f9b96618f2`) while text framed URL A |
| PDF | `doc_id` came from URL B (`doc_fd79ba83f01eb60c`); title/text framed URL A |
| HTML empty blocks | title and description framed URL A but text carried URL B `http://127.0.0.1:41971/empty` and `other_url_appears: true` |
| CSV container | title framed URL A but legacy text and all five parts carried URL B `http://127.0.0.1:41971/data.csv` and `other_url_appears: true` |

1. `derived_cache_entry` stored the miss-rendered document, text, and identity alongside the URL-neutral title and description; `project_cached_response` returned early for every non-HTML-block document, so URL-baked text, container parts, stored `doc_id`, and serialized chunk IDs survived the hit.
2. `renderer_version` was 9, so version-9 entries retained the URL-baked content and identity shape.
3. Container and browser miss `doc_id` derivations hashed a title that had already been framed for the miss URL when `sanitize_output` was true, preventing neutral-input hit/miss identity parity.

## Change

1. `src/core/document.rs` adds `document_identity_kind`, `document_identity_id`, and `recompute_document_identity`, deriving `doc_id` from final URL, neutral title, and document kind or container format, and rebuilding non-PDF chunk IDs from that `doc_id`.
2. `src/core/fetch.rs` adds hidden, serde- and schema-skipped `unframed_text` and `unframed_document_parts` fields on `WebFetchResponse`.
3. `src/fetch/cache.rs` replaces stored `text` with neutral `unframed_text`, stores neutral container parts with cleared `doc_id` and non-PDF chunk IDs, adds `identity_title` and `identity_kind`, and carries PDF metadata, warnings, structured warnings, and manual-interaction state so hit responses preserve them. It bumps `renderer_version` from 9 to 10 and extends `derived_entry_bytes` to count `unframed_text`, `identity_title`, `identity_kind`, and stored document parts.
4. `src/mcp/tools/common.rs` wires new submodule `src/mcp/tools/common/cache_projection.rs`. `derived_cache_entry` stores the neutral fields and clears URL-derived identities; `cached_document_response` and `project_cached_response` restore stored warnings, structured warnings, manual interaction, and PDF metadata, re-frame title, description, and text for every kind, re-frame container part titles and text and recompute `chars`, project HTML block text for the caller window, and recompute `document.doc_id` and non-PDF chunk IDs for the hit URL.
5. `src/fetch/client.rs` and `src/fetch/browser/navigate.rs` populate neutral text, neutral container parts, and neutral identity inputs alongside the rendered miss fields and route container, PDF, generic, and browser `doc_id` derivation through the shared helper.
6. `benches/perf.rs` adapts its derived-entry benchmark fixture and hit-length measurement to `unframed_text` and the new fields.
7. Tests: `tests/mcp_tools.rs` adds the `derived_cache_projection` two-URL cases across HTML blocks, HTML empty blocks, plain text, Markdown, CSV container parts, PDF, and browser fixture plus addressed `doc_id`/`chunk_id` parity; `src/mcp/tools/common/cache_projection.rs` adds neutral-store, hit-reframe, and restored-warning/manual-interaction unit tests; `src/fetch/cache/tests.rs` adds the version-9 non-reuse test and retains version-isolation and byte-accounting tests.
8. Documentation and records: `architecture/fetch.md:283-309` states version 10, the URL-neutral stored fields, per-kind hit projection, and identity recomputation; `docs/test-inventory.md` and `architecture/testing.md` update measured counts and coverage; the M062 closure record carries `## Record reconciliation (M070)` and stays `closed`.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | For HTML with blocks, HTML with empty blocks, plain text or Markdown, a container document with parts, and PDF, two URLs sharing one derived entry receive title, description, text, part-title, and part-text frames naming the hit `final_url`; no miss URL appears in a framed field, part, `doc_id`, or `chunk_id` | `m070/after-summary.json` records all six probe kinds with both parity booleans `true`, every frame id equal to its own URL, and `other_url_appears: false`; before, `miss_a_vs_hit_a` was false for every kind and HTML, plain, Markdown, PDF, empty, and CSV hit responses carried URL B text or identity. Met by `shared_derived_entry_reprojects_html_blocks_for_each_url`, `shared_derived_entry_reprojects_html_empty_blocks_for_each_url`, `shared_derived_entry_reprojects_plain_text_for_each_url`, `shared_derived_entry_reprojects_markdown_for_each_url`, `shared_derived_entry_reframes_container_parts_and_text_for_each_url`, `shared_derived_entry_reframes_pdf_text_and_identity_for_each_url`, and `shared_derived_entry_reframes_browser_document_for_each_url` in `tests/mcp_tools.rs`. |
| 2 | An addressed hit returns top-level `doc_id` and every `chunks[].chunk_id` equal to a fresh miss for the hit URL; chunk count, order, boundaries, and text match the miss and no miss-URL identity seed leaks | `m070/after-summary.json` records addressed hit/miss identity equality and distinct URL identities: HTML A `doc_2b65bfb12f6aad3f` / `chunk_4aad5ac41d128886` and B `doc_96e0e4edcfb434bc` / `chunk_72b6153d1fc220ae`; plain A `doc_87579013f76b4be5` / `chunk_bacb90c4e2928de9` and B `doc_4f277a505f986232` / `chunk_46477345823e7c49`; Markdown A `doc_967be7a7cd34f0d0` / `chunk_9a6616d7f964d315` and B `doc_4829f59d3efac55d` / `chunk_d2e0e5f9b96618f2`; PDF A `doc_8afcd45b9fabb61b` and B `doc_fd79ba83f01eb60c` with positional `chunk_0` in both. Container documents are not addressable (addressed fetch returns `document_unavailable`); their identity before/after values are recorded from the shared formula in `m070/identity-change.json`. Met by `shared_derived_entry_reprojects_html_blocks_for_each_url`, `shared_derived_entry_reprojects_plain_text_for_each_url`, `shared_derived_entry_reprojects_markdown_for_each_url`, `shared_derived_entry_reframes_pdf_text_and_identity_for_each_url`, and `shared_derived_entry_reframes_browser_document_for_each_url` in `tests/mcp_tools.rs`. |
| 3 | Same-URL hit and miss responses are equal after normalizing cache-status fields for every exercised kind and window, including container parts and `chars`, document blocks, chunks, truncation flags, and trust markers, with `sanitize_output` both true and false | `m070/after-summary.json` records `miss_a_vs_hit_a: true` and `miss_b_vs_hit_b: true` for HTML blocks, HTML empty blocks, plain text, Markdown, CSV, and PDF, with matching trust markers, truncation flags, part counts, `chars`, chunks, and frames; `m070/before-summary.json` records false parity for all six. The shared-case tests loop `sanitize_output` false and true for the HTML, empty-block, plain-text, Markdown, CSV, and PDF cases; the browser-fixture case runs with sanitization enabled. Met by `shared_derived_entry_reprojects_html_blocks_for_each_url`, `shared_derived_entry_reprojects_html_empty_blocks_for_each_url`, `shared_derived_entry_reprojects_plain_text_for_each_url`, `shared_derived_entry_reprojects_markdown_for_each_url`, `shared_derived_entry_reframes_container_parts_and_text_for_each_url`, `shared_derived_entry_reframes_pdf_text_and_identity_for_each_url`, and `shared_derived_entry_reframes_browser_document_for_each_url` in `tests/mcp_tools.rs`. |
| 4 | Container part framing and legacy text framing match the miss for the hit URL without changing the miss-path framing structure; per-caller window and character budgets remain enforced | `m070/after-summary.json` CSV has `part_count: 5`, `part_chars: [1567,1789,1789,1789,106]`, every part title/text and legacy text framed with its own URL, `document_text_truncated: true`, and both parity booleans true; the probe address windows cover HTML 5/50, plain 5/50, Markdown 0/40, and PDF 0/40 with `max_chars: 4000`, and the M062 framing structure remains unchanged on misses. Met by `shared_derived_entry_reframes_container_parts_and_text_for_each_url` in `tests/mcp_tools.rs`, `derived_cache_entry_stores_url_neutral_title_and_description` and `cached_document_response_reframes_stored_metadata_for_the_hit_url` in `src/mcp/tools/common/cache_projection.rs`, and `html_derived_keys_share_one_entry_across_caller_windows` and `non_html_derived_keys_still_vary_by_caller_window` in `src/fetch/cache/tests.rs`. |
| 5 | `renderer_version` is 10 and version-9 entries are not reused; the derived key remains URL-free; derived-entry memory accounting includes the new neutral fields | `src/fetch/cache.rs` sets `renderer_version: 10`, stores neutral `unframed_text`, `identity_title`, `identity_kind`, and document parts, and `derived_entry_bytes` counts those payloads; `architecture/fetch.md:287-309` states version 10 and the neutral shape. Met by `cache_derived_does_not_serve_version_9_url_baked_content_entries`, `derived_key_renderer_version_isolates_pre_encryption_refusal_entries`, `cache_derived_capacity_eviction_keeps_byte_accounting_exact`, `html_derived_keys_share_one_entry_across_caller_windows`, and `non_html_derived_keys_still_vary_by_caller_window` in `src/fetch/cache/tests.rs`, and `derived_cache_entry_stores_url_neutral_title_and_description` in `src/mcp/tools/common/cache_projection.rs`. |
| 6 | `architecture/fetch.md` states the neutral stored fields, per-kind hit projection, identity rule, and version 10; the M062 closure record is reconciled; the advertised surface is byte-identical; `make check` exits 0 | `architecture/fetch.md:287-309` states the neutral stored fields, per-kind projection, identity inputs, and version 10; `plans/closure/mcp-tool-surface/062-status.md` carries `## Record reconciliation (M070)` and remains `closed`; `m070/before/_tools_list.json` and `m070/after/_tools_list.json` are identical 61,361 bytes (SHA-256 `d6813c37d6683510b343c3d72bb991ea210931feb49dba76514f8264c260c59a`), and the shared surface constants remain 37,502 serialized bytes (SHA-256 `8625c2a06b099661d1c314795080875799e8c8492c37efb659180855dc52cf91`), 37,492 summed, 22,111 compact, and 15,062 search-sum ceiling. Met by `full_preset_advertisement_is_byte_identical_to_the_pinned_surface` in `tests/mcp_tool_contract.rs` and `advertised_surface_figures_have_one_source_of_truth` in `tests/static_guards.rs`. The canonical gate log is `~/eggsearch-evidence/2026-12-15/gate-m070-m073.log` and ends `GATE_EXIT: 0`; the log records 104 test result lines summing 7,215 passed, 0 failed, and 32 ignored (the `--all-features` lane contributes 7,211 passed and 32 ignored, matching the 7,243-test inventory total, and the feature-off parity lane adds 4 passed). |

## After-probe

After probes (`m070/after/`, summarized in `m070/after-summary.json`) used the same two loopback ports (`41970` and `41971`) and identical bodies per kind, with `max_chars: 4000` and the plan address windows. All six kinds now have `miss_a_vs_hit_a: true` and `miss_b_vs_hit_b: true`:

| Kind | Hit A identity | Hit B identity | Frames / parts |
|---|---|---|---|
| HTML with blocks | `doc_2b65bfb12f6aad3f`, `chunk_4aad5ac41d128886` | `doc_96e0e4edcfb434bc`, `chunk_72b6153d1fc220ae` | title, description, and text frame each own URL |
| Plain text | `doc_87579013f76b4be5`, `chunk_bacb90c4e2928de9` | `doc_4f277a505f986232`, `chunk_46477345823e7c49` | text frames own URL; title/description null |
| Markdown | `doc_967be7a7cd34f0d0`, `chunk_9a6616d7f964d315` | `doc_4829f59d3efac55d`, `chunk_d2e0e5f9b96618f2` | text frames own URL; title/description null |
| PDF | `doc_8afcd45b9fabb61b`, `chunk_0` | `doc_fd79ba83f01eb60c`, `chunk_0` | title and text frame own URL; PDF chunk ID is positional |
| HTML empty blocks | no doc/chunk (not addressed) | no doc/chunk (not addressed) | title, description, and text frame own URL |
| CSV container | no serialized doc/chunk (not addressable) | no serialized doc/chunk (not addressable) | 5 parts, `chars: [1567,1789,1789,1789,106]`, part titles/text and legacy text frame own URL; `document_text_truncated: true` |

`m070/identity-change.json` records the neutral-title identity change for the two miss-path cases where the old input hashed a framed title: container URL `http://127.0.0.1:41970/data.csv`, neutral title `rows 1-100`: before `doc_16aa5b6483099292` (framed title) to after `doc_56f5e033f963dc0b` (neutral title); browser fixture URL `http://127.0.0.1:4101/shared.txt`, neutral title `Browser Shared Title`: before `doc_9dad1f95006eff2b` to after `doc_85a0849219418e3f`. Container documents are not addressable in the probe (`m070/identity-check.log` shows `document_unavailable`), so the container identity values are computed from the exact shared formula; the browser value is exercised by the browser regression test.

## Measured advertised surface

No advertised schema or description byte changed: `m070/before/_tools_list.json` and `m070/after/_tools_list.json` are identical at 61,361 bytes (SHA-256 `d6813c37d6683510b343c3d72bb991ea210931feb49dba76514f8264c260c59a`). The shared constants in `tests/support/advertised_surface.rs` remain 37,502 serialized full bytes (SHA-256 `8625c2a06b099661d1c314795080875799e8c8492c37efb659180855dc52cf91`), 37,492 summed definition bytes, 22,111 compact bytes, and 15,062 search-schema ceiling; full fingerprint `27712a21c74d9329`, compact fingerprint `46ab53bf0b084b9a`.

## Mutation evidence

A temporary mutation in `src/mcp/tools/common/cache_projection.rs` restored the pre-M070 behavior (storing miss-framed `response.text` in `unframed_text`, keeping miss `doc_id` and non-PDF chunk IDs, projecting only HTML blocks and metadata without parts or identity recomputation). Baseline SHA-256 `0d6eaf58daa1a27049208e5f7f1727db3d02ce003927a3ad3f0f12daade99293`; mutated SHA-256 `b88b9366c1c8aa171bcdb7ce289e0d5389b709183a2b61b7ae06e1cc8a19bcfe`. The focused `mcp_tools` `derived_cache_projection` run failed 7 of 7 selected tests with hit/miss equality assertions and `TEST_EXIT=101`. The file was restored byte-identically to `0d6eaf58daa1a27049208e5f7f1727db3d02ce003927a3ad3f0f12daade99293`; rebuild and after-probe parity succeeded. Raw output: `~/eggsearch-evidence/2026-12-15/m070/mutation.log`; before/after probe artifacts: `m070/before/` and `m070/after/`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test mcp_tools` | 69 passed, 0 failed (`m070/mcp-tools.log`) |
| Focused `shared_derived_entry` run | 9 passed, 0 failed (`m070/focused-second.log`); the retained earlier `m070/focused-first.log` shows the intermediate 7 passed / 2 failed run before the final fixes |
| `cargo test --locked --all-features --lib fetch::cache` | 61 passed, 0 failed, 4,092 filtered (`m070/lib-cache.log`) |
| `cargo test --locked --all-features --lib mcp::tools::common` | 3 passed, 0 failed, 4,150 filtered (`m070/lib-common.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); retained at `~/eggsearch-evidence/2026-12-15/gate-m070-m073.log` (104 test result lines: 7,215 passed, 0 failed, 32 ignored) |

## Migration, security, and documentation

- Migration: `renderer_version` 9 to 10 invalidates prior derived entries, which regenerate on the next fetch. The derived key remains URL-free. A container or browser miss with `sanitize_output: true` changes its `doc_id` and serialized chunk IDs to the neutral-title seed; the measured before/after values are in `m070/identity-change.json`. Hit responses are miss-equivalent for the hit URL across all exercised kinds. No wire field, argument, tool, preset, or advertised byte changes.
- Security: untrusted document text, part titles, container part text, and document identity keep the existing framing, sanitization, trust markers, and bounded window projection on miss and hit. Stored neutral values are never treated as trusted; every hit re-frames them for the caller's final URL. No new network, file-write, or secret path is added.
- Documentation: `architecture/fetch.md` documents version 10, the neutral stored fields, per-kind hit projection, and identity recomputation; `docs/test-inventory.md` and `architecture/testing.md` reflect measured counts and coverage; the M062 closure record carries the reconciliation note.

## Known limitations

- Browser-origin derived entries are re-framed and identity-recomputed per hit URL and pass the shared-case browser fixture, but the browser accept-policy lookup is keyed by request target policy (for example `Markdown` for an extensionless target) while the stored miss response may carry `Html`; a browser-origin entry whose accept policy differs from the miss target is not claimed to be fully miss-equivalent. It does not leak the other URL's frame or identity, and the documented stop condition admits this isolation case.
- Container documents are not addressable by the addressed-fetch probe; the addressed `document_unavailable` behavior is unchanged and the container identity change is recorded from the shared formula rather than a serialized top-level `doc_id`.
- At M070 closure, version-10 invalidation discards all prior derived entries on first use; this is the intended migration cost of removing URL-baked content and identity. M074 advances the renderer version to 11 and supersedes this storage and projection shape.
- The shared derived key remains content-hash and extraction-scoped, so identical bytes still share derived extraction across URLs; M070 reconstructs framing, windows, and identity per hit URL rather than re-extracting different semantics from identical bytes.

## Record reconciliation

M070 closes the non-HTML, empty-block, container-part, and document-identity gaps left open by M062. `plans/closure/mcp-tool-surface/062-status.md` now qualifies its change item 3 and requirement rows 1-4 and carries `## Record reconciliation (M070)`; the record remains `closed` and its measured figures are unchanged. M070 did not reopen M062.

## Record reconciliation (M074)

M074 closes the URL-derived outputs M070 continued to store from the miss: hit-URL-resolved links, HTML Markdown-mode inline link targets, and URL/header-derived metadata and classification. M074 stores those outputs neutrally, re-extracts or rerenders them on every hit with the hit `final_url`, refreshes classification from the hit raw entry, rejects a classification mismatch, recomputes document/chunk identity, and advances `renderer_version` from 10 to 11. M070 remains `closed` with its measured figures unchanged; M074 did not reopen M070.

## Recommendation

Close M070. Derived entries store URL-neutral text, container parts, and identity inputs; every cache hit re-frames and recomputes content and identity for its own final URL; version-10 invalidation, before/after probes, focused suites, mutation evidence, documentation, and the retained gate log cover the change.
