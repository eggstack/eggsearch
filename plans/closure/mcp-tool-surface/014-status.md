# M014 — Aggregate Budget Floor Truth and Measured-Field Accuracy: Closure Record

Status: closed
Date: 2026-12-07
Baseline: `b709a34` (`release/v0.4.5`, M012 and M013 closed)
Closing change set: the WP1–WP5 production, test, documentation, planning, and dependency changes land in one commit; the canonical gate was run on that closing tree.
Plan: `plans/implementation/mcp-tool-surface/014-aggregate-budget-floor-truth-and-field-accuracy.md`
Evidence: `~/eggsearch-evidence/2026-12-07/m014-after/`; manifest records date, version `0.4.5`, the closing binary's identity, and direct-network egress class. Baseline floor probes remain at `~/eggsearch-evidence/2026-12-07/m014-budget-floor/`; M012/M013 r8 baseline payloads remain at `~/eggsearch-evidence/2026-12-06/agent-trial-r8/`.

This record captures the completed M014 evidence and verification. The canonical gate passed on the closing tree, and the implementation plan, closure record, registry, and addendum are synchronized to `closed`.

M012 and M013 remain `closed`; neither acceptance is reopened or withdrawn.

## Delivered work

| WP | Change | Evidence |
|---|---|---|
| WP1 | The pre-dispatch lower bound remains a cheap rejection for values below the provable bound. When the actual first item cannot render within the requested aggregate budget, the post-dispatch path returns `invalid_semantic_value` for `max_total_chars` with that item's measured minimum instead of a zero-content omission. A later item can still be omitted once an earlier item has rendered. | `tests/batch_fetch_retrieval.rs:752-860`; `tests/mcp_tools.rs:1365-1405`; probe `38-fetch-cap-total` |
| WP2 | `document.text_chars_returned` measures the returned body after clipping, excluding the trust frame and terminal newline; `document.parts[].chars` retains its wire-text meaning. | `tests/batch_fetch_retrieval.rs:2537-2570`; probes `23-fetch-total-budget`, `37-fetch-cap-no-links`, and `42-fetch-total-5000` |
| WP3 | The schema states `YYYY-MM-DD` for day, `YYYY-MM` for month, and `YYYY` for year precision; a mismatched date is repairable and names `cutoff_override.date`. `unknown` needs no date. | `tests/knowledge_delta_brief.rs:128-178`; `tests/mcp_schema_slimming.rs:566-608`; probes `43-kb-cutoff-month-ok` and `44-kb-cutoff-month-mismatch` |
| WP4 | The cutoff documentation describes runtime rejection of an unknown precision with repair metadata, not schema-level rejection. | `docs/knowledge-delta-cutoffs.md`; probe `21-kb-cutoff-bogus` |
| WP5 | Equality pins were re-measured without changing any fixed surface ceiling; eight initial payloads and the two-probe floor pair are retained; the manifest, inventory, changelog, and planning records were updated. The canonical gate passed on the closing tree (105 suites). | `tests/mcp_schema_slimming.rs:566-608`; `tests/mcp_tool_contract.rs:726-730`; `~/eggsearch-evidence/2026-12-07/m014-after/manifest.json`; `/tmp/m014-check-final.log` |

## Requirement-to-evidence matrix

| # | Requirement | Regression evidence | Live evidence |
|---|---|---|---|
| F1 | The first item's reported minimum renders content; one less is rejected, while a provable pre-dispatch lower bound still avoids I/O. | `batch_budget_measured_minimum_renders_content` asserts the reported value renders, minimum-minus-one fails, and the measured path performs one fetch; `tests/mcp_tools.rs` checks the `max_total_chars` error shape. | Probe `38` at 1,500 changes from zero-content omission to `invalid_semantic_value` on `max_total_chars`, minimum 1,948. Probe `45` renders at 1,948 (`ok: true`, `chars_returned: 762`, `text_chars_returned: 67`); probe `46` rejects 1,947 with the same field and repair minimum. |
| F2 | The body-character field reports body characters after a budget clip, and ordinary no-links accounting is unchanged. | `batch_document_text_chars_returned_counts_body_after_budget_clip` compares the field to the returned body; probe `37` is a no-clip control. | Probe `23` reports 844 body characters (r8 body: 841); probe `37` remains 297; probe `42` reports 1,925 body characters (r8 body: 1,951). |
| F3 | Each supported precision has its own date spelling, with a repairable mismatch. | `cutoff_override_accepts_date_spelling_for_each_precision` and `cutoff_override_mismatched_date_spelling_has_repair_metadata`; schema equality pin remains below every unchanged ceiling. | Probe `43` resolves at month precision; `44` rejects a day-form date under month precision with `field: cutoff_override.date` and accepted spellings for all three precisions. Existing probes `20` and `21` retain their day-resolution and unknown-precision outcomes. |
| F4 | Operator documentation agrees that the precision enum is enforced at runtime. | Updated `docs/knowledge-delta-cutoffs.md`; unknown precision regression remains repairable. | Probe `21` still reports `invalid_semantic_value`, `field: cutoff_override.precision`, accepted `day`, `month`, `year`, `unknown`. |

## Focused suite results

Counts from the all-features run of the closing tree:

| Suite | Result |
|---|---:|
| `tests/batch_fetch_retrieval.rs` | 41 passed |
| `tests/knowledge_delta_brief.rs` | 39 passed |
| `tests/mcp_tools.rs` | 46 passed |
| `tests/mcp_schema_slimming.rs` | 31 passed |
| `tests/mcp_tool_contract.rs` | 30 passed |
| `tests/site_map.rs` | 18 passed on the retry; the earlier full run had one transient failure and its isolated rerun passed |
| `tests/tool_surface_live.rs` | report-contract test passed after the measured M029 equality pins were updated; the opt-in comparison remains ignored |

Earlier focused commands also passed: `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming -- --nocapture` (31/31), `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract -- --nocapture` (30/30), and `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --no-default-features --test mcp_schema_slimming -- build_variant --nocapture` (1/1).

## Retained live probe comparison

The eight JSON payloads are retained under `~/eggsearch-evidence/2026-12-07/m014-after/out-knowledge/` and `out-fetch/`, with their IDs and metadata enumerated by `manifest.json`. Knowledge probes used keyless providers; fetch probes contacted `kubernetes.io` directly.

| Probe | Before | After |
|---|---|---|
| `20-kb-cutoff-day` | Resolved `2025-06-01`, day precision; 11 fetch candidates in r8. | Resolved `2025-06-01`, day precision; 5 fetch candidates in this run. |
| `21-kb-cutoff-bogus` | `invalid_semantic_value`, field `cutoff_override.precision`, accepted `day/month/year/unknown`. | Same code, field, and accepted values. |
| `43-kb-cutoff-month-ok` | Not present in r8. | Resolved `2025-06`, month precision; `date_range_reason: coarser_than_day`. |
| `44-kb-cutoff-month-mismatch` | Not present in r8. | `invalid_semantic_value`, field `cutoff_override.date`, accepted `YYYY-MM-DD (precision day)`, `YYYY-MM (precision month)`, `YYYY (precision year)`. |
| `23-fetch-total-budget` | Two-item accounting; first item rendered at 1,674 characters, second omitted; total payload 3,000; old `document.text_chars_returned` included the frame (954). | Same two-item accounting and 3,000 payload; first item 1,677 chars, second omitted; body count is 844, compared with 841 live-body characters in r8. |
| `37-fetch-cap-no-links` | No budget clip; body count 297; `chars_returned: 1,130`. | Same no-clip outcome, body count 297, and `chars_returned: 1,130`. |
| `38-fetch-cap-total` | At 1,500: successful in-band omission, `batch_total_budget_exhausted`, zero payload. | At 1,500: validation error `invalid_semantic_value`, `field: max_total_chars`, minimum 1,948 Unicode scalar characters. |
| `42-fetch-total-5000` | Payload 5,000; old frame-inclusive body field 2,064; live body 1,951. | Payload 5,000; body field 1,925, matching the current page body; current live page is 26 body characters shorter than r8. |
| `45-fetch-floor-exact-1948` | The exact floor-pair probe was not present in r8; probe `38` at 1,500 returned a zero-content omission. | At 1,948: `is_error: false`, item `ok: true`, `chars_returned: 762`, `document.text_chars_returned: 67`; content is returned with `[title, content_truncated_to_budget]` degraded. |
| `46-fetch-floor-below-1947` | The exact floor-pair probe was not present in r8; probe `38` at 1,500 returned a zero-content omission. | At 1,947: `invalid_semantic_value`, `field: max_total_chars`; repair minimum is 1,948 Unicode scalar characters. |

Probe 20's provider candidate count and fetch bodies are live-content outcomes, not deterministic regression expectations. The 23 and 42 body-length differences reflect changed page content, not accounting regressions; the returned body count now excludes the trust frame and terminal newline.

## Measured surface

| Surface | Measured | Unchanged ceiling | Margin |
|---|---:|---:|---:|
| Full `tools/list` | 34,051 bytes; SHA-256 `aaf14ce589133ecfcc5154e230d5eac8ee3b50bf7f8659653d3f7182c92796f4`; fingerprint `b89f7fe6b17300f0` | ≤ 34,062 bytes | 11 bytes |
| Compact `tools/list` | 21,746 bytes; fingerprint `8f15f194d7814f3c` | < 22,114 bytes | 368 bytes |
| All tool definitions | 34,041 bytes | ≤ 34,052 bytes | 11 bytes |

The M013 full surface was 33,906 bytes, so this description change adds 145 measured bytes; the ceilings and their equality-independent guard assertions did not move.

## Gate result

- `RUSTUP_TOOLCHAIN=1.89.0 make check` passed on the closing tree: `GATE_EXIT:0`, 105 suites ok. The final log is `/tmp/m014-check-final.log`.
- The stale `tests/tool_surface_live.rs` equality pin was re-measured and updated to `total_definition_bytes: -44,038` and `estimated_tokens: -11,009`; the report-contract suite passes.
- The two upstream `serde_json` advisories (`RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`) were remediated by updating `serde_json` to `1.0.157` in both Cargo lockfiles and documenting the change in `docs/dependency-security.md`.

## M012 wording correction

`plans/closure/mcp-tool-surface/012-status.md:71` now calls 1,489 the reported lower-bound estimate rather than the item's minimum. M012 remains `closed`; M014's live probe measured a 1,948-character minimum for probe 38.

## Fetch-before-validation tradeoff

The pre-dispatch lower-bound check still refuses budgets below a provable bound without I/O. A more accurate minimum depends on the actual first item's projected shape, so requests above that bound may perform one fetch before returning a repairable validation error. The observed probe spent the fetch and then rejected 1,500 with a measured minimum of 1,948. This reports the truthful item-specific bound rather than silently omitting the first item; it adds no retry or provider path.

## Closure

M014 is closed on the verified closing tree: all five work packages are delivered, the floor-pair evidence is retained, and the canonical gate passed. M012 and M013 remain `closed`.
