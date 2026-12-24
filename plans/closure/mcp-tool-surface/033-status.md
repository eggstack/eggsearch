# M033 — Advertised Output-Schema and Request-Description Fidelity: Closure Record

Status: closed
Date: 2026-12-09
Baseline: `bf61699` on `release/v0.4.5` (the plan's trial-r11 baseline); surface comparison uses the M031 measured baseline below.
Plan: `plans/implementation/mcp-tool-surface/033-advertised-output-schema-and-request-description-fidelity.md`
Implementation: `3fc37dc` (M033), merged by `ccbc87f`.
Trial baseline evidence: `~/eggsearch-evidence/2026-12-09/trial-r11/`.

M033 aligns the advisory output envelopes with handler output, describes the five request knobs and their accepted values, emits research paging counts on default responses, and corrects the `related_topics` and fetch-item guidance sentences. The final surface measurement below is from the merged integration tree, not the M033-only branch.

## Delivered work

| Work package | Change | Evidence |
|---|---|---|
| WP1 — Envelope names | Corrected the seven output envelopes to advertise handler-emitted fields, updated the architecture table, and added a handler-response check with documented conditional keys. | `src/mcp/output_schema.rs`; `architecture/mcp.md`; `tests/mcp_tool_contract.rs` |
| WP2 — Knob descriptions | Added accepted-value descriptions for the three tool-specific goal vocabularies, `research_search.research_domain`, and `provider_status.response_detail`; pinned the descriptions and vocabulary values. | `src/mcp/server.rs`; `tests/mcp_tools.rs`; `docs/tool-matrix.md` |
| WP3 — Paging metadata | `research_search` always emits `aggregate_scope`, `total_groups`, and `returned_groups`; addressed responses retain page addressing keys when applicable. | `src/mcp/tools/research_search.rs`; `tests/mcp_tools.rs`; `tests/research_workflow.rs` |
| WP4 — Sentences and skill | Corrected the `related_topics` comment to describe the selected refresh behavior; the skill now names `web`, `repo`, and `site` fetch items and the listed document controls. Architecture and matrix prose was aligned. | `src/mcp/tools/knowledge_brief.rs`; `skills/eggsearch-mcp/SKILL.md`; `architecture/mcp.md`; `docs/tool-matrix.md`; `tests/mcp_tools.rs` |
| WP5 — Verification | Added focused schema, handler, description, skill, and paging coverage. The integrating session updated merged-tree surface figures and ratchets in the existing schema test and matrix. | `tests/mcp_tool_contract.rs`; `tests/mcp_tools.rs`; `tests/mcp_schema_slimming.rs`; `docs/tool-matrix.md` |

## Requirement-to-evidence matrix

| # | Acceptance criterion | Evidence and result |
|---|---|---|
| 1 | A test fails if an advertised output property is never emitted under its documented condition. | Met by `advertised_properties_are_emitted_or_explicitly_conditional` in `tests/mcp_tool_contract.rs`; it compares advertised properties with minimal handler responses and the explicit conditional list. |
| 2 | Group-shaped envelopes advertise `groups` and delivered security fields; the bundle advertises `fetched_items`; `repo_map` advertises `projection_entries_truncated`. | Met by `advertised_properties_are_emitted_or_explicitly_conditional` in `tests/mcp_tool_contract.rs`; the merged schemas use these names and the handler-derived check rejects advertised names absent from the fixture unless explicitly conditional. |
| 3 | Five knobs have non-empty descriptions naming accepted values, and the goal vocabularies remain tool-specific. | Met by `advertised_knob_descriptions_name_values_and_fetch_item_types_match_skill` in `tests/mcp_tools.rs`; it checks all five descriptions against their advertised values. |
| 4 | Default `research_search` has aggregate counts; addressed responses also carry page addressing keys as applicable. | Met by `research_search_always_returns_aggregate_counts_and_addresses_next_groups` in `tests/mcp_tools.rs`; it checks unaddressed, first-page, and last-page responses. |
| 5a | The `related_topics` sentence matches refresh behavior. | Met by `every_advertised_request_property_is_described_or_explicitly_exempt` in `tests/mcp_schema_slimming.rs` for a non-empty generated description; the corrected source wording is at `src/mcp/tools/knowledge_brief.rs:48`. No test pins the exact sentence. |
| 5b | The skill's fetch-item sentence matches the advertised types, with a guard pinning the list. | Met by `advertised_knob_descriptions_name_values_and_fetch_item_types_match_skill` in `tests/mcp_tools.rs`; it reads the schema types and checks each is named in the skill. |
| 6 | Surface delta is measured and pinned within the plan's +1,600-byte cap; `make check` exits 0. | Not met as written: the merged delta is +2,249 bytes, exceeding the cap by 649. The merged measurement is pinned by `full_preset_advertisement_is_byte_identical_to_the_pinned_surface` in `tests/mcp_tool_contract.rs` and `full_and_compact_advertisements_are_smaller_than_the_ten_tool_baseline` in `tests/mcp_schema_slimming.rs`; the canonical gate result is recorded below. |
| 7 | Closure record cites the plan, probes, and gate log; registry and addendum read closed. | Met: this record cites the plan, the retained merged-tree re-trial under `~/eggsearch-evidence/2026-12-09/m033/` (one JSON per probe for rs-understand, res-libcompare, res-offset, sec-cve, bundle-mixed, rm-axum, ps-full, and kb-related, beside the calls file and the raw output), and the gate log; `plans/registry.md` and the corrective addendum list M033 as closed. |

## Focused validation

The merged tree reports 422 passing tests across the seven suites in Test inventory, and `mcp_schema_slimming` reports 33 passed and 0 failed. Rust 1.89 Clippy with `-D warnings` passed, and `cargo fmt --check` passed.

`python3 packaging/check-planning-consistency.py` -> `planning-consistency: ok`.

## Measured surface

Merged-tree full preset + full schema: 36,299 bytes; SHA-256 `a7a863518e1ffe3fc9a01488e25951d44ff64c58afd09224ba61b7c755ac0892`; full advertisement fingerprint `b6efee129a80ac32`.
Compact preset + compact schema: 21,734 bytes; fingerprint `f32e9623e23dd93d` (unchanged from M031).
All tool definitions: 36,289 bytes. Four search schemas: 14,362 bytes. `build_evidence_bundle` input schema: 2,660 bytes.
M031 baseline: 34,050 bytes; SHA-256 `b564b005b660499db98893b3070e921f0dc2ddc421615120588cd60d7786e3ab`; fingerprint `340dde5144f22b34`; compact 21,734 bytes; all tool definitions 34,040 bytes.
The merged full surface is +2,249 bytes over M031. M033's branch measured 36,289 bytes; the M032 `model_id` description correction accounts for the remaining +10 bytes in the merged measurement.

## Test inventory

| Suite | Tests | Result and provenance |
|---|---:|---|
| `mcp_tools` | 58 | Passed on the merged tree |
| `research_workflow` | 142 | Passed on the merged tree |
| `mcp_tool_contract` | 31 | Passed on the merged tree |
| `mcp_projection` | 48 | Passed on the merged tree |
| `repo_workflow` | 114 | Passed on the merged tree |
| `security_workflow` | 24 | Passed on the merged tree |
| `tool_surface_evaluation` | 5 | Passed on the merged tree |
| Total across the seven suites | 422 | All passed on the merged tree |
| `mcp_schema_slimming` | 33 | Passed on the merged tree; 0 failed |

## Gate result

`GATE_EXIT: 0` — the canonical `make check` passed on the merged tree that carries this change: 103 test-binary invocations, 7,030 passed, 0 failed, 32 ignored, plus 4 feature-off parity tests; `planning-consistency: ok`; `repo-hygiene: ok`; `advisories ok, bans ok, licenses ok, sources ok`. Log: `~/eggsearch-evidence/2026-12-09/gate-closing-m032-m034-m078-closed.log`.

## Deviations

- The merged surface grew by +2,249 bytes against the plan's +1,600-byte cap, an overage of 649 bytes. WP1 required envelopes to name properties handlers actually emit: group-shaped tools declared `results` but return `groups`; the bundle declared `fetches`/`warnings` but returns `fetched_items`; `repo_map` declared `structure_truncated` but returns `projection_entries_truncated`; and roughly thirty properties across the seven envelopes were returned but never advertised.
- WP2 required each of the five undescribed knobs to describe accepted values. The three goal vocabularies contain 10, 13, and 15 values; `research_search.research_domain` contains 15, for 53 value names. WP3 required `research_search` paging metadata on every response. Trimming descriptions to meet the cap would have reintroduced the false contract claims this milestone corrects.
- The integrating session raised the measured ratchets to `full_bytes <= 36_311`, `search_total <= 14_380`, and `total <= 36_301`. The compact ceiling `22,114` and evidence-bundle ceiling `3,000` are unchanged.
- `tests/mcp_schema_slimming.rs` `EXEMPT` shrank from eight entries to `web_search.freshness`, `web_search.intent`, and `web_search.safe_search` because M033 described the other five knobs. `docs/tool-matrix.md` now states the reduced exemption sentence and merged measurements.
- The plan's verification block names `research_search_workflow`, `security_search_workflow`, and `repo_search_workflow`, which do not exist. The actual suites are `tests/research_workflow.rs`, `tests/security_workflow.rs`, and `tests/repo_workflow.rs`; no suite file was created for the plan's names.

## Residuals

- The live re-trial for `rs-understand`, `res-libcompare`, `res-offset`, `sec-cve`, `bundle-mixed`, `rm-axum`, `ps-full`, and `kb-related` ran against the merged candidate and is retained under `~/eggsearch-evidence/2026-12-09/m033/`, one JSON per probe beside the calls file and the raw output. All eight returned `isError: false`; the retained payloads confirm the paging keys, the advertised envelope names, and the `related_topics` brief.
- Default `research_search` responses now include `aggregate_scope`, `total_groups`, and `returned_groups`. Callers that asserted these keys were absent must account for the additive metadata; `group_from` and `next_offset` remain conditional on an addressed page with another group.
- There is no dedicated test asserting the exact corrected `related_topics` description; the source comment is corrected and the general schema guard checks that request properties are described.
