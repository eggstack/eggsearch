# M062 Cache-Hit Fetch Title and Description Provenance — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/062-fetch-cache-hit-title-description-provenance.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M062

Implementation: uncommitted working tree on `release/v0.4.5` at `ec59899` (planning baseline `ec59899`, `eggsearch 0.4.5`). The tree also carries pre-existing uncommitted M005 changes that are not part of M062.

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. The derived key stays URL-free, the response wire shape is unchanged, sharing and sanitization are preserved, and the advertised surface does not move; the derived-cache format version advances from 8 to 9.

## Defect

The registering live replay (`~/eggsearch-evidence/2026-12-14/agent-trial/repro-probes/repro_fetch_*.json`) and its retained copies `m062/before-repro_fetch_*.json` showed a cache hit for `https://example.com/` whose title trust frame carried `id=https://example.org/`, the URL of the earlier fetch that created the shared derived entry. The hit `final_url`, envelope, and `text` frame named `https://example.com/`, but the title frame attributed another page's title to the hit URL.

| Probe | `final_url` | Cache | Framed title id before | Framed text id before |
|---|---|---|---|---|
| `repro_fetch_com_1` | `https://example.com/` | miss | `https://example.com/` | `https://example.com/` |
| `repro_fetch_org_1` | `https://example.org/` | miss | `https://example.org/` | `https://example.org/` |
| `repro_fetch_com_2` | `https://example.com/` | hit | `https://example.org/` (wrong) | `https://example.com/` |
| `repro_fetch_org_2` | `https://example.org/` | hit | `https://example.org/` | `https://example.org/` |

1. `derived_cache_entry` stored the rendered title and description from the miss response, which the miss path had framed with that miss `final_url`; `project_cached_response` re-projected and re-framed `text` only.
2. `renderer_version` was 8, so an already stored version-8 entry baked the old URL into its metadata.
3. The two live targets `example.com` and `example.org` carry no meta description, so their live responses carry `description: null`; the description-frame defect is latent there and is exercised by the loopback probe `m062/after-summary.json`, whose page carries both a title and a meta description.

## Change

1. `src/core/fetch.rs` adds hidden, serde/schema-skipped `unframed_title` and `unframed_description` fields on `WebFetchResponse`.
2. `src/core/sanitize.rs` adds `frame_if_sanitized`; `src/fetch/client.rs` produces neutral and rendered parts through `sanitize_field_parts`; `src/fetch/browser/navigate.rs` populates the unframed fields on the browser path.
3. `src/mcp/tools/common.rs` stores URL-neutral title and description in `derived_cache_entry` and `cached_document_response`, and `project_cached_response` re-frames title and description for the hit `final_url` (and re-projects text for HTML documents with a non-empty block list) using the same sanitization/framing helper as the miss path, including `sanitize_output: false`. M070 later closed the remaining non-HTML, empty-block, container-part, and document-identity hit-projection scope; see the reconciliation note below.
4. `src/fetch/cache.rs` bumps the derived-cache `renderer_version` from 8 to 9, invalidating version-8 derived entries; the derived key still excludes the request URL.
5. `architecture/fetch.md` states version 9 and the URL-neutral stored metadata with per-hit framing.
6. Tests: `tests/mcp_tools.rs` adds the two-URL miss/hit sequence and the unsanitized-metadata case; `src/mcp/tools/common.rs` adds the neutral-store and hit-reframe unit tests; `src/fetch/cache/tests.rs` adds the version-8 non-reuse test.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | A live replay of `repro_fetch_com_1` → `repro_fetch_org_1` → `repro_fetch_com_2` returns `id=https://example.com/` on the hit's title and description frames | `m062/after-live/repro_fetch_com_1.json`, `repro_fetch_org_1.json`, `repro_fetch_com_2.json`, and `repro_fetch_org_2.json` record miss title frames naming each own URL and the `repro_fetch_com_2` hit title frame `<<<EXTERNAL_UNTRUSTED field=title id=https://example.com/>>>`. The live `example.com` page has no meta description (`description: null`), so the description frame is proven by the loopback probe `m062/after-summary.json` and by the assertions covering title, description, and text. Met by `shared_derived_entry_frames_each_url_for_title_description_and_text` in `tests/mcp_tools.rs`. |
| 2 | A hit for `example.org` returns `id=https://example.org/` on title, description, and text frames | `m062/after-live/repro_fetch_org_2.json` records title and text frames naming `https://example.org/`; `m062/after-summary.json` records title, description, and text frame ids equal to each hit's own `final_url`. Met by `shared_derived_entry_frames_each_url_for_title_description_and_text` in `tests/mcp_tools.rs` and `cached_document_response_reframes_stored_metadata_for_the_hit_url` in `src/mcp/tools/common/cache_projection.rs`. |
| 3 | Same-URL hit and miss produce equivalent framed content and trust markers | `m062/after-summary.json` records `after_fetch_a_1` (miss) and `after_fetch_a_2` (hit) with identical title/description/text frame ids and `text_framed: true`, `text_sanitized: true`, `text_truncated: false`; the same holds for `after_fetch_b_1`/`after_fetch_b_2`. Met by `shared_derived_entry_frames_each_url_for_title_description_and_text` and `shared_derived_entry_without_sanitization_keeps_unframed_metadata` in `tests/mcp_tools.rs`. |
| 4 | A shared derived entry serves two URLs with no cross-URL frame leakage | The loopback probe runs `a_1` (miss), `b_1` (miss), `a_2` (hit), `b_2` (hit) against two ports serving identical HTML; `after-summary.json` records every response framing its own `final_url` and no response naming the other URL. Met by `shared_derived_entry_frames_each_url_for_title_description_and_text` in `tests/mcp_tools.rs`. |
| 5 | `renderer_version` is 9 and version-8 entries are not reused | `src/fetch/cache.rs` sets `renderer_version: 9`; `architecture/fetch.md` documents it. Met by `cache_derived_does_not_serve_version_8_url_framed_metadata_entries` in `src/fetch/cache/tests.rs` and `derived_cache_entry_stores_url_neutral_title_and_description` in `src/mcp/tools/common/cache_projection.rs`. |
| 6 | The advertised surface is unchanged and `make check` exits 0 | `tests/support/advertised_surface.rs` constants remain `37,502` full bytes (SHA-256 `8625c2a06b099661d1c314795080875799e8c8492c37efb659180855dc52cf91`), `37,492` summed, `22,111` compact, and `15,044` search sum; `m062/focused.log` reports `mcp_tools` 62 passed and `lib fetch::cache` 60 passed. The final gate log `~/eggsearch-evidence/2026-12-14/gate-m062-m069.log` ends `GATE_EXIT: 0`. Met by `full_preset_advertisement_is_byte_identical_to_the_pinned_surface` in `tests/mcp_tool_contract.rs` and `advertised_surface_figures_have_one_source_of_truth` in `tests/static_guards.rs`. |

## After-probe

Live replay (`m062/after-live/`, standard detail, default configuration):

| Probe | Cache | `final_url` | Title frame id | Text frame id | `description` | Trust markers |
|---|---|---|---|---|---|---|
| `repro_fetch_com_1` | miss | `https://example.com/` | `https://example.com/` | `https://example.com/` | null | framed true, sanitized true, truncated false |
| `repro_fetch_org_1` | miss | `https://example.org/` | `https://example.org/` | `https://example.org/` | null | framed true, sanitized true, truncated false |
| `repro_fetch_com_2` | hit | `https://example.com/` | `https://example.com/` | `https://example.com/` | null | framed true, sanitized true, truncated false |
| `repro_fetch_org_2` | hit | `https://example.org/` | `https://example.org/` | `https://example.org/` | null | framed true, sanitized true, truncated false |

Loopback probe (`m062/after-summary.json`, page with title `Shared Derived Title` and meta description `Shared derived description text`, `config.toml` `allow_localhost = true`):

| Probe | Cache | `final_url` | Title / description / text frame ids | Trust markers |
|---|---|---|---|---|
| `after_fetch_a_1` | miss | `http://127.0.0.1:57399/shared` | all `http://127.0.0.1:57399/shared` | framed true, sanitized true, truncated false |
| `after_fetch_b_1` | miss | `http://127.0.0.1:38603/shared` | all `http://127.0.0.1:38603/shared` | framed true, sanitized true, truncated false |
| `after_fetch_a_2` | hit | `http://127.0.0.1:57399/shared` | all `http://127.0.0.1:57399/shared` | framed true, sanitized true, truncated false |
| `after_fetch_b_2` | hit | `http://127.0.0.1:38603/shared` | all `http://127.0.0.1:38603/shared` | framed true, sanitized true, truncated false |

## Measured advertised surface

M062 moves no advertised schema or description byte. The shared constants in `tests/support/advertised_surface.rs` are unchanged by this milestone; the combined M062–M069 movement and ceiling rationale are recorded in `plans/closure/mcp-tool-surface/064-status.md`, `066-status.md`, and `067-status.md`.

## Mutation evidence

Mutation in `src/mcp/tools/common.rs` removed the hit-side title re-framing path (unframed title omitted). The focused test failed at `tests/mcp_tools.rs:2609` with `hit_a title must frame http://127.0.0.1:46293/shared: Shared Derived Title` (`0 passed; 1 failed`). The file was restored byte-identically: SHA-256 before and after `ddecb12e63ea044c4c500b109cc13a74c46e337d8e08598f95d6772192d4d5b7`; mutated SHA-256 `5d77c12896fc3fca0ce9da7a32139c4e6104ee7b1bf62cbbaf5a1db4be4ff3c9`. Raw output: `~/eggsearch-evidence/2026-12-14/m062/mutation.log`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test mcp_tools` | 62 passed, 0 failed |
| `cargo test --locked --all-features --lib fetch::cache` | 60 passed, 0 failed (4,091 filtered) |
| `cargo test --locked --all-features` (full run) | 7,224 tests: 7,192 passed, 0 failed, 32 ignored (`~/eggsearch-evidence/2026-12-14/full-test-all-features.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | `GATE_EXIT: 0` (`~/eggsearch-evidence/2026-12-14/gate-m062-m069.log`) |

Focused log `~/eggsearch-evidence/2026-12-14/m062/focused.log`.

## Migration, security, and documentation

- Migration: bumping `renderer_version` from 8 to 9 invalidates version-8 derived entries; they are regenerated on the next fetch. No wire shape, argument, default, tool, or advertised schema changes. Cache sharing between URLs remains keyed by the URL-free derived key.
- Security: untrusted title and description remain framed with the returning URL through `frame_if_sanitized` and keep the existing sanitization, bounding, and trust markers on both miss and hit paths; no new input, network path, or write.
- Documentation: `architecture/fetch.md` documents `renderer_version` 9 and the neutral stored title/description with per-hit framing; `docs/test-inventory.md` updates measured counts and the `mcp_tools` coverage phrases; `architecture/testing.md` records the suite contract.

## Known limitations

- The live `example.com` and `example.org` responses carry no meta description, so the live replay proves the title and text frames while the description frame is proven by the loopback probe and the integration/unit tests that supply a meta description.
- Derived-cache lookup still requires a raw cache entry per URL, so a second URL with identical body bytes fetches its own raw entry and derives/stores the shared derived entry before hits retrieve it; the probe ordering (`a_1`, `b_1`, `a_2`, `b_2`) and the integration test exercise a shared key overwritten across two URLs and verify per-hit framing. No raw-cache change was made.
- Version-9 invalidation discards all previously stored version-8 derived entries on first use after upgrade; this is the intended migration cost of removing URL-baked metadata.
- The cache format still uses the shared derived key for bodies with identical bytes; if two final URLs ever returned different semantics from identical bytes, framing re-labels title/description (and HTML block-projected text) and does not re-extract content. This matches the plan's stop-condition scope.

## Record reconciliation (M070)

M070 (`plans/closure/mcp-tool-surface/070-status.md`) closes the hit-projection gaps that this record's change item 3 and requirement rows 1-4 left out. On M062, text re-framing covered only HTML documents with a non-empty block list; non-HTML text, empty-block HTML, container parts and their character counts, container and PDF identity, serialized chunk IDs, and addressed `doc_id` were not reprojected or recomputed for the hit URL. The statements above are qualified accordingly; M062 remains `closed` and its measured figures are unchanged. The two cited unit tests now live in `src/mcp/tools/common/cache_projection.rs` after the M070 module split, and the citations point to their current location; M070 also moves `renderer_version` from 9 to 10 and adds version-9 invalidation.

## Recommendation

Close M062. Cache hits now frame title, description, and text with the URL the hit returns, version-9 derived entries store URL-neutral metadata, version-8 entries are not reused, and the focused, mutation, full-suite, surface, and gate evidence pass.
