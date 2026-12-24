# M017 — Request-Surface Repair Fields and Projected Descriptions: Closure Record

Status: closed
Date: 2026-12-07
Baseline: `695bcf3` (`release/v0.4.5`, M014 closed)
Closing change set: `3e0382b` (M017 code and tests), merged into `release/v0.4.5` as `7ac8999`, and `e190424` (the repair-metadata extension to every request knob) with `9f65f8b` (the shared zero-budget rejection that keeps the tool modules under the size ceiling).
Plan: `plans/implementation/mcp-tool-surface/017-request-surface-repair-fields-and-projected-descriptions.md`
Evidence: `~/eggsearch-evidence/2026-12-07/trial-r9/` (baseline, commit `695bcf3`) and `~/eggsearch-evidence/2026-12-07/trial-r9/fixed/` (closing re-trial, commit `9f65f8b`).

This record captures the completed M017 evidence and verification. The canonical gate passed on the closing tree, and the implementation plan, closure record, registry, and addendum are synchronized to `closed`.

M011 and M013 remain `closed`; neither acceptance is reopened or withdrawn. The unknown-field envelope is unchanged, and no new error code or advertised argument was added.

## Delivered work

| WP | Change | Evidence |
|---|---|---|
| WP1 | A rejected numeric request knob names the field to change and the accepted interval. The fetch and batch-fetch bounds return `invalid_semantic_value` with `field` and a non-empty `repair.accepted`, and the legacy core validation that other tools use (`max_results`, `max_groups`, `max_per_group`, `timeout_ms`) is mapped through one central `range_rejection` reader, so every request knob — not only the fetch ones — is repairable. Aggregate and runtime budget exhaustion keeps `budget_invalid`. The `batch_fetch` item-window explanation a caller already had (`limit must be > 0; an addressed window is a half-open item range`) is preserved; the `web_fetch` character-window clause (`limit must be > 0; an addressed window is a half-open character range`) was changed by this milestone and is restored by M020. | `src/mcp/tools/common.rs:330-346` (the `zero_budget_rejection` helper), `:489-541` (`range_rejection`, `validation_repair`, `inferred_code_for_legacy`); `src/mcp/tools/batch_fetch.rs`, `src/mcp/tools/web_fetch.rs`, `src/mcp/tools/research_search.rs`; `tests/web_fetch_integration.rs`, `tests/mcp_tools.rs`, `tests/web_search_integration.rs` |
| WP2 | The projected `build_evidence_bundle` arrays advertise their descriptions again. `project_evidence_bundle_schema` carries the source sentences into the projected `sources` and `fetches` property objects and funds them by removing `"additionalProperties": true` where the JSON Schema default already applies, so the accepted shape is unchanged. The tool's own selection-boundary sentence is kept in the advertised description. | `src/mcp/server.rs:528-580`; `src/mcp/tool_contract.rs:143`; `tests/mcp_schema_slimming.rs:609` (`projected_bundle_arrays_keep_their_descriptions`), and the general description guard no longer exempts either array |
| WP3 | Focused assertions for the range-error shape and for the projected descriptions; the surface measurement is recorded in the tool matrix. | `tests/web_fetch_integration.rs`, `tests/mcp_tools.rs`, `tests/mcp_schema_slimming.rs`, `tests/mcp_tool_contract.rs`; `docs/tool-matrix.md` |
| WP4 | The focal suites and the canonical gate ran green, and the retained edge probes were re-run live; the before/after payloads are below. | `/tmp/m015-m017-check.log` (`GATE_EXIT:0`); `~/eggsearch-evidence/2026-12-07/trial-r9/fixed/out-extra/` |

## Requirement-to-evidence matrix

| # | Requirement | Regression evidence | Live evidence |
|---|---|---|---|
| F1 | A numeric range error carries its field and an accepted range. | `fetch_rejects_zero_character_cap_with_field_and_accepted_range`, `fetch_rejects_zero_total_budget_with_field_and_accepted_range`, and `web_search_zero_max_results_names_the_field_and_accepted_range` assert `code`, `field`, and `repair.accepted`. | Probe `x06-fetch-zero-cap`: before `{"code":"budget_invalid","message":"max_chars_per_item must be > 0","repair":{"accepted":[]}}`; after `{"accepted":["an integer greater than 0"],"code":"invalid_semantic_value","field":"max_chars_per_item","message":"invalid max_chars_per_item '0'; accepted values: an integer greater than 0","repair":{"accepted":["an integer greater than 0"],"field":"max_chars_per_item"}}`. |
| F2 | The projected bundle arrays keep their descriptions. | `projected_bundle_arrays_keep_their_descriptions` asserts the description, the array type, and that the accepted shape still admits nested passthrough fields. | The advertised full surface carries the two descriptions; `every_advertised_request_property_is_described_or_explicitly_exempt` no longer exempts `sources` or `fetches`. |
| F3 | The unknown-field envelope stays as it was. | The existing unknown-field assertions still pass unchanged. | Probe `x12-fetch-item-near-miss` is byte-identical before and after: `code: invalid_request`, `field: items[0].include_link`, the same twenty-entry accepted list. |
| F4 | The surface stays inside its unchanged ceiling. | The equality pins were re-measured, never raised. | Full surface 34,049 bytes against the unchanged 34,062-byte ceiling; 13 bytes of margin. |

## Focused suite results

| Suite | Result |
|---|---:|
| `tests/web_fetch_integration.rs` | 170 passed, 1 ignored |
| `tests/web_search_integration.rs` | 84 passed |
| `tests/mcp_tools.rs` | 49 passed |
| `tests/mcp_schema_slimming.rs` | 32 passed |
| `tests/mcp_tool_contract.rs` | 30 passed |
| `tests/static_guards.rs` | 72 passed |
| `tests/research_workflow.rs` | 142 passed |

## Retained live probe comparison

| Probe | Before | After |
|---|---|---|
| `x06-fetch-zero-cap` | `budget_invalid`, no field, empty `repair.accepted`. | `invalid_semantic_value`, `field: max_chars_per_item`, `accepted: ["an integer greater than 0"]`. |
| `x12-fetch-item-near-miss` | `invalid_request`, `field: items[0].include_link`, 20 accepted names. | Identical. |
| `x04-batch-tagged`, `x09-bundle-fetches`, `x11-kb-index` | Accepted shapes and index behavior. | Identical. |
| `y01`, `y02`, `y03` (Yahoo classification probes) | 371, 2,668, and 13,690 response bytes. | Byte-identical; the open Yahoo zero-result observation is unchanged by this milestone. |

## Measured surface

| Surface | Measured on the closing tree | Unchanged ceiling | Margin |
|---|---:|---:|---:|
| Full `tools/list` | 34,049 bytes; SHA-256 `f053072e34740ed5aca20a08f936f4d2fb309f2760c96e7e2355edf7b6fd2067`; fingerprint `bab346d4c88b2bc2` | ≤ 34,062 bytes | 13 bytes |
| Compact `tools/list` | 21,734 bytes; fingerprint `f32e9623e23dd93d` | < 22,114 bytes | 380 bytes |
| All tool definitions | 34,039 bytes | ≤ 34,052 bytes | 13 bytes |

The baseline was 34,051 bytes, so the two projected descriptions, the restored tool sentence, and the M016 `model_id` description are paid for inside the unchanged ceiling.

## Gate result

- `RUSTUP_TOOLCHAIN=1.89.0 make check` passed on the closing tree: `GATE_EXIT:0`, 103 suites, 6,970 tests.
- The gate caught one regression during the closing pass: the M017 range checks pushed `src/mcp/tools/batch_fetch.rs` to 1,606 lines, over the 1,600-line ceiling enforced by `tests/static_guards.rs`. The shared `ToolError::zero_budget_rejection` helper brought the module to 1,588 lines; no ratchet entry was added and no ceiling moved.

## Closure

M017 is closed on the verified closing tree: all four work packages are delivered, every rejected numeric request knob is repairable from the response alone, the projected arrays describe themselves, and the canonical gate passed.
