# M013 — Cross-Tool Surface Consistency: Warning Shape, Repair Metadata, Cutoff Schema, and Span Enums: Closure

Status: closed
Date: 2026-12-07
Baseline: `49139fd` on `release/v0.4.5` (the r7 trial tree)
Candidate: `3286e0a` (the closure-candidate tree). The r8 re-take ran against the debug binary built from the production code at `843151b`; every commit after it (`ace6aad`, `55a1db3`, `2387c5c`, `8182666`, `aeda292`, `c71d56a`, `040b3c7`, `3286e0a`) changes only documentation, tests, or measured pins, never production behaviour.
Plan: `plans/implementation/mcp-tool-surface/013-cross-tool-warning-shape-repair-metadata-and-schema-descriptions.md`
Implementation commits: `79bb1b7`, `7b46be8`, `b21b3be`, `def7f78`, `843151b`; measured follow-ups `040b3c7`, `3286e0a`, `c71d56a`, `2387c5c`.
Live evidence: `~/eggsearch-evidence/2026-12-06/agent-trial-r7/` (baseline) and `~/eggsearch-evidence/2026-12-06/agent-trial-r8/` (candidate re-take). The named JSON files below are retained alongside their text counterparts.

M007, M008, and M011 remain `closed`; none is reopened or withdrawn.

## Delivered

| WP | Change | Files / evidence |
|---|---|---|
| WP1 | `web_search.warnings` now uses `{message, provider_id}` objects, matching `repo_search`, `research_search`, and `security_search`; `structured_warnings` remains the typed view. Fetch-family warning strings are unchanged. | `src/mcp/tools/web_search.rs`; `tests/web_search_integration.rs`; `tests/mcp_tool_contract.rs:1283+` |
| WP2 | Error repairs name the caller-controlled field and include the known accepted vocabulary, including `intent`, `cutoff_override.precision`, `date_range`/`freshness`, and the legacy `urls` item forms. | MCP tool validation paths; `tests/mcp_tools.rs:115-167` |
| WP3 | The advertised `cutoff_override` object and fields are described; `precision` is constrained to `day`, `month`, `year`, or `unknown`. The measured surface remains within the existing ceilings. | `src/mcp/tool_contract.rs`; `src/mcp/server.rs`; `tests/mcp_schema_slimming.rs:466-568` |
| WP4 | `code_span.confidence` and `code_span.selection_kind` serialize in snake_case like `selected_span`; a cold `cache_only` miss carries one code prefix. | `tests/web_fetch_integration.rs:3831-3895`; `docs/tool-matrix.md`; release notes |
| WP5 | Focused regressions, final gate, retained r8 probes, docs, inventory, and this record. | `docs/tool-matrix.md`; `architecture/mcp.md`; `docs/knowledge-delta-cutoffs.md`; `docs/test-inventory.md`; `plans/closure/mcp-tool-surface/013-status.md` |

## Requirement-to-evidence matrix

| # | Requirement | Regression / negative control | Live evidence |
|---|---|---|---|
| F1 | The four search tools use one object warning shape; fetch and repo-fetch retain their established string view. | `tests/mcp_tool_contract.rs:1283+` checks all four search tools; `tests/web_search_integration.rs` covers provider dedup and compact projection. | `01` and `24` change `web_search.warnings` from strings to objects; `09`, `13`, `14`, and `26` show object entries with `message` and `provider_id`; `12` keeps the repo-fetch string. |
| F2 | Known validation errors name the field to change and publish the accepted values. | `tests/mcp_tools.rs:115-167` checks field and repair metadata for intent, precision, and mutually exclusive date/freshness; the `urls` alias shape is covered by the same suite. | `08`, `21`, `32`, and `39` report the field and accepted values after the repair. |
| F3 | The advertised cutoff override includes its date format and precision vocabulary. | `tests/mcp_schema_slimming.rs:466-568` pins the schema and full-surface SHA; valid/invalid precision cases are covered by `tests/mcp_tools.rs`. | `21` returns the precision vocabulary in repair metadata; the r8 measured surface is recorded below. |
| F4 | `code_span` enum values match `selected_span`, not only in spelling case. | `tests/web_fetch_integration.rs:3831-3850` compares the two fields. | `12` changes `Unknown` / `WholeFileBounded` to `unknown` / `whole_file_bounded`, matching `selected_span`. |
| F5 | A cold `cache_only` miss has one `cache_only_miss:` prefix and keeps the error code. | `tests/web_fetch_integration.rs:3881-3895` asserts one prefix and unchanged code. | `27` changes the error message from two prefixes to one; `code` remains `cache_only_miss`. |

## Regression tests

Counts are from the final all-features run in the gate log; ignored tests are shown separately.

| Suite | Result |
|---|---|
| Library unit tests | 4,054 passed |
| `tests/web_search_integration.rs` | 83 passed |
| `tests/mcp_tool_contract.rs` | 30 passed |
| `tests/mcp_tools.rs` | 46 passed |
| `tests/mcp_schema_slimming.rs` | 31 passed |
| `tests/web_fetch_integration.rs` | 169 passed, 1 ignored |
| `tests/evidence_contract.rs` | 14 passed |
| `tests/mcp_projection.rs` | 48 passed |

`843151b` repins the measured advertisement after WP3; `c71d56a` refreshes the per-suite inventory. The pin and documentation follow-ups are included in the measured figures below.

## Verification

- The final re-run log `/tmp/mcode-check-m012-m013-final.log` ends with `GATE_EXIT:0`. This is the final gate result; the earlier stale-pin attempt is not used as the result.
- `tests/mcp_schema_slimming.rs` pins 33,906 full-profile bytes and SHA-256 `59de928706c82a5ba42559639dccdfd423e203856f8df2a89d183f5372f8413f`; r8 `out/summary.json` independently reports the same size and SHA for `tools.surface_bytes` and `tools.surface_sha256`.
- Full-profile advertisement fingerprint: `b5745252c85075cb` → `d8d41e67b0149bec`. Compact-profile fingerprint: `740b13082e47d09e` → `8f15f194d7814f3c`; compact size: 22,110 → 21,746 bytes.
- The unchanged limits are full `tools/list` ≤34,062 bytes, all tool definitions ≤34,052 bytes, and compact <22,114 bytes. The final full `tools/list` payload of 33,906 bytes is 156 bytes under its own 34,062-byte ceiling and 1,044 bytes above the 32,862-byte baseline; the all-tool-definitions total of 33,896 bytes (measured by `tests/tool_surface_live.rs`) is 156 bytes under the separate 34,052-byte ceiling.
- `python3 packaging/check-planning-consistency.py`: passed after both closure records were written.

## Live before and after

| Probe | Before (r7) | After (r8) |
|---|---|---|
| `01-web-search-basic` (`out/01-web-search-basic.json`) | `warnings` is a two-string array. | `warnings` is a two-object array with `message` and `provider_id`; the provider event differs (timeout before, blocked provider after). |
| `08-batch-fetch-alias` (`out/08-batch-fetch-alias.json`) | `invalid_request`, `field: urls`; no accepted values in the repair. | Same error and field; `accepted` lists the web, repo, and site item-object forms. |
| `09-repo-search` (`out/09-repo-search.json`) | Six `warnings` objects with `message` and `provider_id`. | Seven objects with the same shape; a blocked-provider warning appears in this run. |
| `12-repo-fetch-alias` (`out/12-repo-fetch-alias.json`) | One string warning; `code_span.confidence: Unknown`, `selection_kind: WholeFileBounded`, unlike `selected_span`'s lowercase values. | Same string-warning view; `code_span` values are `unknown` and `whole_file_bounded`, matching `selected_span`. |
| `13-research-search` (`out/13-research-search.json`) | Two warning objects (`message`, `provider_id`). | One warning object with the same shape; the provider/deadline facts differ. |
| `14-security-search` (`out/14-security-search.json`) | Four warning objects with `message` and `provider_id`. | Three objects with that shape; provider parse failures differ between runs. |
| `21-kb-cutoff-bogus` (`out2/21-kb-cutoff-bogus.json`) | `invalid_semantic_value`; no `field`; empty `repair.accepted`. | `field: cutoff_override.precision`; accepted `day`, `month`, `year`, `unknown`. |
| `24-web-search-brief` (`out2/24-web-search-brief.json`) | Two-string `warnings` array. | One-object array with `message` and `provider_id`. |
| `26-repo-search-local` (`out2/26-repo-search-local.json`) | Five warning objects; local warning has `provider_id: local_workspace`. | Six objects with the same shape and local provider ID; a cooldown warning is additional. |
| `27-fetch-cache-only` (`out2/27-fetch-cache-only.json`) | Error text repeats `cache_only_miss:` twice. | Error text has one prefix; the item error code remains `cache_only_miss`. |
| `32-web-search-knobs` (`out3/32-web-search-knobs.json`) | `invalid_request`, `field: intent`; no accepted vocabulary in the repair. | Same code and field; accepted `web`, `docs`, `code`, `issues`, `releases`, `security`, `news`. |
| `39-fetch-valid-knobs` (`out4/39-fetch-valid-knobs.json`) | `field: query`, accepted `non-empty query`, although the error is the date-range/freshness conflict. | `field: date_range`, accepted `date_range` and `freshness`. The retained payload's `tool` is `web_search` despite the `fetch` filename. |

## Measured caveats

- The r7 and r8 live provider outcomes are not deterministic; the wire-shape comparison is about the `warnings` element type and fields, not identical warning text or provider results.
- The brief says the trial harness SHA uses a different serialization from the test pin. The retained r8 `out/summary.json` reports `surface_sha256` equal to the exact test pin in `tests/mcp_schema_slimming.rs`. The evidence does not support two different SHA values, so both source labels are recorded without claiming a serialization difference.
- `39-fetch-valid-knobs.json` is named as a fetch probe but its recorded `tool` is `web_search`; the table reports the observed tool and error rather than inferring from the filename.

## Deviations from the plan wording

- WP3 moved the combined advertised surface from 33,994 bytes (SHA-256 `485d34d3f2bb459f0013470c8ea2277c1d01eb8cfd1f64a6ea675ff86730c754`) to 33,906 bytes (SHA-256 `59de928706c82a5ba42559639dccdfd423e203856f8df2a89d183f5372f8413f`). This is an 88-byte / 22-estimated-token decrease after the cutoff descriptions and related description wording were measured; it is not a raised budget.
- `040b3c7` re-pins the live-surface delta from −44,095 bytes / −11,024 estimated tokens to −44,183 bytes / −11,046 estimated tokens after that −88-byte / −22-token change. `3286e0a` corrects the `docs/tool-matrix.md` figures and fingerprints to the final measurement.
- The shared `843151b` test-pin update is required by the M013 WP3 surface change. M012's unchanged-`tools/list` wording applies to M012 in isolation and is superseded by this measured M013 change; the 34,052-byte ceiling itself did not move.
- The probe's r8 summary and the test pin agree on the SHA value, contrary to the brief's serialization distinction; the same value is attributed to each source rather than inventing a second measurement.

## Known limitations

- Provider warning text and count vary with upstream availability; callers should rely on the object shape and provider field, not a fixed live warning count.
- `web_search.warnings` changes wire type from strings to objects. Hosts consuming strings must read the object's `message` and, where relevant, `provider_id`; `fetch` and `repo_fetch` remain string views.
- An error names the first field the validator identifies; multiple independent invalid fields may still require successive repair attempts.

## Unresolved findings, by severity

- None blocking; the five plan findings are covered by regression assertions and the retained probes.
- Low: the r8 summary/test-pin SHA serialization description and probe 39 label are inconsistent with the retained payload descriptions; both are called out above and no unobserved value is asserted.

## Recommendation

closed. The four search tools publish one warning-object shape; known validation repairs identify the field and accepted vocabulary; `cutoff_override` is described and constrained; repository span enums match; and a cold cache miss has one prefix. The final full and compact surfaces fit their unchanged ceilings, the focused suites pass, the final gate ends `GATE_EXIT:0`, and planning consistency passes.

## Status rule

M013 closes by recording this candidate and flipping the M013 plan, corrective addendum, and registry entry to `closed` in the parent closure change. M012 is recorded in its own status file in that change. M007, M008, and M011 remain `closed`; no predecessor acceptance is withdrawn.