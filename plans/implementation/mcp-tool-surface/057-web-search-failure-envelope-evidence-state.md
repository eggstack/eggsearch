# M057 — A Total `web_search` Failure Drops the Reason Its Adapter Classified

Status: closed
Date: 2026-12-12
Owner: `web_search` total-failure envelope
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `455ea3c` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-146-g455ea3c`), clean working tree
Predecessor (closed, not reopened): M053 (the zero-card evidence state this plan completes at the tool entry point), M009 (deadline and empty-state truth), M037 (degraded envelopes), M038 (blocked versus parse break).
Registered by: the 2026-12-12 post-closure audit of M050-M055; evidence `~/eggsearch-evidence/2026-12-12/audit-m050-m055/audit.md` and probe log `~/eggsearch-evidence/2026-12-12/m057/before-probe.log`.

Why ready and not proposed: the adapter already classifies both runs, so the change is a projection addition to the existing error `data`. No reason, threshold, provider, or policy decision is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M057.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: a zero-card result states why it has no cards, and evidence absence is a different fact from retrieval failure.
- `plans/001-terminology-and-domain-model.md` §1: the vocabulary that names a zero-card reason names it on every surface that reports the run.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (keyless metasearch and deterministic retrieval).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Corrective. A run in which every attempt was cut by the deadline and a run in which every provider failed on its own produce the same tool envelope with no reason, so an agent cannot tell a transient budget from a provider-side failure without parsing `providers_failed[].error_class`.

## Current implementation evidence at `455ea3c`

### A1 — the tool envelope drops the reason the adapter computed

`~/eggsearch-evidence/2026-12-12/m057/before-probe.log` drives both failures through `run_web_search` and through the adapter that serves it:

| Run | Tool envelope | Tool `data` keys | Adapter `retrieval_summary` |
|---|---|---|---|
| one provider cut at 150 ms | `upstream_failed` | `mode, next_actions, providers_failed, providers_queried, query, routing_decision, structured_warnings, trust_markers, warnings` | `empty_state_reason: deadline_prevented_completion`, `deadline_interrupted_count: 1` |
| two providers failed (503, network) | `upstream_failed` | the same nine keys | `empty_state_reason: provider_failed`, `attempted_job_count: 2`, `completed_job_count: 0`, `failed_job_count: 2` |

The adapter sets `summary.empty_state_reason` and `summary.selection_counts` whenever `results` is empty (`src/meta/adapter/web.rs:483-494`), and both runs report zero cards, so the reason is computed for each. The tool’s failure branch (`src/mcp/tools/web_search.rs:292-334`) publishes `providers_failed`, `warnings`, `structured_warnings`, `routing_decision`, and `next_actions`, and omits the summary and its status. The projection gap is the whole defect: no classification is missing below the boundary.

### A2 — M053’s criterion 2 is met only below the entry point

M053’s objective 1 says a zero-card `web_search` response carries an explicit `retrieval_status.empty_state_reason`, and its criterion 2 wants a deadline-cut run to report `deadline_prevented_completion`. Its closure record reaches both through `MetadataSearchAdapter::web_search` plus `project_with_limits`, discloses that placement as a structural deviation, and records the consequence as a known limitation: “The `upstream_failed` envelope still carries no reason from this vocabulary.” A1 is the tool-level run the plan’s own evidence describes, and it reports neither value. `docs/tool-matrix.md:7` documents the total-failure `data` without a reason, so `docs/tool-matrix.md:254`’s sentence that responses distinguish absence from retrieval failure does not hold for the response that reports the failure as an error.

## Objective

1. A total-failure `web_search` keeps `code: upstream_failed` and its message, and its `data` carries `retrieval_status` in the same shape the compact projection publishes, with `empty_state_reason` drawn from the same vocabulary (`provider_failed` or `deadline_prevented_completion`) and the selection counts.
2. The reason is read from the adapter’s own summary, not recomputed at the tool boundary.
3. A total failure whose summary is absent keeps today’s `data`; the tool does not invent a reason.
4. `docs/tool-matrix.md:7` and `:254` state the failure envelope’s reason, and the advertised surface stays byte-identical.

## Non-goals

- Do not change the envelope code, the message, `providers_failed`, `warnings`, `structured_warnings`, `next_actions`, or the adapter’s classification.
- Do not add a reason, rename the vocabulary, or change a success payload.
- Do not add the diagnostic `retrieval_summary` object to the error `data`: `providers_failed` and `warnings` already carry the per-provider facts, and the compact status is the shape a caller already reads.

## Options considered

- **Add `retrieval_status` to the failure `data` (chosen).** It is additive, uses the shape compact success already publishes, and completes criterion 2 at the entry point.
- **Add `retrieval_summary` as well (rejected).** It duplicates `providers_failed` and grows every total failure for facts the error data already carries.
- **Correct only the docs and the M053 record (rejected).** The adapter already computes the reason; the truthful response is one field away, and the plan’s stop condition forbids reporting a cause the pipeline did not classify while the pipeline did classify it.

## Invariants that cannot regress

- A success response is unchanged: a zero-card success carries the two fields, a non-zero success carries neither.
- The failure envelope keeps `code: upstream_failed` and the `all providers failed: ...` message.
- `retrieval_status` keeps the compact key set and the `before - after == filtered_out` identity.
- The advertised surface is byte-identical.

## Expected production changes

- `src/mcp/tools/web_search.rs`: build `retrieval_status` from `resp.evidence_postprocess.retrieval_summary` in the failure branch and add it to `data`.
- `src/mcp/projection.rs`: share the compact status builder with the error path; the projected bytes stay identical for a success payload.
- `tests/web_search_integration.rs`: retarget `web_search_all_providers_failed_keeps_upstream_failed_without_empty_state` so it asserts the envelope and the reason instead of the field’s absence, and add the tool-level deadline-cut test.
- `docs/tool-matrix.md:7` and `:254`.

## Migration and compatibility

Additive on the error `data` only. A caller that reads the error payload gains `retrieval_status`; a caller that switches on `code` is unaffected. No success payload, reason, or count changes.

## Ordered work packages

1. **WP1 — Project the status.** Expose the compact status builder and add `retrieval_status` to the failure `data` when the summary is present.
2. **WP2 — Tests.** Retarget the all-failed test and add the tool-level deadline-cut test; keep the one-card control.
3. **WP3 — Docs.** `docs/tool-matrix.md:7` and `:254`.
4. **WP4 — Mutation.** Drop the field, observe WP2 fail, restore.
5. **WP5 — Verify and record.** Focused suites, canonical gate, closure record, registry and addendum rows.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test web_search_integration
    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib mcp::
    RUSTUP_TOOLCHAIN=1.89.0 make check

## Acceptance criteria

1. The two-provider failure reports `provider_failed` with `attempted_job_count: 2`, `completed_job_count: 0`, and `failed_job_count: 2`, and keeps the `upstream_failed` envelope.
2. A tool-level run whose only provider is cut by the deadline reports `deadline_prevented_completion` with `has_failures: true` and `failed_job_count: 1`.
3. A success with one card carries neither `retrieval_status` nor `empty_state_reason`.
4. `make check` exits 0.

## Stop conditions

- If a failure path has no summary, keep its `data` unchanged and record the path rather than inventing a reason.
- Do not change the vocabulary, the envelope, the message, or the adapter’s classification.

## Required closure evidence

- The before probe and the after payloads for both failures, plus the control.
- The mutation failure and the reverted state.
- Focused and gate logs under `~/eggsearch-evidence/2026-12-12/m057/`.
- The closure record plus the registry and addendum rows. The record discloses that M053’s structural deviation and known limitation were incomplete, without rewriting that record.
