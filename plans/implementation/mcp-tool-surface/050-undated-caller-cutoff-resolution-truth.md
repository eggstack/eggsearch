# M050 — An Undated Caller Cutoff Reports Itself Resolved and Renders Year Zero

Status: closed
Date: 2026-12-11
Owner: `knowledge_brief` caller-override resolution and cutoff warnings
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `8edd2d6` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-137-g8edd2d6`), clean working tree
Predecessor (closed, not reopened): M024 (empty-state and published-only resolution truth), M032 (cutoff provenance and the `model_id` contract), M040 (identifier semantics). This plan corrects the unknown-precision caller arm those left untouched; it does not reopen them.
Registered by: the 2026-12-11 agent trial r13 over `mcp stdio`; evidence `~/eggsearch-evidence/2026-12-11/trial/TRIAL.md` and `kb_override_unknown.json`.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M050.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: the delivered contract is the product interface, and a response that states a resolution must state what it resolved.
- `plans/001-terminology-and-domain-model.md` §1: one contract, one source of truth; a caller-declared unknown cutoff is not a resolved date.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0020 (cutoff-aware knowledge brief).
- ADR-0029 (cutoff evidence tiers and derived upper bounds).

## Primary class

Corrective. The delivered response makes a false statement about a cutoff the caller declared without a date; no tool, argument, or default changes.

## Current implementation evidence at `8edd2d6`

### A1 — the resolution says resolved with no date

`kb_override_unknown.json` records `cutoff_override: {"date": "", "precision": "unknown", "source": "trial", "reason": "trial override"}` and `model_resolution` with `status: "resolved"`, `origin: "caller_override"`, `precision: "unknown"`, `confidence: "unknown"`, `cutoff_basis: "caller_override"`, `cutoff_date: null`, and `provider_official: false`.

`src/meta/knowledge_delta/execute.rs:1452-1465` sets `"status": "resolved"` and `"cutoff_date": cutoff.date.normalized()` whenever a cutoff is present, so the unknown-precision arm serializes a null date beside a resolved status. `src/core/knowledge_delta.rs:118-128` returns `None` from `normalized()` for `DatePrecision::Unknown`; `:110-115` gives `CalendarDate` a `year` of `0` when the parser leaves it unset.

### A2 — the warning renders the fabricated year

`execute.rs:1004-1021` builds `knowledge_brief_cutoff_unverifiable_no_timestamp_providers` and substitutes `cutoff.date.year.to_string()` when `normalized()` is `None` (`:1012-1015`). The retained warning reads `cutoff resolved to 0 (precision: unknown, origin: caller_override)`. `execute.rs:985-1001` carries the same fallback for the derived warning; a derived cutoff always has a date, so that arm is unreachable today.

### A3 — the empty-state warning tells the caller to pass what they passed

`execute.rs:1030-1036` renders `no_cutoff_resolved` as `no model or caller cutoff resolved; ... pass cutoff_override ...`. In this probe the caller did pass `cutoff_override`; the response reports `coverage.no_temporal_claim: false` beside a null date. `docs/tool-matrix.md:13` says the unverifiable warning names "the resolved date, precision, and origin"; there is no resolved date here.

## Objective

1. A caller cutoff with `precision: "unknown"` reports `model_resolution.status: "unknown"` and `cutoff_disposition: "caller_declared_unknown"`, never `status: "resolved"`, and carries no `cutoff_date`.
2. No cutoff warning renders a fabricated year; the unverifiable warning says the caller declared an unknown cutoff and that no date was compared.
3. Coverage reports `no_temporal_claim: true`; the `no_cutoff_resolved` warning for this arm says the caller's declaration carried no date instead of telling the caller to pass `cutoff_override` again. The index-disabled reason stays `index_disabled` on an index call.
4. Deltas are not compared against an undated cutoff; `not_evidence_of_absence: true` is unchanged.

## Non-goals

- Do not change the model-id ladder, the catalog, the published/derived cutoff ladder, `published_only`, or the retrieval budget.
- Do not add or rename an advertised argument, property, or tool.
- Do not reopen M024, M032, or M040.

## Options considered

- **A distinct status and disposition with no date (chosen).** `unknown` is already the honest status for "no date resolved"; `caller_declared_unknown` says where the declaration came from, and the response stops claiming a date.
- **Keep `resolved` and omit `cutoff_date` (rejected).** It still claims a resolution and leaves a caller to read the null as a serialization accident.
- **Reuse `no_cutoff_resolved` for the status (rejected).** The reason is right, but the status would still be `resolved` and the warning would still tell the caller to pass what they passed.

## Invariants that cannot regress

- A known day, month, or year caller override still reports `status: "resolved"` with its date (probe `kb_override`: 2025-06-01, day).
- A published, derived, `no_published_cutoff`, ambiguous, and conflicted row keeps its current resolution.
- `not_evidence_of_absence` and the empty-state ladder are unchanged apart from the warning text in this arm.
- The advertised surface is unchanged.

## Expected production changes

- `src/meta/knowledge_delta/execute.rs`: the unknown-precision branch of `model_resolution`, `cutoff_unverifiable_warning`, and the `no_cutoff_resolved` warning arm.
- `src/core/knowledge_delta.rs`: the `CutoffDisposition` (or the string constant) gains `caller_declared_unknown`.
- Tests: `src/meta/knowledge_delta/execute/cutoff_warning_tests.rs` and the resolution tests.
- `docs/tool-matrix.md` and `architecture/research.md`: the unknown-precision status, disposition, and warning sentence.

## Migration and compatibility

Additive status/disposition value; no field is removed. A caller that reads `status: "resolved"` for an undated override must now read `unknown`, which is the correction.

## Ordered work packages

1. **WP1 — Resolution.** In `model_resolution`, when the cutoff precision is `Unknown`, emit `status: "unknown"`, `origin: "caller_override"`, `cutoff_disposition: "caller_declared_unknown"`, `confidence: "unknown"`, `cutoff_basis: "caller_override"`, no `cutoff_date`, and keep `reason`/`source`.
2. **WP2 — Warning.** `cutoff_unverifiable_warning` renders the caller's declaration and "no date was compared", never the year. The `no_cutoff_resolved` arm adds the caller-declaration sentence when the caller supplied an unknown cutoff.
3. **WP3 — Coverage.** `no_temporal_claim` is true for this arm; the date counters stay zero.
4. **WP4 — Tests.** Extend `cutoff_warning_tests.rs` with the unknown case and a no-"resolved to 0" assertion; add a resolution test pinning status, disposition, absent date, and coverage; pin the known override as a regression.
5. **WP5 — Docs.** Add the disposition and the warning sentence to `docs/tool-matrix.md:13` and the unknown-precision case to `architecture/research.md` around the cutoff resolution section.
6. **WP6 — Mutation evidence.** Restore the `resolved` status and the `unwrap_or_else` year; observe WP4 fail; revert.
7. **WP7 — Verify and record.** Run the focused suites and the canonical gate, write the closure record, and update the registry and addendum rows.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta
    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
    RUSTUP_TOOLCHAIN=1.89.0 make check

## Acceptance criteria

1. An unknown-precision override reports `status: "unknown"`, `cutoff_disposition: "caller_declared_unknown"`, no `cutoff_date`, `no_temporal_claim: true`.
2. No warning in the probe matches `resolved to 0`, and the unverifiable warning names the caller's unknown declaration.
3. A day override still reports `resolved` and 2025-06-01; published/derived/conflict/published_only probes are unchanged.
4. The advertised surface is byte-identical.
5. `make check` exits 0.

## Stop conditions

- If the unknown-precision override is meant to resolve to "no cutoff" rather than a distinct declaration, stop and record the semantics before changing the status.
- Do not invent a date or a year to keep `resolved`.

## Required closure evidence

- The probe before and after, with the status, disposition, date, coverage, and warning text.
- The mutation failure and reverted state.
- The focused and gate logs under `~/eggsearch-evidence/2026-12-11/m050/`.
- The closure record plus the registry and addendum rows.
