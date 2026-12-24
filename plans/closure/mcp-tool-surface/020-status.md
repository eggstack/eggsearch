# M020 — Request-Surface Window Wording and Exemption Documentation: Closure Record

Status: closed
Date: 2026-12-08
Baseline: `eedc91e` (`release/v0.4.5`, M015, M016, and M017 closed)
Closing change set: `81cf66f` (the M018, M019, and M020 code, tests, and documentation), `2e35754` (the closure records and the plan, registry, and addendum updates), `5cd84ab` (the line-range citations in the M018 and M020 closure records), `632c8b7` (the fetch in-module test count in the M020 closure record), and `65ca884` (the final gate-log citation in the three closure records).
Plan: `plans/implementation/mcp-tool-surface/020-request-surface-window-wording-and-exemption-documentation.md`
Evidence: `~/eggsearch-evidence/2026-12-08/m015-m017-audit/` (baseline, commit `eedc91e`) and `~/eggsearch-evidence/2026-12-08/m020/` (closing re-trial, commit `81cf66f`).

This record captures the completed M020 evidence and verification. The canonical gate passed on the closing tree, and the implementation plan, closure record, registry, and addendum are synchronized to `closed`.

M011, M013, and M017 remain `closed`; none of their acceptances is reopened or withdrawn. The repair-envelope shape, the `range_rejection` reader, and `zero_budget_rejection` are unchanged. The exemption set is unchanged: this milestone re-describes the eight names the guard already holds and adds none.

## Delivered work

| WP | Change | Evidence |
|---|---|---|
| WP1 | `web_fetch` names its half-open character range again. The rejection clause is `limit must be > 0; an addressed window is a half-open character range`, returned on the same branch with the same `invalid_semantic_value` code, the same `field`, and the same repair fields. `batch_fetch`'s two correct messages are untouched. | `src/mcp/tools/web_fetch.rs:257`; `src/mcp/tools/batch_fetch.rs:224` and `:320` (unchanged) |
| WP2 | All three window kinds are asserted. The `web_fetch` character-clause assertion and the `batch_fetch` item-clause assertion stay in `tests/mcp_tools.rs`; the document character-clause assertion is added in the fetch tool's own test module (the deviation is recorded below). | `tests/mcp_tools.rs:1281` and `:276`; `src/mcp/tools/fetch.rs:788-807` |
| WP3 | The tool matrix sentence names exactly the eight exemptions the schema guard holds, and a test compares the sentence's backticked names against `EXEMPT` as a sorted set, failing and naming both sides when either side moves alone. `EXEMPT` was hoisted to module scope so the guard has one authority. | `tests/mcp_schema_slimming.rs:7` (`EXEMPT`), `:464-503` (`the_tool_matrix_exemption_sentence_names_the_exempt_properties`); `docs/tool-matrix.md:176` |
| WP4 | The M017 record's preserved-explanation clause was corrected in place: it now states that the `batch_fetch` item-window explanation was preserved, that the `web_fetch` character-window clause was changed by M017, and that M020 restores it. The record's status, baseline, probe table, and every delivered-work conclusion are unchanged. | `plans/closure/mcp-tool-surface/017-status.md:18` |
| WP5 | The canonical gate, the five focused suites, and the retained live re-trial ran; the payloads are below. | `~/eggsearch-evidence/2026-12-08/m022-audit/gate-closing.log` (`GATE_EXIT:0`); `~/eggsearch-evidence/2026-12-08/m020/out/` |

### Deviation from the plan

The plan placed the document-window assertion in `tests/mcp_tools.rs`. It is unreachable there: `run_fetch` is `pub(crate)`, so the integration test can call the `web_fetch` and `batch_fetch` aliases but not the `fetch` handler, and `BatchFetchItem::Web` carries no `limit`, so the `batch_fetch` alias cannot express a web item's inner document window either. The clause is reachable from the public `fetch` tool over MCP — the retained probe `m020-fetch-web-item-zero-limit` exercises it — but the assertion has to live beside the implementation, in `src/mcp/tools/fetch.rs`'s test module. The rule the plan states is met; only the file changed.

## Requirement-to-evidence matrix

| # | Requirement | Regression evidence | Live evidence |
|---|---|---|---|
| F1 | `web_fetch` with `limit: 0` returns the character clause. | `tests/mcp_tools.rs:1281` asserts the character clause; the in-module fetch test asserts the document clause. | Probe `m020-web-fetch-zero-limit`: `{"code":"invalid_semantic_value","field":"limit","message":"limit must be > 0; an addressed window is a half-open character range","repair":{"accepted":["an integer greater than 0"],"field":"limit"}}`. |
| F2 | The collection window stays an item window and the web item window stays a document window. | `tests/mcp_tools.rs:276` asserts the item clause; `src/mcp/tools/fetch.rs:788-807` asserts the document clause. | Probe `m020-batch-fetch-zero-limit`: `limit must be > 0; an addressed window is a half-open item range`. Probe `m020-fetch-web-item-zero-limit`: `web item limit must be > 0; a document window is a half-open character range`, `field: items[0].limit`. |
| F3 | The tool matrix names exactly the eight exemptions, and a test fails naming both sides if either list changes alone. | `the_tool_matrix_exemption_sentence_names_the_exempt_properties` extracts the backticked names from `docs/tool-matrix.md` and compares them as a sorted set with `EXEMPT`; the failure message names both sides. | The sentence at `docs/tool-matrix.md:176` lists `provider_status.response_detail`, `repo_search.goal`, `research_search.goal`, `research_search.research_domain`, `security_search.goal`, `web_search.freshness`, `web_search.intent`, and `web_search.safe_search`; neither bundle array appears. |
| F4 | The M017 record states what was preserved and what was changed, with its status and probe table unchanged. | The clause at `plans/closure/mcp-tool-surface/017-status.md:18` names the `batch_fetch` item-window explanation as preserved, the `web_fetch` character-window clause as changed, and M020 as the restoring milestone. | Not applicable; the record is prose. |
| F5 | No behavior, bound, default, or ordering change; the surface stays where it was. | The equality pins were re-measured, never raised. | Full surface 34,049 bytes against the unchanged 34,062-byte ceiling; 13 bytes of margin. |

## Focused suite results

| Suite | Result |
|---|---:|
| `tests/mcp_tools.rs` | 49 passed |
| `tests/mcp_schema_slimming.rs` | 33 passed |
| `tests/static_guards.rs` | 72 passed |
| `tests/web_fetch_integration.rs` | 170 passed, 1 ignored |
| `src/mcp/tools/fetch.rs` in-module tests | 8 passed |

## Retained live probe comparison

| Probe | Before | After |
|---|---|---|
| `x06-fetch-zero-cap` | `budget_invalid`, no field, empty `repair.accepted`. | `invalid_semantic_value`, `field: max_chars_per_item`, `accepted: ["an integer greater than 0"]` — byte-identical to the M017 closing re-trial. |
| `m020-web-fetch-zero-limit` | At `eedc91e` the clause was `limit must be > 0; an addressed window is a half-open item range` (the baseline source, `src/mcp/tools/web_fetch.rs:257`). | `limit must be > 0; an addressed window is a half-open character range`, `field: limit`. |
| `m020-batch-fetch-zero-limit` | Item clause. | Item clause, unchanged. |
| `m020-fetch-web-item-zero-limit` | Document character clause. | Document character clause, unchanged. |

The two baselines that are code facts rather than retained payloads are marked as such: the `web_fetch` clause at `eedc91e` is read from `git show eedc91e:src/mcp/tools/web_fetch.rs` and the pinned assertion from `git show eedc91e:tests/mcp_tools.rs`, and the `x06-fetch-zero-cap` payload is retained at `~/eggsearch-evidence/2026-12-07/trial-r9/out-extra/x06-fetch-zero-cap.txt`.

## Measured surface

| Surface | Measured on the closing tree | Unchanged ceiling | Margin |
|---|---:|---:|---:|
| Full `tools/list` | 34,049 bytes; SHA-256 `f053072e34740ed5aca20a08f936f4d2fb309f2760c96e7e2355edf7b6fd2067`; fingerprint `bab346d4c88b2bc2` | ≤ 34,062 bytes | 13 bytes |
| Compact `tools/list` | 21,734 bytes; fingerprint `f32e9623e23dd93d` | < 22,114 bytes | 380 bytes |
| All tool definitions | 34,039 bytes | ≤ 34,052 bytes | 13 bytes |

The surface did not move: a rejection message is not schema text, and the exemption set is unchanged.

## Gate result

- `RUSTUP_TOOLCHAIN=1.89.0 make check` passed on the closing tree: `GATE_EXIT:0`. The run is 105 test-binary invocations and 6,989 tests passed, 0 failed, 32 ignored. The `--all-features` lane alone is 103 invocations and 6,985 passed, of which 99 are distinct integration suites; the remaining two invocations are the feature-off parity reruns (`documents` and `mcp_schema_slimming -- build_variant`) and account for the other four passes. Log: `~/eggsearch-evidence/2026-12-08/m022-audit/gate.log`.
- `python3 packaging/check-planning-consistency.py` reported `planning-consistency: ok` inside the gate.

## Closure

M020 is closed on the verified closing tree: all five work packages are delivered, `web_fetch` names its character window again, all three window kinds are asserted, the tool matrix sentence is guarded against the exemption constant, and the M017 record's clause states what actually happened.
