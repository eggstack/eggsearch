# M010 — Explicit-Request Fidelity: Dropped Links, Unmet Excerpt Demand, Silent Local Search, and the Item Window: Closure

Status: closed
Date: 2026-12-06
Baseline: `90406a7` on `release/v0.4.5`
Plan: `plans/implementation/mcp-tool-surface/010-explicit-request-fidelity-links-excerpts-local-and-fetch-window.md`
Implementation commit: `38f0633` (shared with the M009 implementation; see Deviations)
Live evidence: `~/eggsearch-evidence/2026-12-06/agent-trial-r4/` (baseline), `~/eggsearch-evidence/2026-12-06/agent-trial-r5/` (re-take, `step2`, `step3`, `step4`, `step7`, `step8`, `step11`)

M007 and M008 stay `closed`. No M007 or M008 acceptance criterion is withdrawn, and neither
closure record is edited by this milestone.

## Delivered

| WP | Change | Files |
|---|---|---|
| WP1 | The compact projection keeps an explicitly requested link list. The per-item `include_links` request is threaded into the projection through the item's `links_seen` field: when the request asked for links, the projection keeps up to the shared `MAX_LINKS` cap, sets `links_truncated` when the cap clipped the list, and does not set `links_omitted_in_compact`. When the request did not ask for links, the omission and its marker are unchanged. The link cap, the sort order, and the standard-detail projection are unchanged. | `src/mcp/projection.rs:1213-1237`; `tests/mcp_projection.rs:677` |
| WP2 | An unmet excerpt demand is reported. After aggregation, when `excerpt_count > 0` and no admitted card carries excerpts, the adapter publishes `web_search_excerpts_unavailable: excerpt demand was requested but no selected provider returned excerpts; snippets remain the only bounded passage text`. The search still succeeds, `excerpt_economy` is unchanged, and no provider capability flag was added. The warning is absent when at least one card carries excerpts. | `src/meta/adapter/web.rs:459`; `tests/web_search_integration.rs:465`, `:491` |
| WP3 | An unavailable local workspace is reported. When `include_local` is requested and no enabled local backend exists, the repository adapter publishes `local_workspace_unavailable: no enabled local workspace backend; configure [local] enabled and roots to search the working tree`. The remote search still succeeds and its results stay valid. | `src/meta/adapter/repo.rs:302`; `tests/mcp_tool_contract.rs:1221` |
| WP4 | The request item window has its own classification. `WarningCode::FetchItemsWindowed` (`fetch_items_windowed`) reports a window that omitted items, and `WarningCode::FetchOffsetPastEnd` (`fetch_offset_past_end`) reports an offset at or past the item total and names the valid range. Neither case reuses `fetch_content_truncated`, which keeps its page-text and brief-projection meaning. The prefix classifier maps the window marker to the new code, and the request-level `offset` and `limit` keep the zero-based half-open convention with `item_from`, `item_to`, and `item_total`. | `src/core/warning.rs:112-114`, `:281-282`, `:383-384`; `src/core/warning/prefixes.rs:208-211`, `:325-336`; `src/mcp/tools/batch_fetch.rs:10`, `:301-309`; `tests/mcp_tool_contract.rs:1194`; `tests/web_search_integration.rs:524` |
| WP5 | The focused suites, the canonical gate, the live probe re-take, the test inventory, and this closure record. | `tests/web_fetch_integration.rs`; `tests/web_search_integration.rs`; `tests/repo_workflow.rs`; `tests/mcp_tool_contract.rs`; `docs/tool-matrix.md`; `architecture/fetch.md`; `architecture/mcp.md`; `docs/config.md`; `plans/closure/mcp-tool-surface/010-status.md`; `plans/registry.md`; `plans/subsystems/mcp-tool-surface-corrective-addendum.md` |

The compact default, the link cap, the excerpt cap, the local indexing, matching, scoring, and trust
rules, the `fetch` item shapes, and the transport safety rules are unchanged. No new tool, alias,
advertised argument, provider, preset, config key, or default was added.

## Requirement-to-evidence matrix

The row numbers are the plan's F1–F4; each defect the plan names has its own row.

| # | Defect | Requirement | Negative control | Live evidence |
|---|---|---|---|---|
| F1 | `include_links: true` is dropped by the compact projection | Compact honors an explicit `include_links: true` with a bounded link list and no `links_omitted_in_compact`; compact without it still omits links; `standard` is unchanged | `compact_keeps_explicitly_requested_links_with_shared_bound` fails for its named reason when the compact branch ignores the request; the standard-detail fixture is the unchanged control | `50-links-compact`: 3,416 B → 7,473 B, `links: null` → 35 links, `links_omitted_in_compact: true` → absent; `51-links-standard`: 7,709 B unchanged with 35 links |
| F2 | `excerpt_count` is inert on every keyless provider | `excerpt_count > 0` on a keyless install emits `web_search_excerpts_unavailable` and stays `isError: false`; a provider that returns excerpts does not warn | `web_search_warns_when_excerpt_demand_is_unmet` and `web_search_returns_requested_excerpts_without_unavailable_warning` are the paired fixtures | `06-web-search-controlled`: 8,421 B → 8,883 B, `isError: false` unchanged, `web_search_excerpts_unavailable` added to the warning list; the final re-take reports 8,521 B with the same four warnings and the same `isError: false` |
| F3 | `include_local: true` is ignored with no local backend | `include_local: true` without an enabled backend emits `local_workspace_unavailable`; a configured workspace still returns local results | `requested_local_search_warns_when_default_setup_has_no_backend` is the default-setup fixture; the configured-workspace path is covered by the local-workspace suites | `05-repo-search-local`: 34,324 B → 33,859 B, `local_workspace_unavailable` added, the remote groups and the other four warnings unchanged; the final re-take reports 32,561 B with the same `mode: "repo_metasearch"`, the same seven warnings, and `local_workspace_unavailable` first |
| F4 | The item window reports itself as content truncation, and a past-end page succeeds silently | A windowed request emits `fetch_items_windowed`; a past-end offset emits `fetch_offset_past_end`; neither emits `fetch_content_truncated`; clipped text still does | `item_window_warning_codes_have_stable_wire_names_and_prefix_classification` pins both wire names and their prefix classification; `batch_fetch_window_warnings_distinguish_item_omission_from_past_end` separates the two cases | `31-fetch-offset`: 662 B → 655 B, `batch_item_count_truncated: requested 1 items, processing 0 from index 1` → `fetch_offset_past_end: offset 3 is at or past the end; valid item index range is [0, 1)`; `35`–`37`: `fetch_items_windowed: returned item range [0, 1)`, `[1, 2)`, `[2, 3)`; `38`: `fetch_offset_past_end: offset 9 is at or past the end; valid item index range is [0, 3)` |

## Regression tests

- `mcp_projection::compact_keeps_explicitly_requested_links_with_shared_bound`
- `web_search_integration::web_search_warns_when_excerpt_demand_is_unmet`
- `web_search_integration::web_search_returns_requested_excerpts_without_unavailable_warning`
- `web_search_integration::batch_fetch_window_warnings_distinguish_item_omission_from_past_end`
- `mcp_tool_contract::item_window_warning_codes_have_stable_wire_names_and_prefix_classification`
- `mcp_tool_contract::requested_local_search_warns_when_default_setup_has_no_backend`

## Verification

`make check` exits 0 on the candidate. The gate runs `cargo fmt --check`,
`cargo clippy --locked --all-targets --all-features -- -D warnings`,
`cargo check --locked --no-default-features`, the two feature-off parity suites, the full
`cargo test --locked --all-features` run (101 test binaries, 2,835 passed, 0 failed, 31 ignored),
`repo-hygiene: ok`, `dependency-policy-check: ok`, `packaged-assets: ok`, and
`planning-consistency: ok`.

The focused suites on the candidate are `mcp_projection` 48 passed, `web_search_integration`
82 passed, `web_fetch_integration` 166 passed and 1 ignored, `mcp_tool_contract` 29 passed, and
`repo_workflow` 113 passed.


The `tools/list` surface was byte-identical to the M008 baseline through the M010 change: 9 tools,
32,862 bytes, sha256
`3a43c6c70ebf343d37fcf38a4952fa5dadb8a89bb11fd102df11d4765739270f`, in the baseline
`list/tools_list.json` and in the M010 re-take (`agent-trial-r5/step2`, `step3`, `step4`, `step7`,
`step8`, `step11`). The M011 change that followed moved the surface to 33,994 bytes under its own
measured budget, so the same files were re-taken against the final candidate and now report
`surface_bytes=33994` with sha256
`485d34d3f2bb459f0013470c8ea2277c1d01eb8cfd1f64a6ea675ff86730c754`. Every deterministic M010 probe
is byte-identical between the two runs; the two live-network probes report different payload sizes
because their result content is live, and every fact this record cites is unchanged.

No predecessor closure record changed status.

## Live before and after

Probes were re-taken with the retained driver and call files against a default-features debug build.
Sizes are response payload bytes.

| Probe | M008 baseline (`agent-trial-r4`) | M010 re-take (`agent-trial-r5`) |
|---|---|---|
| `50-links-compact` (compact, `include_links: true`) | 3,416 B; `links_seen: 35`; `links: null`; `links_omitted_in_compact: true` | 7,473 B; `links_seen: 35`; `links`: 35 entries; no `links_omitted_in_compact`; no `links_truncated` |
| `51-links-standard` (same request, `standard`) | 7,709 B; 35 links | 7,709 B; 35 links; byte-identical |
| `06-web-search-controlled` (`excerpt_count: 2`) | 8,421 B; `isError: false`; three warnings | 8,883 B; `isError: false`; four warnings, the fourth is `web_search_excerpts_unavailable` |
| `05-repo-search-local` (`include_local: true`) | 34,324 B; `mode: "repo_metasearch"`; four warnings, none about the local workspace | 33,859 B; same `mode` and same remote groups; `local_workspace_unavailable` added as the first warning |
| `31-fetch-offset` (one web item, `offset: 3, limit: 2`) | 662 B; `item_from: 1`, `item_to: 1`, `item_total: 1`; `batch_item_count_truncated: requested 1 items, processing 0 from index 1 (batch_max_items=8)` | 655 B; same window keys; `fetch_offset_past_end: offset 3 is at or past the end; valid item index range is [0, 1)` |
| `35-fetch-win-o0-l1` (three items, `offset: 0, limit: 1`) | 2,726 B; `batch_item_count_truncated: requested 3 items, processing 1 from index 0` | 2,683 B; `fetch_items_windowed: returned item range [0, 1) from 3 request items` |
| `36-fetch-win-o1-l1` | 2,726 B; `batch_item_count_truncated: requested 3 items, processing 1 from index 1` | 2,683 B; `fetch_items_windowed: returned item range [1, 2) from 3 request items` |
| `37-fetch-win-o2-l1` | 2,710 B; `batch_item_count_truncated: requested 3 items, processing 1 from index 2` | 2,667 B; `fetch_items_windowed: returned item range [2, 3) from 3 request items` |
| `38-fetch-win-o9` (three items, `offset: 9`) | 662 B; `batch_item_count_truncated: requested 3 items, processing 0 from index 3` | 655 B; `fetch_offset_past_end: offset 9 is at or past the end; valid item index range is [0, 3)` |

The enum-validation envelopes are unchanged by this milestone and are the negative controls for the
window and detail classifications: `28-repo-search-bad-enums` (582 B), `30-detail-nonsense` (336 B),
and `34-symbol-no-query` (285 B) are byte-identical between the baseline and the re-take.

## Measured caveats

**The compact link response grew by 4,057 bytes.** `50-links-compact` went from 3,416 B to 7,473 B
because the response now carries the 35 links the caller asked for. That is the intended correction and
the plan accepts it, but it is a real context cost on the compact path and is recorded here so the
trade-off is visible.

**The local-workspace warning fires on the default configuration, which is the point.** `include_local`
is opt-in configuration, so a default install that asks for local evidence now says so instead of
silently returning remote evidence. The warning names the configuration keys to set.

**The excerpt warning is response-derived.** A provider that supports excerpts but returns none for a
particular query also triggers it; the message says no selected provider returned excerpts, which
remains true.

**The item-level `offset` and the request-level `offset` are different things.** The request-level
`offset` is a zero-based half-open window over `items`; the item-level `offset` is a character offset
into a web document and is documented separately. The window keys `item_from`, `item_to`, and
`item_total` describe the request-level window only.

## Deviations from the plan wording

- **The M010 implementation landed in the same commit as the M009 implementation** (`38f0633`). The two
  plans touch the same files (`src/mcp/projection.rs`, `src/core/warning.rs`,
  `src/core/warning/prefixes.rs`, `src/mcp/tools/batch_fetch.rs`, `src/meta/adapter/web.rs`,
  `src/meta/adapter/repo.rs`), so the two change sets were staged together and committed as one. The
  M010 plan status flip is its own commit (`cee953d`), and this record names `38f0633` as the
  implementation commit. The M009 closure record records the same deviation.
- **WP1 threads the request through the payload, not through the projection's argument.** The compact
  projection reads the item's `links_seen` field to decide whether links were requested, instead of a
  new projection argument. The equivalence is exact: `links_seen` is set only on the code path that
  extracted links for a request that asked for them (`src/core/fetch.rs:444-448`,
  `src/fetch/client.rs:1839-1843`, `src/fetch/browser/navigate.rs:886-890`), and the cap is the same
  `MAX_LINKS` the standard path uses.
- **WP4's "always include `item_from`, `item_to`, and `item_total` for a windowed request" needed no new
  code.** The three keys were already present on the batch response for every request; the milestone
  classifies them and documents the zero-based half-open convention instead of adding them.
- **The M011 description work landed after this milestone.** The plan expected the `include_local`
  opt-in sentence and the `offset`/`limit` descriptions with M011, which owns the schema budget. They
  shipped there, on the same branch, and this record does not restate M011's figures.

## Known limitations

- Link retention in compact is capped. A caller that needs every link must use `response_detail:
  "standard"`.
- `include_local` stays a best-effort enrichment. A configured but empty workspace can still return no
  local results.
- The excerpt warning names no provider. It says that no selected provider returned excerpts, and it
  does not say which providers were selected.
- A past-end window returns an empty page rather than an error, so pagination terminates predictably.
  A caller that treats an empty `results` array as a failure must read the warning.
- The warning prefix classifier maps a message that begins with the window marker to
  `fetch_items_windowed`. A provider message that happens to start with the same text would be
  classified the same way; the marker is a crate-internal constant.

## Unresolved findings, by severity

- None blocking, and none that regress a delivered requirement.
- Low: the compact link response grew by 4,057 bytes for a request that asks for links. A caller that
  wants the links count but not the links themselves has no cheaper form.
- Low: the item window and the item-level character offset share the word `offset` in the request
  schema. They are documented separately.

## Recommendation

closed. The four defects the plan names are corrected, the focused suites and `make check` are green
on the candidate, the `tools/list` surface stayed byte-identical through this milestone,
`check-planning-consistency.py` passes, and no predecessor closure record changed status.

## Status rule

M010 closes by recording the candidate here and flipping the plan, the corrective addendum, and the
registry to `closed` in the same change. M007 and M008 stay `closed` with their records untouched, M005
stays `ready` and unstarted, M009 and M011 close on their own records, and the corrective addendum
stays `active`.
