# M053 — A Zero-Card web_search Does Not Say Why It Is Empty

Status: closed
Date: 2026-12-11
Owner: `web_search` empty-result classification
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `8edd2d6` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-137-g8edd2d6`), clean working tree
Predecessor (closed, not reopened): M009 (deadline and empty-state truth), M012 (retrieval bounds), M024/M027 (empty-state vocabulary), M037 (degraded envelopes), M038 (blocked vs parse break). This plan extends the empty-state contract to the zero-card success envelope.
Registered by: the 2026-12-11 agent trial r13; evidence `~/eggsearch-evidence/2026-12-11/trial/TRIAL.md` and `web_search_scoped.json`.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M053.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: a bounded result states its bound, and a zero-card result states why it has no cards.
- `plans/001-terminology-and-domain-model.md` §1: evidence absence and retrieval failure are different facts and never share one silent zero.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (keyless metasearch and deterministic retrieval).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Corrective. The response is honest that it has no cards but not why; an agent cannot tell an absence from a filter from a failure.

## Current implementation evidence at `8edd2d6`

### A1 — one completed job, two failed jobs, zero cards

`web_search_scoped.json` (query `reciprocal rank fusion`, `include_domains: ["arxiv.org"]`, `freshness: "year"`) returns `results: []` with `retrieval_status: {"attempted_job_count": 3, "completed_job_count": 1, "failed_job_count": 2, "has_absences": false, "has_failures": true, "has_truncation": false}` and `excerpt_economy.considered_count: 0`. The warnings are `provider_failed` (Brave 429), `provider_timeout` (DuckDuckGo), `domain_filters_local`, and `freshness_unenforced`. The general query on the same topic returned five cards from the same three providers in 15 s.

The one completed job's candidates are not reported: the response cannot say whether the completed provider returned zero candidates, or its candidates were removed by the local domain filter. `retrieval_status.has_absences` is `false` although there are no cards, and `next_actions` is empty.

### A2 — the follow-up contract deliberately publishes nothing

`src/meta/recipe_catalog.rs:126-158` returns no action when `source_ids` is empty, and `docs/tool-matrix.md:87` says a pointer that could not be made executable is omitted. `docs/tool-matrix.md:254` says responses distinguish evidence absence (`no_matching_evidence_found`) from retrieval failure (`provider_failed`, `deadline_prevented_completion`); `web_search` publishes job counts but no absence kind and no filter counts. `docs/tool-matrix.md:7` covers only the total-failure `upstream_failed` envelope.

## Objective

1. A zero-card `web_search` response carries an explicit `retrieval_status.empty_state_reason` drawn from the documented vocabulary: `no_matching_evidence_found` when a completed provider returned no candidates, `filters_excluded_all_candidates` when local domain filters removed every candidate, `provider_failed` when no provider completed, and `deadline_prevented_completion` when the deadline cut every attempt.
2. When a local filter ran, `retrieval_status.selection_counts` reports `candidates_before_filters`, `candidates_after_filters`, and `filtered_out`, so the reason is checkable against the response.
3. A response with at least one card keeps its current shape; the new fields are only required for the zero-card envelope.
4. `next_actions` stays empty when no executable pointer can be bound; the plan does not invent a retry.

## Non-goals

- Do not add a new tool, argument, or provider.
- Do not change scoring, ranking, the local filter, or `upstream_failed`.
- Do not require a follow-up action where none can be bound.
- Do not reopen M009, M012, M024, or M037.

## Options considered

- **Add `empty_state_reason` and filter counts to `retrieval_status` (chosen).** It is additive, uses the documented vocabulary, and keeps the existing counters.
- **Add a full `retrieval_summary` like `knowledge_brief` (rejected).** It duplicates the job counters and grows every response for a fact only the zero-card envelope needs.
- **Add only a warning (rejected).** A warning is prose; a host cannot branch on `filters_excluded_all_candidates` versus `no_matching_evidence_found`.

## Invariants that cannot regress

- A non-zero response keeps its current fields and values.
- A total provider failure still returns `upstream_failed`.
- The existing counters and warnings keep their meanings.
- The advertised surface does not move.

## Expected production changes

- `src/core/search.rs` (or the search response type): the two optional fields.
- `src/mcp/tools/web_search.rs`: classify the empty result from the selection stage counts.
- Tests: one probe per reason; `docs/tool-matrix.md:7` and `:254`.

## Migration and compatibility

Additive fields on a zero-card response only; no existing field changes type or meaning.

## Ordered work packages

1. **WP1 — Count the stages.** Retain, per completed provider, the candidate count before local domain filtering and after it, and whether the filter ran.
2. **WP2 — Classify.** Add `empty_state_reason` and `selection_counts` when `results` is empty; keep them out of a non-zero response.
3. **WP3 — Tests.** Pin all four reasons: a filter that excludes all candidates, a completed provider with zero candidates, all providers failed, and a deadline that cut all attempts; assert a positive response carries neither field.
4. **WP4 — Docs.** Extend `docs/tool-matrix.md:7` and the `:254` sentence.
5. **WP5 — Mutation.** Remove the reason from the filtered probe; observe WP3 fail; revert.
6. **WP6 — Verify and record.** Focused suites, canonical gate, closure record, registry and addendum rows.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test web_search_integration
    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib mcp::
    RUSTUP_TOOLCHAIN=1.89.0 make check

## Acceptance criteria

1. The filtered probe reports `filters_excluded_all_candidates` with a positive `candidates_before_filters` and zero `candidates_after_filters`.
2. A completed provider with zero candidates reports `no_matching_evidence_found`; an all-failed run keeps `upstream_failed`; a deadline-cut run reports `deadline_prevented_completion`.
3. A response with one card carries neither new field.
4. `make check` exits 0.

## Stop conditions

- If the selection stage does not retain the pre-filter count, add the count at the seam that already filters and record the site.
- Do not invent a reason when the provider outcome is unknown; if the stage cannot be classified, report `no_matching_evidence_found` only when a provider completed with zero candidates.

## Required closure evidence

- The four probe payloads and the non-zero control.
- The mutation failure and reverted state.
- Focused and gate logs under `~/eggsearch-evidence/2026-12-11/m053/`.
- The closure record plus the registry and addendum rows.
