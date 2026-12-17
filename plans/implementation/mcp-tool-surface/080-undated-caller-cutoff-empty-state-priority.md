# M080 — Undated caller override reports no_cutoff_resolved before the deadline ledger

Status: closed
Date: 2026-12-17
Owner: `knowledge_brief` empty-state classification for an undated caller cutoff
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `0112b7c` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (closed, not reopened): M050 (`plans/closure/mcp-tool-surface/050-status.md`), undated caller cutoff resolution truth; M024 (`plans/closure/mcp-tool-surface/024-status.md`), empty-state and published-only truth. This plan closes the integration path those records left unexercised: the undated empty-state rule is pinned at the `empty_state_reason()` helper, not at the live ledger that runs before it.
Registered by: the 2026-12-17 live agent trial over `mcp stdio` against `0112b7c`; probe `kb_override_unknown` retained under `~/eggsearch-evidence/2026-12-17/agent-trial/probes/kb_override_unknown.json` and copied to `~/eggsearch-evidence/2026-12-17/m080/before/`.

Why ready and not proposed: the documented contract already says an undated caller override resolves no date and reports `no_cutoff_resolved`; the fix only stops the live deadline branches from preempting that rule. No product policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M080.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: an empty result states its cause, and a caller declaration with no date is not a resolved cutoff.
- `plans/001-terminology-and-domain-model.md` §§1, 3: precision `unknown` carries no date, so no cutoff resolved.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0020 (cutoff-aware knowledge brief).
- ADR-0029 (cutoff evidence tiers and derived upper bounds).
- ADR-0006 (deterministic identity and ordering).

## Primary class
Invariant. The live ledger branches in `run_knowledge_brief` test deadline and zero-provider outcomes without checking whether the cutoff has a date, so an undated caller override reports `retrieval_deadline_exhausted` and emits the deadline warning instead of `no_cutoff_resolved` and the caller-declared warning.

## Current implementation evidence at `0112b7c`

### A1 — the outer ladder preempts the unknown-precision arm

- `src/meta/knowledge_delta/execute.rs:619-645` computes `empty_state_reason` before calling the helper: the first branch requires only `cutoff.is_none()`, then a live branch returns `RetrievalDeadlineExhausted` when `selected.is_empty()`, `candidate_delta_count == 0`, `has_deadline_attempt`, and `!has_completed_results`; a third branch returns the same reason when `deadline_exhausted` and `candidate_delta_count == 0`; the `zero_provider_live` branch returns `RetrievalFailed` without a cutoff-date check.
- `src/meta/knowledge_delta/execute.rs:985-1060` (`empty_state_reason()`) already orders `index_disabled` before the unknown-precision arm and returns `NoCutoffResolved` for `DatePrecision::Unknown`, but the outer ladder reaches it only when none of the live branches matched.
- The retained 2026-12-17 live probe `kb_override_unknown` (`cutoff_override.precision: unknown`, no date) records `model_resolution.status: unknown`, `cutoff_disposition: caller_declared_unknown`, `no_temporal_claim: true`, and `empty_state_reason: retrieval_deadline_exhausted`; its structured warning list carries `retrieval_deadline_exhausted` with the message `one or more provider attempts timed out or were interrupted before dated evidence could be compared`, and no `no_cutoff_resolved` warning.
- `docs/tool-matrix.md:13` states that a caller override whose precision is `unknown` resolves no date, reports `status: unknown` with `cutoff_disposition: caller_declared_unknown`, and that its warning says the caller declared an unknown cutoff and that no date was compared. `docs/knowledge-delta-cutoffs.md:160` and `architecture/research.md:302` state the `no_cutoff_resolved` result for a cutoff with no resolved date. M050's closure criterion 3 states the same (`plans/closure/mcp-tool-surface/050-status.md:26`).
- `docs/config.md:852-870` lists the live empty-state reasons; `retrieval_deadline_exhausted` is for an aggregate deadline before a delta candidate with a resolved cutoff, and `no_cutoff_resolved` is the no-cutoff case.

### A2 — why earlier verification did not catch it

- `src/meta/knowledge_delta/execute/caller_cutoff_tests.rs:53-67` (`an_undated_caller_cutoff_is_no_cutoff_resolved_on_a_live_call`) calls `empty_state_reason()` directly with `DateAccounting::default()`, so it bypasses the outer `run_knowledge_brief` ladder where the deadline branches live.
- `src/meta/knowledge_delta/execute/caller_cutoff_tests.rs:70-84` pins `index_disabled` priority on an index call; no test combines an undated override with a deadline-cut or zero-provider live retrieval.
- `tests/knowledge_delta_brief.rs:1755-1800` (`a_live_brief_carries_the_typed_view_beside_an_unverifiable_cutoff`) runs an undated override against a completed successful search with no deadline interruption, so the outer deadline branches are never exercised.

## Objective

1. Compute a `cutoff_has_resolved_date` guard (`cutoff` is `Some` and its date precision is not `Unknown`) and gate the three outer live ledger branches on it: the `has_deadline_attempt` `RetrievalDeadlineExhausted` branch, the `zero_provider_live` `RetrievalFailed` branch, and the `deadline_exhausted` `RetrievalDeadlineExhausted` branch. An undated caller override then falls through to `empty_state_reason()`, which keeps `index_disabled` priority and returns `NoCutoffResolved` for `DatePrecision::Unknown`.
2. Preserve every resolved-cutoff branch byte-for-byte: a day, month, or year override or a published or derived cutoff with a deadline-cut library still reports `retrieval_deadline_exhausted` or `retrieval_failed` as before; an `index` call on a disabled index still reports `index_disabled`; a call with no cutoff still reports `no_cutoff_resolved` and its cutoff_override advice.
3. Add a brief-level integration regression: an undated override with a deadline-cut live retrieval reports `no_cutoff_resolved`, `no_temporal_claim: true`, the caller-declared `knowledge_brief_no_cutoff_resolved` warning, and no `knowledge_brief_retrieval_deadline_exhausted` warning or structured code.
4. Clarify the live empty-state ordering in `docs/tool-matrix.md:13` and `docs/knowledge-delta-cutoffs.md:160`; keep the advertised surface byte-identical and add no warning code, argument, or provider.

## Non-goals

- Do not change `resolve_cutoff_with_facts`, `model_resolution`, `cutoff_disposition`, `no_temporal_claim`, date accounting, or the `cutoff_override` wire contract.
- Do not change the retrieval budget, per-attempt allocation, deadline ledger, retrieval summary dimensions, or attempt outcomes.
- Do not change `empty_state_reason()`'s `index_disabled` priority, its `retrieval_failed` arm (which is not called by the outer ladder), or any other empty-state reason.
- Do not change warning strings, structured warning codes, recommended actions, or the typed warning mapping tables.
- Do not allow an undated override to derive a cutoff, compare a date, or create a delta.
- Do not add a tool, alias, argument, provider, config key, `WarningCode`, fixture, or new dependency; do not edit M050's or M024's closed plan or closure record.

## Invariants that cannot regress

- An undated caller override reports `model_resolution.status: unknown`, `cutoff_disposition: caller_declared_unknown`, no `cutoff_date`, `no_temporal_claim: true`, and zero before/after date counters; it emits the caller-declared `knowledge_brief_no_cutoff_resolved` warning and no warning claiming a date was compared or that a resolved cutoff timed out.
- A resolved day, month, or year cutoff with a deadline-cut live retrieval still reports `retrieval_deadline_exhausted` and the deadline warning; a zero-provider live call with a resolved cutoff still reports `retrieval_failed`.
- An `index` refresh on a disabled index with an undated override still reports `index_disabled`.
- A call with no model and no override still reports `no_cutoff_resolved` with the cutoff_override advice; a day override still reports its resolved date.
- The advertised surface is byte-identical; focused suites and `make check` exit 0; no warning code, fixture, or config change.

## Expected production changes

- `src/meta/knowledge_delta/execute.rs`: add the `cutoff_has_resolved_date` guard beside the `empty_state_reason` computation and gate the three outer ledger branches on it; keep the existing helper call as the fallback.
- `tests/knowledge_delta_brief.rs`: add `an_undated_override_cut_by_the_deadline_reports_no_cutoff_resolved` with an `InterruptAfterFirstSearch`-style or `MockEngine::hang` ledger, small `cfg.search.timeout_ms`, an undated `cutoff_override`, and no evidence fetcher; assert `empty_state_reason: no_cutoff_resolved`, `no_temporal_claim: true`, the caller-declared warning, and no deadline warning or typed deadline code; add a control with a day override that still reports `retrieval_deadline_exhausted`.
- `src/meta/knowledge_delta/execute/caller_cutoff_tests.rs`: add a unit test for the guard helper if the guard is factored as a function; keep the existing helper-level tests unchanged.
- `docs/tool-matrix.md:13` and `docs/knowledge-delta-cutoffs.md:160`: state that an undated caller override reports `no_cutoff_resolved` even when live retrieval ends at the deadline or with no successful provider, because no cutoff date resolved.
- `docs/test-inventory.md`: update measured totals and the `knowledge_delta_brief` suite count.
- `plans/closure/mcp-tool-surface/080-status.md`, `plans/registry.md`, and `plans/subsystems/mcp-tool-surface-corrective-addendum.md`.

## Migration and compatibility
Additive metadata only: the same response fields carry the documented reason for the undated arm. A caller that previously saw `retrieval_deadline_exhausted` with an undated override now sees `no_cutoff_resolved` and the caller-declared warning; a caller that only reads `no_temporal_claim` sees no change. No config migration, provider change, tool argument, warning code, schema, or fixture change is needed.

## Ordered work packages

1. **WP1 — Regress.** Add the integration and control tests; confirm on the pre-fix tree that the undated test fails with `retrieval_deadline_exhausted` and the deadline warning, and retain the log.
2. **WP2 — Guard.** Add `cutoff_has_resolved_date` and gate the three outer live branches on it; keep the helper and all resolved-cutoff outcomes unchanged.
3. **WP3 — Focused suites.** Run the caller-cutoff unit tests, `knowledge_delta_brief`, `caller_cutoff` filters, `mcp_tools`, the `mcp_tool_contract` surface pin, and `static_guards`.
4. **WP4 — Mutation.** Remove the guard from one branch and confirm the new test fails; restore it byte-identically and retain hashes plus the log.
5. **WP5 — Live probe.** Re-run `kb_override_unknown` over `mcp stdio` with the same client and config and retain the after JSON under `~/eggsearch-evidence/2026-12-17/m080/after/`; assert `empty_state_reason: no_cutoff_resolved`, the caller-declared warning, and no deadline warning or typed deadline code.
6. **WP6 — Verify, document, record.** Run the canonical gate, update measured counts and docs, write the closure record, and update the registry and addendum.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib caller_cutoff
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_brief
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tools
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract full_preset_advertisement_is_byte_identical_to_the_pinned_surface
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `src/meta/knowledge_delta/execute.rs`, `src/meta/knowledge_delta/execute/caller_cutoff_tests.rs`, `tests/knowledge_delta_brief.rs`; no new dependency.
- `docs/tool-matrix.md:13`, `docs/knowledge-delta-cutoffs.md:160`, `docs/test-inventory.md`; closure, registry, addendum.
- Module ratchet: `src/meta/knowledge_delta/execute.rs` stays at or below 1,600 lines and 81,920 bytes; `tests/knowledge_delta_brief.rs` is not a source ceiling.

## Acceptance criteria

1. An undated caller override with a deadline-cut live retrieval reports `empty_state_reason: no_cutoff_resolved`, `no_temporal_claim: true`, the caller-declared `knowledge_brief_no_cutoff_resolved` warning and typed `no_cutoff_resolved` code, and neither `retrieval_deadline_exhausted` nor `retrieval_failed` in the reason, string warnings, or structured warnings.
2. An undated caller override with no successful provider (zero-provider live) and with a completed successful search keeps `no_cutoff_resolved`; an `index` refresh with a disabled index still reports `index_disabled`.
3. A day, month, or year override and a published or derived cutoff keep their resolved dates and their existing `retrieval_deadline_exhausted` or `retrieval_failed` outcomes under the same deadline-cut and zero-provider controls; a call with no cutoff keeps `no_cutoff_resolved` and the cutoff_override advice.
4. The post-fix retained live probe `kb_override_unknown` matches the before probe's `model_resolution` shape (`status: unknown`, `cutoff_disposition: caller_declared_unknown`, no `cutoff_date`, `no_temporal_claim: true`) with `empty_state_reason: no_cutoff_resolved` and the caller-declared warning only.
5. New tests fail on the pre-fix tree and against the restored branch guard mutation; focused suites and `make check` exit 0; the advertised surface is byte-identical; `src/meta/knowledge_delta/execute.rs` stays within its ratchet; no tool, argument, schema, warning code, provider, config key, or fixture changes.
6. The closure record, registry row, and addendum row read `closed` with accurate evidence; M050 and M024 stay `closed` and unmodified; registry and addendum keep `active`, M005 `closed`, and M021 `proposed`.

## Stop conditions

- If gating the outer branches changes a resolved-cutoff outcome, the `index_disabled` arm, or the no-cutoff advice, stop and record the conflict rather than broadening the change.
- If a new `WarningCode`, empty-state reason, or fixture is needed, stop: the documented vocabulary already covers this arm.
- If the live rerun has no interrupted or failed attempt, retain the observed ledger and rely on the deterministic integration test; do not edit the test to match a timing-dependent ledger.

## Required closure evidence

- Pre-fix and post-fix probe JSON for `kb_override_unknown` under `~/eggsearch-evidence/2026-12-17/m080/{before,after}/`, with probe id, date, version, and egress class.
- Focused test logs, control tests for the resolved-cutoff and index-disabled arms, mutation log with reverted file hashes, canonical gate log with `GATE_EXIT`, measured test counts, closure record, and registry/addendum updates.
