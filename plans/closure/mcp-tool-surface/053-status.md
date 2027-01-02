# M053 A Zero-Card web_search States Why It Is Empty — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/053-web-search-zero-card-evidence-state.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M053

Implementation: `bc89f75` on `release/v0.4.5`, planning baseline `8edd2d6` (`eggsearch 0.4.5`, `v0.4.5-137-g8edd2d6`). Cherry-picked from `92d6d94`, so its parent in the delivered history is the registration commit `7431a7e`.

Decision authority: ADR-0006 (keyless metasearch and deterministic retrieval) and ADR-0022 (the MCP tool surface) are untouched. No tool, argument, provider, score, or filter moves; the milestone adds two optional response fields to the zero-card envelope only.

## Defect

1. The trial probe `web_search_scoped.json` (query `reciprocal rank fusion`, `include_domains: ["arxiv.org"]`, `freshness: "year"`) returned `results: []` with `retrieval_status: {"attempted_job_count": 3, "completed_job_count": 1, "failed_job_count": 2, "has_absences": false, "has_failures": true, "has_truncation": false}` and `excerpt_economy.considered_count: 0`. The one completed job's candidates were not reported at all, so the response could not say whether that provider returned nothing or its candidates were removed by the local domain filter. `has_absences` was `false` beside zero cards, and `next_actions` was empty.
2. `docs/tool-matrix.md:254` says responses distinguish evidence absence (`no_matching_evidence_found`) from retrieval failure (`provider_failed`, `deadline_prevented_completion`), and `:7` covers only the total-failure `upstream_failed` envelope. `web_search` published job counts but no absence kind and no filter counts, so the documented vocabulary had no field to appear in for a successful zero-card run.

## Change

1. New `src/core/zero_card.rs` (242 lines): `ZeroCardEmptyStateReason` with the four documented values, `SelectionCounts` whose `filtered_out` is the saturating difference of the pre- and post-filter counts, and `classify_zero_card_empty_state()`.
2. `src/core/retrieval_status.rs`: two optional fields on the status and on the diagnostic summary.
3. `src/meta/adapter/selection.rs`: the selection stage records the pre- and post-filter counts and whether a local domain filter ran, so the classification reads measured counts rather than inferring them.
4. `src/meta/adapter/web.rs`: a zero-card response attaches `empty_state_reason` and `selection_counts`; a one-card response attaches neither.
5. `src/mcp/projection.rs`: the compact projection passes both through unchanged, so the fields survive `response_detail: "compact"`.
6. `tests/web_search_integration.rs` gains eight tests covering the four reasons, the positive control, and the filter counts; `docs/tool-matrix.md:7` and `:254` state the fields, the vocabulary, and the `before - after == filtered_out` invariant.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | The filtered probe reports `filters_excluded_all_candidates` with a positive pre-filter count and zero post-filter count | The third payload below reports `candidates_before_filters: 2`, `candidates_after_filters: 0`, and `filtered_out: 2`; `web_search_zero_card_names_the_local_filter_that_removed_every_candidate` asserts it in `tests/web_search_integration.rs`. |
| 2 | A completed provider with zero candidates reports `no_matching_evidence_found`; an all-failed run keeps `upstream_failed`; a deadline-cut run reports `deadline_prevented_completion` | The first payload reports `no_matching_evidence_found` with a completed job and a `success_zero_results` dimension; the fifth reports `deadline_prevented_completion` with two failed attempts and no completion; the all-failed case is asserted to keep the `upstream_failed` envelope, so it carries no reason from this vocabulary. |
| 3 | A response with one card carries neither new field | The last payload lists the six original `retrieval_status` keys and reports both new fields absent. |
| 4 | `make check` exits 0 | The closing gate log cited below carries `GATE_EXIT: 0`. |

## Probe payloads

`~/eggsearch-evidence/2026-12-11/m053/payloads.json` retains the six measured envelopes:

| Scenario | Level | Reason | Counts before / after / filtered out |
|---|---|---|---|
| completed provider, zero candidates | tool, compact and diagnostic | `no_matching_evidence_found` | 0 / 0 / 0 |
| local domain filter removed every candidate | tool, compact | `filters_excluded_all_candidates` | 2 / 0 / 2 |
| provider failure | adapter, compact | `provider_failed` | 0 / 0 / 0 |
| deadline cut every attempt | adapter, compact | `deadline_prevented_completion` | 0 / 0 / 0 |
| positive control, one card | tool, compact | neither field | neither field |

## Structural deviation from the plan

The plan's objective 1 seats all four reasons in the response vocabulary. `provider_failed` and `deadline_prevented_completion` are reachable at the adapter and projection seam, not on a tool-level success, because a run in which no provider completes keeps the `upstream_failed` envelope that `docs/tool-matrix.md:7` documents. The plan's stop condition directs that the classification be reported honestly rather than invented, so the reason is attached wherever a zero-card status exists and the all-failed envelope is left unchanged. The two reasons are therefore asserted through `MetadataSearchAdapter::web_search` plus `project_with_limits` rather than through the tool entry point, and that seam is what the payload above records.

## Mutation evidence

`classify_zero_card_empty_state` was changed so the filter branch could not return `filters_excluded_all_candidates`. `web_search_zero_card_names_the_local_filter_that_removed_every_candidate` failed at `tests/web_search_integration.rs:510` with `left: String("no_matching_evidence_found")` against `right: "filters_excluded_all_candidates"`, while the payload still carried `candidates_before_filters: 2`, `candidates_after_filters: 0`, and `filtered_out: 2` — the counts were right and the reason was wrong, which is the defect the milestone removes. The file was restored byte-identically and the filter test passed. Raw output at `~/eggsearch-evidence/2026-12-11/m053/mutation.log`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --features mock --test web_search_integration` | 91 passed, 0 failed |
| `cargo test --locked --all-features --lib mcp::` | 154 passed, 0 failed |
| `cargo test --locked --all-features --lib zero_card` | 9 passed, 0 failed |
| `cargo fmt --all -- --check` | clean |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | `GATE_EXIT: 0` |

## Migration, security, and documentation

- Migration: additive. A zero-card success gains two optional fields; a positive response and the `upstream_failed` envelope are byte-identical to the baseline.
- Security: no change. The fields count candidates the pipeline already selected and filtered; no provider response text is added, and the classification reads local counts only.
- Documentation: `docs/tool-matrix.md:7` names the two fields and the invariant `before - after == filtered_out`, and `:254` keeps the absence-versus-failure sentence that the vocabulary now satisfies.

## Known limitations

- Only a local domain filter produces `filters_excluded_all_candidates`. A provider-side filter, a capability skip, or a local `max_results` cut is not classified: the plan's stop condition forbids inventing a reason for a stage that cannot be measured, and the counts report the measured facts instead.
- The `upstream_failed` envelope still carries no reason from this vocabulary, so a caller that reads only the error path does not see `provider_failed`. Changing that envelope is outside this plan.

## Unresolved findings by severity

- None at severity medium or above.
- Low: `selection_counts` is present beside the reason even when the counts are all zero, so a caller cannot tell "no filter ran" from "a filter ran and removed nothing". The reason disambiguates it, and a separate boolean was rejected as a third field for a fact the reason already carries.

## Recommendation

Close M053. A zero-card `web_search` states whether a completed provider found nothing or a local filter removed everything, and the counts make the reason checkable.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test web_search_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib mcp::
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all -- --check
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```
