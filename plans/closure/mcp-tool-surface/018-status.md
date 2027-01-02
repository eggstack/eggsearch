# M018 — Knowledge Brief Deadline Classification Truth: Closure Record

Status: closed
Date: 2026-12-08
Baseline: `eedc91e` (`release/v0.4.5`, M015, M016, and M017 closed)
Closing change set: `81cf66f` (the M018, M019, and M020 code, tests, and documentation), `2e35754` (the closure records and the plan, registry, and addendum updates), `5cd84ab` (the line-range citations in the M018 and M020 closure records), `632c8b7` (the fetch in-module test count in the M020 closure record), and `65ca884` (the final gate-log citation in the three closure records).
Plan: `plans/implementation/mcp-tool-surface/018-knowledge-brief-deadline-classification-truth.md`
Evidence: `~/eggsearch-evidence/2026-12-08/m015-m017-audit/` (baseline, commit `eedc91e`) and `~/eggsearch-evidence/2026-12-08/m018/` (closing re-trial, commit `81cf66f`).

This record captures the completed M018 evidence and verification. The canonical gate passed on the closing tree, and the implementation plan, closure record, registry, and addendum are synchronized to `closed`.

M009 and M015 remain `closed`; none of their acceptances is reopened or withdrawn. M015's split, its floor and ceiling, its warning text, and the reachability of the dated-evidence fetch pass are unchanged, and the per-attempt divisor remains M021's subject.

## Delivered work

| WP | Change | Evidence |
|---|---|---|
| WP1 | The brief now consumes the web fan-out's existing attempt ledger instead of inferring cuts from a warning the web path never emits. `cut_provider_ids` reads `evidence_postprocess.retrieval_summary.dimensions` and collects the `provider_id`s whose `attempt_outcome` is `InterruptedByDeadline`; the adapter already appends those rows with `deadline_interrupted: true` for every queried provider that never answered. This is the plan's preferred mechanism: no field was added to `WebSearchResponse` and the response shape did not change. The warning-prefix inference is retained only as a disclosed fallback for an adapter that publishes no attempt-derived ledger. | `src/meta/knowledge_delta/execute.rs:833-855` (`cut_provider_ids`), `:279`; `src/meta/adapter/web.rs:409-435` (the adapter block the brief now reads) |
| WP2 | A `timeout` failure belonging to a cut provider becomes `InterruptedByDeadline` with `deadline_interrupted: true` and keeps `error_class: timeout`; a `timeout` failure not belonging to a cut provider stays `TimedOut`. A provider that reports its own timeout is therefore never relabelled. | `src/meta/knowledge_delta/execute.rs:857-912` (`record_attempts`) |
| WP3 | The empty-state selection is an ordered truth table: no cutoff resolved → `no_cutoff_resolved`; zero live providers with at least one cut attempt → `retrieval_deadline_exhausted`; zero live providers with no cut attempt → `retrieval_failed`; the loop-level deadline branch and the existing ladder are unchanged. `zero_provider_live` gates the deadline rule, so a completed provider that produced no dated card keeps `no_dated_sources`. | `src/meta/knowledge_delta/execute.rs:594-618` |
| WP4 | The per-attempt test now asserts the outcome the plan requires and its fixture separates the two 5,000 ms bounds, so the cap rather than the adapter default is what binds. Four new tests and the missing no-fetcher negative control were added. | `tests/knowledge_delta_brief.rs:769` (`a_per_attempt_timeout_preserves_fast_provider_results_and_names_the_split`), `:826` (`a_provider_raised_timeout_stays_a_provider_failure`), `:877` (`all_providers_cut_reports_the_deadline_not_a_failure`), `:925` (`a_completed_no_card_retrieval_keeps_no_dated_sources`), `:965` (`an_index_brief_reports_no_interruption`), `:995` (`brief_without_fetcher_keeps_the_full_retrieval_budget`) |
| WP5 | The four M015 test-name citations were corrected in place in the M015 plan and in its closure record; status, baseline, and conclusions are untouched. | `plans/implementation/mcp-tool-surface/015-knowledge-brief-retrieval-budget-and-dated-evidence-fallback.md:192-195`; `plans/closure/mcp-tool-surface/015-status.md:18`, `:19`, `:28`, `:29`, `:30` |
| WP6 | The canonical gate ran and the three retained probes were re-run live; the table is below. | `~/eggsearch-evidence/2026-12-08/m022-audit/gate-closing.log` (`GATE_EXIT:0`); `~/eggsearch-evidence/2026-12-08/m018/out/` |

### Mechanism chosen

The plan offered two mechanisms and required the choice to be recorded. The preferred one was taken: the adapter's per-attempt ledger already carries `provider_id` and `attempt_outcome` for every queried provider, so the brief joins its own rows to it and no response field was added. The plan's rejected alternative — a call-level boolean — would have relabelled `MockFailure::Timeout`, a provider-raised timeout, as a deadline interruption; the negative control `a_provider_raised_timeout_stays_a_provider_failure` fails that design and is in the suite.

## Requirement-to-evidence matrix

| # | Requirement | Regression evidence | Live evidence |
|---|---|---|---|
| F1 | The aggregate-deadline inference no longer stands in for the fan-out's attribution. | `cut_provider_ids` reads the attempt ledger; `a_provider_raised_timeout_stays_a_provider_failure` asserts that a hanging provider and a `MockFailure::Timeout` provider under one cap produce one `interrupted_by_deadline` row and one `timed_out` row. | Probe `t12-kb-model-canonical`: the four `yahoo` rows are two `timed_out` and two `interrupted_by_deadline`, while `brave` and `duckduckgo` are four and four `interrupted_by_deadline`; the classification is per attempt, so one provider contributes to both counters in one run. |
| F2 | The counter agrees with the deadline warning it is printed beside. | `a_per_attempt_timeout_preserves_fast_provider_results_and_names_the_split` asserts `deadline_interrupted_count >= 1` and the hanging provider's `interrupted_by_deadline` outcome, with the two bounds separated. | `deadline_interrupted_count` moves from 0 to 12 (`x10`), 10 (`t12`), and 11 (`m06`), and `timed_out_count` falls from 12 to 0, 13 to 2, and 7 to 1 respectively. Every probe that reports cut attempts now reports them in the deadline counter. |
| F3 | The adapter's own distinction is preserved, not discarded. | `a_provider_raised_timeout_stays_a_provider_failure` and `a_completed_no_card_retrieval_keeps_no_dated_sources` keep the other outcomes distinct. | The `t12` attempt ledger shows `success_zero_results` for `osv` and `failed` for `startpage` alongside the deadline and timeout rows; the four outcome kinds coexist in one brief. |
| F4 | An all-cut retrieval names the budget, not the providers. | `all_providers_cut_reports_the_deadline_not_a_failure` asserts `retrieval_deadline_exhausted`, a positive `deadline_interrupted_count`, and `not_evidence_of_absence: true`. | The all-cut branch was not reached by the three retained live probes: each had at least one provider complete, so the empty state stayed `no_dated_sources`. The branch is covered by the suite only, and is recorded as not observed live. |

## Focused suite results

| Suite | Result |
|---|---:|
| `tests/knowledge_delta_brief.rs` | 54 passed |
| `tests/knowledge_delta_catalog.rs` | 36 passed |
| `tests/mcp_tools.rs` | 49 passed |
| `tests/static_guards.rs` | 72 passed |
| `src/core/knowledge_delta.rs` in-module tests | 5 passed |

## Retained live probe comparison

| Probe | Before | After |
|---|---|---|
| `x10-kb-override-prefer-live` | 20 attempted, 8 completed, `timed_out_count` 12, `deadline_interrupted_count` 0, `failed_job_count` 12, empty state `all_sources_at_or_before_cutoff`. | 20 attempted, 4 completed, `timed_out_count` 0, `deadline_interrupted_count` 12, `failed_job_count` 16, empty state `no_dated_sources`. |
| `t12-kb-model-canonical` | 20 attempted, 4 completed, `timed_out_count` 13, `deadline_interrupted_count` 0, `failed_job_count` 16, empty state `no_dated_sources`. | 20 attempted, 4 completed, `timed_out_count` 2, `deadline_interrupted_count` 10, `failed_job_count` 16, empty state `no_dated_sources`. |
| `m06-minimax-none` | 20 attempted, 4 completed, `timed_out_count` 7, `deadline_interrupted_count` 0, `failed_job_count` 16, empty state `no_dated_sources`. | 20 attempted, 4 completed, `timed_out_count` 1, `deadline_interrupted_count` 11, `failed_job_count` 16, empty state `no_dated_sources`. |

All three probes are live searches against 20 provider attempts, so the completed and failed counts vary with provider health between runs; the classification is the change under test. `t12` and `m06` keep `no_dated_sources`, which is the control WP3 requires, because `zero_provider_live` gates the new deadline rule. `x10` moved from `all_sources_at_or_before_cutoff` to `no_dated_sources` because fewer providers completed in this run, not because the empty-state rule changed for it.

The `timed_out_count` values that remain after the change are provider-raised timeouts, and the classification is per attempt rather than per provider: in `t12` two of the four `yahoo` rows are `timed_out` while the other two, like all four `brave` and all four `duckduckgo` rows, are `interrupted_by_deadline`.

M018's plan anticipated a run shaped like `t12` reporting 13 interruptions for its 13 cut attempts, and the retained closing payload does not reproduce that number. The closing payload reports `deadline_interrupted_count: 10` and `timed_out_count: 2` against the pre-change `timed_out_count` of 13, and its 20 attempts decompose as `yahoo` 2 `timed_out` + 2 `interrupted_by_deadline`, `brave` 4 and `duckduckgo` 4 `interrupted_by_deadline`, `startpage` 4 `failed` with `error_class: blocked`, and `osv` 4 `success_zero_results`. The pre-change 13 was 10 cut rows, 2 provider-raised `yahoo` timeouts, and 1 `startpage` row that was a timeout at the baseline and is a blocked page in the closing run, so the count was never 13 cut attempts; it was every timeout-shaped row counted under one name. The criterion's substance holds on the retained payload — every cut attempt is counted as an interruption, no provider-raised timeout is counted as one, and the empty state stays `no_dated_sources` — and only its count needed reconciling. Payloads: `~/eggsearch-evidence/2026-12-07/trial-r9/fixed/out-trial/t12-kb-model-canonical.json` (baseline) and `~/eggsearch-evidence/2026-12-08/m018/out/t12-kb-model-canonical.json` (closing).

## Measured surface

| Surface | Measured on the closing tree | Unchanged ceiling | Margin |
|---|---:|---:|---:|
| Full `tools/list` | 34,049 bytes; SHA-256 `f053072e34740ed5aca20a08f936f4d2fb309f2760c96e7e2355edf7b6fd2067`; fingerprint `bab346d4c88b2bc2` | ≤ 34,062 bytes | 13 bytes |
| Compact `tools/list` | 21,734 bytes; fingerprint `f32e9623e23dd93d` | < 22,114 bytes | 380 bytes |
| All tool definitions | 34,039 bytes | ≤ 34,052 bytes | 13 bytes |

The `empty_state_reason` vocabulary was already in the schema, and no argument, warning code, or advertised property was added, so the surface did not move.

## Gate result

- `RUSTUP_TOOLCHAIN=1.89.0 make check` passed on the closing tree: `GATE_EXIT:0`. The run is 105 test-binary invocations and 6,989 tests passed, 0 failed, 32 ignored. The `--all-features` lane alone is 103 invocations and 6,985 passed, of which 99 are distinct integration suites; the remaining two invocations are the feature-off parity reruns (`documents` and `mcp_schema_slimming -- build_variant`) and account for the other four passes. Log: `~/eggsearch-evidence/2026-12-08/m022-audit/gate.log`.
- `python3 packaging/check-planning-consistency.py` reported `planning-consistency: ok` inside the gate.

## Known limitations

- `retrieval_failure_message` was left unchanged and is out of scope for this milestone. The all-cut brief therefore emits both the aggregate `every selected provider failed; …` sentence and the `knowledge_brief_retrieval_deadline_exhausted: …` sentence; the deadline reason is the one that names the budget, and the aggregate sentence still describes the attempts that failed.
- The all-cut empty-state branch was not observed live. Every retained live probe had at least one provider complete, so the branch is covered by the suite and is recorded as not observed live.

## Closure

M018 is closed on the verified closing tree: all six work packages are delivered, the brief reads the fan-out's own attempt ledger, a cut attempt is classified as a deadline interruption while a provider-raised timeout is not, the counter agrees with the warning it is printed beside, and the canonical gate passed.
