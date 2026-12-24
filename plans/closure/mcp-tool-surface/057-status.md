# M057 A Total `web_search` Failure States the Reason Its Adapter Classified — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/057-web-search-failure-envelope-evidence-state.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M057

Implementation: `d9b6ba4` on `release/v0.4.5`, registration `4ff4c52`, planning baseline `455ea3c` (`eggsearch 0.4.5`, `v0.4.5-146-g455ea3c`).

Decision authority: ADR-0006 (keyless metasearch and deterministic retrieval) and ADR-0022 (the MCP tool surface and its response contract) are untouched. The envelope code, its message, `providers_failed`, `warnings`, `structured_warnings`, `next_actions`, every success payload, the empty-state vocabulary, and every advertised byte are unchanged; the milestone adds one field to the error `data`.

## Defect

Probe `~/eggsearch-evidence/2026-12-12/m057/before-probe.log` drove both failures through `run_web_search` and through the adapter that serves it.

| Run | Tool envelope | Tool `data` keys | Adapter `retrieval_summary` |
|---|---|---|---|
| one provider cut at 150 ms | `upstream_failed` | `mode, next_actions, providers_failed, providers_queried, query, routing_decision, structured_warnings, trust_markers, warnings` | `empty_state_reason: deadline_prevented_completion`, `deadline_interrupted_count: 1` |
| two providers failed (503, network) | `upstream_failed` | the same nine keys | `empty_state_reason: provider_failed`, `attempted_job_count: 2`, `completed_job_count: 0`, `failed_job_count: 2` |

1. The adapter sets `summary.empty_state_reason` and `summary.selection_counts` whenever `results` is empty (`src/meta/adapter/web.rs:492`), and both runs report zero cards, so the reason was computed for each. The tool's failure branch (`src/mcp/tools/web_search.rs:292-334`) published `providers_failed`, `warnings`, `structured_warnings`, `routing_decision`, and `next_actions` and omitted the summary and its status, so the two runs were indistinguishable without parsing `providers_failed[].error_class`.

2. M053 met its criterion 2 only below the entry point. Its closure record reaches `deadline_prevented_completion` through `MetadataSearchAdapter::web_search` plus `project_with_limits`, discloses that placement under `## Structural deviation from the plan`, and records the consequence as a known limitation: the `upstream_failed` envelope carries no reason from this vocabulary, so a caller that reads only the error path does not see `provider_failed`, and changing that envelope is outside that plan. The limitation treated the missing reason as an envelope property, while the classification already existed and only the projection at the entry point was absent. M053's record is a SHA-specific snapshot and is not rewritten; this record and the addendum row disclose that its known limitation was incomplete.

## Change

1. `src/mcp/tools/web_search.rs:316-321` builds `retrieval_status` from `resp.evidence_postprocess.retrieval_summary` and `:335-337` inserts it into `data` only when the summary is present, so a path with no summary keeps today's `data`. The reason is read from the adapter, not recomputed at the tool boundary.

2. `src/mcp/projection.rs:852` makes `retrieval_status_minimal` visible to the tool, so the error carries the same compact shape a zero-card success already publishes, including the `before - after == filtered_out` identity.

3. `tests/web_search_integration.rs:602` retargets `web_search_all_providers_failed_keeps_upstream_failed_and_names_the_reason` at the envelope and the reason instead of the field's absence, and `:642` adds `web_search_all_attempts_cut_by_the_deadline_name_the_deadline_on_the_error`, which cuts the only provider with a 150 ms `timeout_ms` and asserts `deadline_prevented_completion` with one failed job. The one-card control still asserts that neither field is present.

4. `docs/tool-matrix.md:7` states that the total-failure `data` carries `retrieval_status` with the same `empty_state_reason` and `selection_counts` a zero-card success publishes, and `:254` states the same for the failure envelope. `docs/test-inventory.md:25` moves to 92 tests.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | The two-provider failure reports `provider_failed` with `attempted_job_count: 2`, `completed_job_count: 0`, and `failed_job_count: 2`, and keeps the `upstream_failed` envelope | After-probe `FAILED_TOOL_CODE=upstream_failed` and `FAILED_TOOL_STATUS` carries `empty_state_reason: provider_failed` with counts 2/0/2; `web_search_all_providers_failed_keeps_upstream_failed_and_names_the_reason` asserts it. |
| 2 | A tool-level run whose only provider is cut by the deadline reports `deadline_prevented_completion` with `has_failures: true` and `failed_job_count: 1` | After-probe `CUT_TOOL_STATUS` carries `empty_state_reason: deadline_prevented_completion`, `has_failures: true`, and counts 1/0/1; `web_search_all_attempts_cut_by_the_deadline_name_the_deadline_on_the_error` asserts it. |
| 3 | A success with one card carries neither `retrieval_status` nor `empty_state_reason` | After-probe `CARD_TOOL_HAS_STATUS=false`, which prints true only when both fields are absent. |
| 4 | `make check` exits 0 | `~/eggsearch-evidence/2026-12-12/gate-m056-m057.log` ends `GATE_EXIT: 0`. |

## After-probe

`~/eggsearch-evidence/2026-12-12/m057/after-probe.log` prints the two error payloads and the control:

```
CUT_TOOL_CODE="upstream_failed"
CUT_TOOL_STATUS={"attempted_job_count":1,"completed_job_count":0,"empty_state_reason":"deadline_prevented_completion","failed_job_count":1,"has_absences":false,"has_failures":true,"has_truncation":false,"selection_counts":{"candidates_after_filters":0,"candidates_before_filters":0,"filtered_out":0}}
FAILED_TOOL_CODE="upstream_failed"
FAILED_TOOL_STATUS={"attempted_job_count":2,"completed_job_count":0,"empty_state_reason":"provider_failed","failed_job_count":2,"has_absences":false,"has_failures":true,"has_truncation":false,"selection_counts":{"candidates_after_filters":0,"candidates_before_filters":0,"filtered_out":0}}
CARD_TOOL_HAS_STATUS=false
```

## Mutation evidence

Removing the `if let Some(status)` insertion left both tests failing: `web_search_all_attempts_cut_by_the_deadline_name_the_deadline_on_the_error` at `tests/web_search_integration.rs:656` failed with `left: Null` against `right: "deadline_prevented_completion"` and printed the whole `upstream_failed` payload, and `web_search_all_providers_failed_keeps_upstream_failed_and_names_the_reason` failed the same way. The insertion was restored and the suite reported 92 passed. Raw output at `~/eggsearch-evidence/2026-12-12/m057/mutation.log`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --features mock --test web_search_integration` | 92 passed, 0 failed |
| `cargo test --locked --all-features --lib mcp::` | 154 passed, 0 failed |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | `GATE_EXIT: 0`; 104 suites, 7,148 passed, 0 failed, 32 ignored |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` on the closing tree | `GATE_EXIT: 0`; 104 suites, 7,148 passed, 0 failed, 32 ignored (`~/eggsearch-evidence/2026-12-12/gate-closing-m056-m057.log`) |

Focused log `~/eggsearch-evidence/2026-12-12/m057/focused.log`; gate log `~/eggsearch-evidence/2026-12-12/gate-m056-m057.log`.

## Migration, security, and documentation

- Migration: additive on the error `data` only. A caller that switches on `code` is unaffected; a caller that reads the payload gains the reason and the selection counts.
- Security: no change. The reason is the adapter's own classification; the milestone adds no input, network call, or file write.
- Documentation: `docs/tool-matrix.md:7` and `:254` state the failure envelope's reason; `docs/test-inventory.md:25` counts 92 tests.

## Known limitations

- The error still omits the diagnostic `retrieval_summary` object. That is the plan's explicit non-goal, so `deadline_interrupted_count` and the per-attempt ledger stay in the adapter's response shape and are not on the error; a caller that needs them reads `providers_failed` and `warnings`.
- M053's closure record still carries the sentence that the `upstream_failed` envelope carries no reason from this vocabulary. That sentence is now false for the tool path, and the record is not rewritten; this record and the addendum row disclose the incompleteness.
- A failure path with no `evidence_postprocess` keeps its former `data`. No shipped path is in that state today, and the tool does not invent a reason, as the plan's stop condition requires.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the reason is still classified below the entry point and projected at two call sites from one builder, so the error `data` and a zero-card success are assembled by different code. That is deliberate: one shape, two callers, and the integration tests tie them.
- Low: M053's structural deviation is repaired at the entry point rather than by moving the classification, so a future failure path that builds its own `data` can drop the status again. Nothing guards that shape today beyond the two failure tests.

## Recommendation

Close M057. Both total-failure causes now name themselves on the error, the envelope and its message are unchanged, and a one-card response carries neither field.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test web_search_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib mcp::
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```
