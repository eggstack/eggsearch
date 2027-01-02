# M015 — Knowledge Brief Retrieval Budget and Dated-Evidence Fallback: Closure Record

Status: closed
Date: 2026-12-07
Baseline: `695bcf3` (`release/v0.4.5`, M014 closed)
Closing change set: `92647f9` (M015 and M016 code and tests), merged into `release/v0.4.5` as `68d2292`; the canonical gate ran on the closing tree.
Plan: `plans/implementation/mcp-tool-surface/015-knowledge-brief-retrieval-budget-and-dated-evidence-fallback.md`
Evidence: `~/eggsearch-evidence/2026-12-07/trial-r9/` (baseline, commit `695bcf3`) and `~/eggsearch-evidence/2026-12-07/trial-r9/fixed/` (closing re-trial, commit `9f65f8b`); the fixed manifest records the date, version, binary identity, and direct-network egress class.

This record captures the completed M015 evidence and verification. The canonical gate passed on the closing tree, and the implementation plan, closure record, registry, and addendum are synchronized to `closed`.

M007 and M009 remain `closed`; neither acceptance is reopened or withdrawn. No per-call `timeout_ms` argument was added.

## Delivered work

| WP | Change | Evidence |
|---|---|---|
| WP1 | The aggregate budget is split before retrieval. `split_retrieval_budget` holds a dated-evidence reserve of `clamp(budget / 4, 2,000 ms, min(5,000 ms, budget / 2))`; retrieval gets the remainder and the fetch phase keeps the whole deadline. The split applies only when `refresh.searches_live()` and an evidence fetcher is present, and the retrieval share never drops below `MIN_ATTEMPT_MS`. | `src/meta/knowledge_delta/execute.rs:91-141`; `tests/knowledge_delta_brief.rs` (`undated_fallback_fetches_when_no_provider_advertises_timestamps` at `:1031`, `brief_without_fetcher_keeps_the_full_retrieval_budget` at `:994`) |
| WP2 | One provider attempt can no longer consume the retrieval budget. The per-attempt cap is `clamp(remaining / outstanding, 250 ms, 5,000 ms)`, where `outstanding` is the remaining provider/subquery pairs; an attempt that cannot be given the minimum is recorded as interrupted without a network call, and a timeout caused by the deadline is recorded as `InterruptedByDeadline` instead of a provider failure. | `src/meta/knowledge_delta/execute.rs:222-300`; `tests/knowledge_delta_brief.rs` (`a_per_attempt_timeout_preserves_fast_provider_results_and_names_the_split` at `:769`) |
| WP3 | The deadline warning names the split: `aggregate budget of 15000 ms was split into 11250 ms retrieval and 3750 ms dated-evidence fetch`. No new response field and no new warning code. | `src/meta/knowledge_delta/execute.rs:100-118`; live probe `x10` warnings |
| WP4 | Behavioral coverage for the reserve, the per-attempt cap, the no-fetcher negative control, and the warning text; the retrieval phase and the dating phase are documented with the reserve rule. | `tests/knowledge_delta_brief.rs`; `docs/tool-matrix.md`; `architecture/evidence-workflow.md` |
| WP5 | The canonical gate ran green on the closing tree, and the retained r9 probe sets were re-run live against the closing binary; the before/after table is below. | `/tmp/m015-m017-check.log` (`GATE_EXIT:0`, 103 suites, 6,970 tests); `~/eggsearch-evidence/2026-12-07/trial-r9/fixed/` |

## Requirement-to-evidence matrix

| # | Requirement | Regression evidence | Live evidence |
|---|---|---|---|
| F1 | One provider attempt may not consume the whole retrieval budget. | `a_per_attempt_timeout_preserves_fast_provider_results_and_names_the_split` (`:769`): a hanging provider plus a fast provider returns the fast provider's cards with `completed_job_count >= 1`. | Probe `t12`: attempted jobs 1 → 20, completed 0 → 4, interrupted 1 → 0, elapsed 15,058 ms → 4,143 ms. Probe `m01`: 1 → 20 attempted, 0 → 4 completed, 15,042 ms → 4,101 ms. |
| F2 | The dated-evidence fetch pass must be reachable. | `undated_fallback_fetches_when_no_provider_advertises_timestamps` (`:1031`): a mock adapter returning three undated cards and a recording fetcher yields `fetch_attempted >= 1`, `fetch_invoked: true`, and `document_dates.sampled >= 1`. | Probe `x10-kb-override-prefer-live`: `fetch_attempted` 0 → 3, `fetch_invoked` false → true, `document_dates.sampled` 0 → 3, `empty_state_reason` `retrieval_deadline_exhausted` → `all_sources_at_or_before_cutoff`, elapsed 15,013 ms → 4,941 ms. |
| F3 | The reserve and the attempt share must be visible. | the split-warning assertion inside `a_per_attempt_timeout_preserves_fast_provider_results_and_names_the_split` (`:816-822`) asserts the warning names both shares. | Every brief warning in the closing run carries `aggregate budget of 15000 ms was split into 11250 ms retrieval and 3750 ms dated-evidence fetch` (probes `t12`, `m01`–`m14`, `x10`). |
| F4 | A deadline exhaustion is not reported as a provider failure. | `empty_state_reason` now prefers `retrieval_failed` only when no provider attempt completed and the deadline was not exhausted. | Probe `t12`: `retrieval_failed` → `no_dated_sources`, because four attempts now complete instead of one being interrupted. |

## Focused suite results

Counts from the all-features run of the closing tree:

| Suite | Result |
|---|---:|
| `tests/knowledge_delta_brief.rs` | 44 passed |
| `tests/mcp_tools.rs` | 49 passed |
| `tests/evidence_contract.rs` | 14 passed |
| `tests/mcp_schema_slimming.rs` | 32 passed |
| `tests/mcp_tool_contract.rs` | 30 passed |
| `tests/static_guards.rs` | 72 passed |

## Retained live probe comparison

The closing round is retained under `~/eggsearch-evidence/2026-12-07/trial-r9/fixed/`, with the probe identifiers and metadata enumerated by its `manifest.json`.

| Probe | Before | After |
|---|---|---|
| `t12-kb-model-canonical` | 15,058 ms; attempted 1, completed 0, interrupted 1; `retrieval_failed`; `fetch_attempted: 0`. | 4,143 ms; attempted 20, completed 4, interrupted 0; `no_dated_sources`; the split is named in every provider warning. |
| `m01-claude-canonical` | 15,042 ms; attempted 1, completed 0, interrupted 1. | 4,101 ms; attempted 20, completed 4, interrupted 0. |
| `m06-minimax-none` | 15,006 ms; attempted 7, completed 3, interrupted 2. | 4,076 ms; attempted 20, completed 4, interrupted 0. |
| `x10-kb-override-prefer-live` | 15,013 ms; attempted 7, completed 2, interrupted 2; `fetch_attempted: 0`, `fetch_invoked: false`, `document_dates.sampled: 0`; `retrieval_deadline_exhausted`. | 4,941 ms; attempted 20, completed 8, interrupted 0; `fetch_attempted: 3`, `fetch_invoked: true`, `document_dates.sampled: 3`; `all_sources_at_or_before_cutoff`. |

The probes whose selected card set was empty report `fetch_candidates: 0` in both rounds: the live keyless providers were blocked or timed out on that day, so no card existed to date. The dated-evidence path is therefore proven live by `x10`, which did select cards, and by the mock regression, which is deterministic. The fetch pass reached the comparison stage and reported `all_sources_at_or_before_cutoff` — dated evidence compared against the cutoff — instead of a deadline.

## Measured surface

The M015 change adds no advertised text: the `knowledge_brief` input schema is unchanged by the budget split.

| Surface | Measured on the closing tree | Unchanged ceiling | Margin |
|---|---:|---:|---:|
| Full `tools/list` | 34,049 bytes; SHA-256 `f053072e34740ed5aca20a08f936f4d2fb309f2760c96e7e2355edf7b6fd2067`; fingerprint `bab346d4c88b2bc2` | ≤ 34,062 bytes | 13 bytes |
| Compact `tools/list` | 21,734 bytes; fingerprint `f32e9623e23dd93d` | < 22,114 bytes | 380 bytes |
| All tool definitions | 34,039 bytes | ≤ 34,052 bytes | 13 bytes |

## Gate result

- `RUSTUP_TOOLCHAIN=1.89.0 make check` passed on the closing tree: `GATE_EXIT:0`, 103 suites, 6,970 tests. The log is `/tmp/m015-m017-check.log`.
- The gate caught one regression during the closing pass: the M017 range checks pushed `src/mcp/tools/batch_fetch.rs` to 1,606 lines, over the 1,600-line ceiling. The shared `ToolError::zero_budget_rejection` helper brought the module to 1,588 lines without a ratchet entry.

## Closure

M015 is closed on the verified closing tree: all five work packages are delivered, the dated-evidence pass is reachable and proven live, and the canonical gate passed. M007 and M009 remain `closed`.
