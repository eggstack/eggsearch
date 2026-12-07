# M012 — Fetch Retrieval Truth: Sitemap Read Truncation and Character-Budget Degradation: Closure

Status: closed
Date: 2026-12-07
Baseline: `49139fd` on `release/v0.4.5` (the r7 trial tree)
Candidate: `3286e0a` (the closure-candidate tree). The r8 re-take ran against the debug binary built from the production code at `843151b`; every commit after it (`ace6aad`, `55a1db3`, `2387c5c`, `8182666`, `aeda292`, `c71d56a`, `040b3c7`, `3286e0a`) changes only documentation, tests, or measured pins, never production behaviour.
Plan: `plans/implementation/mcp-tool-surface/012-fetch-truth-sitemap-read-truncation-and-character-budget.md`
Implementation commits: `0867051`, `c96f3f2`, `7863705`, `9095961`, `43110c2`; follow-ups `8182666`, `aeda292`, `843151b`, `c71d56a`, `2387c5c`.
Live evidence: `~/eggsearch-evidence/2026-12-06/agent-trial-r7/` (baseline) and `~/eggsearch-evidence/2026-12-06/agent-trial-r8/` (candidate re-take). The named JSON files below are retained alongside their text counterparts.

M009, M010, and M011 remain `closed`; none is reopened or withdrawn.

## Delivered

| WP | Change | Files / evidence |
|---|---|---|
| WP1 | A sitemap read cut is reported with `empty_state_reason: sitemap_read_truncated`, `counts.sitemap_documents_truncated`, and a warning naming the 64 KiB cap. Existing sitemap bounds and scope behavior are unchanged. | `src/fetch/site_map.rs`; `src/mcp/tools/batch_fetch_item.rs`; `tests/site_map.rs:872-878` |
| WP2 | The budget ladder shortens content before dropping envelope fields and records `content_truncated_to_budget`; a successful item is not converted to an empty success. | `src/mcp/projection/content_budget.rs`; `src/mcp/tools/batch_fetch_budget.rs`; `tests/batch_fetch_retrieval.rs:726-767` |
| WP3 | Requested links are charged to the item budget; a budget cut is distinguished by `links_truncated_reason: budget`. `MAX_LINKS` remains the hard ceiling. | `src/mcp/tools/batch_fetch_item.rs`; `tests/web_fetch_integration.rs:2326-2360` |
| WP4 | A total budget below the measured per-item minimum fails before dispatch with `invalid_semantic_value`, `field: max_total_chars`, and the accepted minimum. | `src/mcp/tools/batch_fetch.rs`; `tests/mcp_tools.rs:1365-1377`; `tests/batch_fetch_retrieval.rs:747` |
| WP5 | Focused regressions, final gate, retained r8 probes, docs, inventory, and this record. | `docs/tool-matrix.md`; `architecture/fetch.md`; `docs/config.md`; `docs/test-inventory.md`; `plans/closure/mcp-tool-surface/012-status.md` |

## Requirement-to-evidence matrix

| # | Requirement | Regression / negative control | Live evidence |
|---|---|---|---|
| F1 | A cut sitemap cannot return the bare scoped inventory without a reason and warning. | `tests/site_map.rs:872-904` asserts the reason, cut count, 64 KiB warning, and no-cut control. | `05-fetch-site`: `empty_state_reason` absent before; after `sitemap_read_truncated`, `sitemap_documents_truncated: 7`, and the cap warning. |
| F2 | Content is shortened before it is removed, and requested links consume the caller's budget. | `tests/batch_fetch_retrieval.rs:726-767` covers content retention and the floor; `tests/web_fetch_integration.rs:2326-2360` covers budget and hard-link cuts. | `22` distinguishes a budget cut; `23` and `42` retain content with `content_truncated_to_budget`; `37` is the no-links control. |
| WP4 | A below-floor aggregate budget is a validation error, not a successful empty result. | `tests/mcp_tools.rs:1365-1377` asserts the error field; `tests/batch_fetch_retrieval.rs:747` asserts the below-floor rejection. | `floor-default-1000.txt` reports `invalid_semantic_value`, `field: max_total_chars`, and `at least 1489 Unicode scalar characters`; `38` remains an omission at 1,500, as do the direct 1,500 requests at all three detail levels. |
| WP5 | The candidate passes the canonical gate and the plan's probe set is retained. | Final gate log and the focused suite results below. | All seven assigned r8 probes are compared in the next table. |

## Regression tests

Counts are from the final all-features run in the gate log; ignored tests are shown separately.

| Suite | Result |
|---|---|
| Library unit tests, including `src/mcp/tools/tests.rs` | 4,054 passed |
| `tests/site_map.rs` | 18 passed |
| `tests/batch_fetch_retrieval.rs` | 39 passed |
| `tests/web_fetch_integration.rs` | 169 passed, 1 ignored |
| `tests/mcp_tools.rs` | 46 passed |
| `tests/research_workflow.rs` | 142 passed |
| `tests/security_workflow.rs` | 24 passed |

`9095961` updates the degradation-ladder assertions to the M012 order. `8182666` moves the workflow budget fixtures above the new floor; `aeda292` gates the container-parts budget test on `documents`; `c71d56a` refreshes per-suite counts in the inventory.

## Verification

- The final re-run log `/tmp/mcode-check-m012-m013-final.log` ends with `GATE_EXIT:0`. This is the final gate result; the earlier stale-pin attempt is not used as the result.
- The same log records 3/3 feature-off `documents` tests and 1/1 no-default `mcp_schema_slimming` build-variant test passing, then the 4,054-test all-features library run and integration suites above.
- `python3 packaging/check-planning-consistency.py`: passed after both closure records were written.
- `tools/list` is not byte-identical to the M012 baseline on the combined candidate because M013 WP3 remeasured the shared surface. That supersession and the unchanged ceilings are recorded below; M012 itself adds no tool or argument.

## Live before and after

The before/after values below come from each named JSON response in r7 and r8; summary fields are not inferred from timing.

| Probe | Before (r7) | After (r8) |
|---|---|---|
| `05-fetch-site` (`out/05-fetch-site.json`) | `site_map.truncated: true`, one URL, `sitemap_documents_seen: 8`, `sitemap_entries_seen: 317`; no `empty_state_reason`. | Same one-URL scoped result and 317 entries; `empty_state_reason: sitemap_read_truncated`, `sitemap_documents_truncated: 7`, and a warning naming the 64 KiB cap. |
| `22-fetch-item-maxchars-links` (`out2/22-fetch-item-maxchars-links.json`) | `max_chars: 800`, `include_links: true`; 8,298 `chars_returned`, 17,578 `payload_chars`, 100 links; no budget reason. | 1,130 `chars_returned`, 2,721 `payload_chars`, zero links returned, `links_truncated: true`, `links_truncated_reason: budget`. |
| `23-fetch-total-budget` (`out2/23-fetch-total-budget.json`) | With `max_total_chars: 3000`, first item succeeds after dropping `document`, `links`, `title`, and `text`; the second item is omitted. | Same two-item accounting and 3,000 payload budget; first item reports only `content_truncated_to_budget` and remains successful, second is still omitted. First-item `chars_returned`: 1,984 → 1,674. |
| `33-site-subdomains` (`out3/33-site-subdomains.json`) | Root scope (`scope: null`), 10 URLs, 43 sitemap entries from 2 documents; no cut counter. | Same scope, URL count, entries, and documents; `counts.sitemap_documents_truncated: 1` now discloses the cut. |
| `37-fetch-cap-no-links` (`out4/37-fetch-cap-no-links.json`) | `max_chars: 800`; `truncated: false`, `links_truncated: false`, 1,130 `chars_returned`, 3,349 `payload_chars`. | Same no-links outcome and 1,130 chars; `truncated: false`, `links_truncated: false`, 3,326 `payload_chars`. |
| `38-fetch-cap-total` (`out4/38-fetch-cap-total.json`) | `max_total_chars: 1500`; `isError: false`, item omitted with `batch_total_budget_exhausted`, zero payload. | Byte-shape and outcome unchanged: same omission, error code, and zero payload. |
| `42-fetch-total-5000` (`out5/42-fetch-total-5000.json`) | `max_total_chars: 5000`; `degraded_fields: [document, title, text]`, 4,249 `chars_returned`, 5,000 payload chars. | 5,000 payload chars; content remains with `degraded_fields: [content_truncated_to_budget]`, 2,784 `chars_returned`. |

## Measured caveats

- `floor-default-1000.txt` is the direct floor evidence: a 1,000-character request is rejected with the reported 1,489-Unicode-scalar lower-bound estimate, not the item's minimum. `floor-default-1500.txt`, `floor-standard-1500.txt`, and `floor-diagnostic-1500.txt` all remain on the item-omission path. Probe 38 is therefore not treated as a floor-check failure: 1,500 is above that lower-bound estimate for the resolved request, while the item still does not fit the aggregate budget.
- The brief's research-workflow range begins at 1,298, but the committed `8182666` workflow fixture verifies 1,304 and rejects 1,303; it does not verify 1,298. This record uses only the verified pair and does not claim a 1,298 floor.
- The 3,349 → 3,326 payload difference in probe 37 is not treated as a contract change: the measured no-links flags and returned character count are unchanged.

## Deviations from the plan wording

- The plan's `tools/list`-unchanged acceptance describes M012 in isolation. M013 WP3 subsequently changed the shared advertised surface; the final measured `tools/list` payload is 33,906 bytes, within the unchanged 34,062-byte ceiling, and the all-tool-definitions total is 33,896 bytes, within the unchanged 34,052-byte ceiling. The M012 implementation introduced no schema or tool change.
- The ladder order required follow-up edits in `src/mcp/tools/tests.rs`, `tests/batch_fetch_retrieval.rs`, and the statements in `plans/closure/agentic-retrieval-integrity/039-status.md` and `047-status.md`. `9095961` updates these without changing either older closure status.
- `src/mcp/projection.rs` crossed the ordinary 1,600-line ceiling during WP3; `43110c2` moved the fitter into `src/mcp/projection/content_budget.rs` rather than adding a size ratchet.
- `8182666` adjusts workflow fixtures to the measured floor; `aeda292` feature-gates the container-parts test after its feature-off failure. These are test-harness corrections, not changes to the acceptance boundary.

## Known limitations

- The sitemap read bounds are unchanged; a cut is disclosed, not retried or expanded.
- The minimum projected payload depends on the resolved request detail and item shape. Passing the upfront floor does not guarantee that a complete item fits a caller's aggregate budget; later items can still be omitted with `batch_total_budget_exhausted`.
- A link list may be shortened or omitted when the caller's budget is tight; the budget reason is the machine-readable distinction from the hard `MAX_LINKS` ceiling.

## Unresolved findings, by severity

- None blocking.
- Low: the `1,298` figure stated in the brief has no confirming value in the committed workflow fixture examined here; it is intentionally not used as evidence.

## Recommendation

closed. The sitemap cut is disclosed, content is shortened before being dropped, requested links are charged to the budget, and a sub-floor request is rejected. The named probes, focused suites, final `GATE_EXIT:0`, and planning-consistency check support closure. The shared-surface change is attributed to M013 rather than misreported as an unchanged final surface.

## Status rule

M012 closes by recording this candidate and flipping the M012 plan, corrective addendum, and registry entry to `closed` in the parent closure change. M013 is recorded in its own status file in that change. M009, M010, and M011 remain `closed`; no predecessor acceptance is withdrawn.