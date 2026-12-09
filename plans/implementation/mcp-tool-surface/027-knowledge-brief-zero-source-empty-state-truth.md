# M027 — Knowledge Brief Zero-Source Empty-State Truth

Status: closed
Date: 2026-12-08
Owner: `knowledge_brief` aggregate empty-state classification and the documented reason vocabulary
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `4ec0d48` plus the uncommitted M023–M026 change set that this review
examined. The review gate on that exact tree exited 0 (`~/eggsearch-evidence/2026-12-08/review/gate-review.log`).
Predecessor (closed, not reopened): M024
(`plans/closure/mcp-tool-surface/024-status.md`), and M009/M018 before it.
Registered by the 2026-12-08 post-closure review
(`~/eggsearch-evidence/2026-12-08/review/findings.md` §F1).

Why `ready`: the defect is reachable by construction from the delivered ladder, the
pre-change behavior is readable in `git show 4ec0d48:src/meta/knowledge_delta/execute.rs`,
the correction is one fallback branch plus one additive reason, and the additive value
follows M024's own `IndexDisabled` precedent, so no product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M027.
Review evidence: `~/eggsearch-evidence/2026-12-08/review/` (`findings.md` §F1,
`gate-review.log`, `surface-pin.txt`).

## Long-term requirements

- `plans/000-long-term-specification.md` §§1, 2, 7: an empty state is a claim about the
  evidence the run actually gathered; a label that implies a comparison the run never made
  is a defect even when the run itself behaved correctly.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a completed zero-result attempt, a
  selected-but-undated card set, and a dated set at or before the cutoff are three
  outcomes; the aggregate reason must not collapse them.
- `plans/003-planning-process.md` §7: a corrective pass names the missed defect and adds
  the test or guard that prevents recurrence.

## Applicable ADRs

- ADR-0020 (cutoff-aware knowledge brief).
- ADR-0029 (cutoff evidence tiers and derived upper bounds).

## Primary class

Invariant. The response shape does not change; the stated cause does.

## Objective

Make the empty-state ladder state what the run can support when no card was selected,
and keep the documented reason vocabulary equal to the code's.

## Current implementation evidence at the reviewed tree

### F1 — a clean zero-result live run reports `all_sources_at_or_before_cutoff`

The ladder is at `src/meta/knowledge_delta/execute.rs:602-625` (top level) and
`:925-954` (fallback). `providers_ok` counts every provider the fan-out did not mark
failed, including a provider that returned zero results (`:296-315`); `zero_provider_live`
is set only when no provider responded at all. Therefore a live run with a resolved
cutoff, at least one successful provider, and zero cards:

- skips the ledger branch (no `InterruptedByDeadline`/`TimedOut` attempt records a
  `SuccessZeroResults` row);
- skips `RetrievalFailed` (`zero_provider_live` is false);
- reaches the fallback with `accounting.selected_cards == 0`, where M024's guard
  (`:950-951`) no longer matches `NoDatedSources`, so `:952-953` returns
  `AllSourcesAtOrBeforeCutoff`.

Its warning is `knowledge_brief_all_sources_at_or_before_cutoff: no selected dated source
was reported after the resolved cutoff` (`:1024-1026`). With zero selected sources there
was no dated comparison, and the reason tells an agent that sources existed and predated
the cutoff. The pre-change fallback (`git show 4ec0d48:src/meta/knowledge_delta/execute.rs`,
`else if accounting.dated == 0 { NoDatedSources }`) reported `no_dated_sources` for the
same input, which was also unsupported but did not assert a dated set.

Reachability is independent of the live network: any mock fan-out whose selected providers
return empty result lists and no deadline warning reproduces it. No test runs that shape:
`tests/knowledge_delta_brief.rs:571-583` pins `all_sources_at_or_before_cutoff` with
`at_or_before_cutoff: 1`, `:974-1000` and `:1230-1250` pin `no_dated_sources` with one
selected undated card, and `:946-949` pins the zero-card *deadline* shape.

### F10 — the documented vocabulary is incomplete

`docs/config.md:831-837` says an index refresh names `index_not_seeded`,
`index_stale`, or `no_matching_index_hits` (M024 added `index_disabled` and did not add
it), and its live list omits `retrieval_deadline_exhausted`. `architecture/evidence-workflow.md:313-320`
and `docs/tool-matrix.md:13` list the full set including `index_disabled`; nothing keeps
the four enumerations in agreement with `EmptyStateReason::as_str()`.

## Why the M024 verification missed it

M024's WP1 tested the three shapes its plan named — all-cut, all-failed, and
selected-but-undated. The `selected_cards > 0` guard was added as a restriction on
`no_dated_sources` without re-deriving which inputs then reach the `else` branch; the
only remaining dated-set case was assumed. The `all_sources_at_or_before_cutoff` test
carries a dated card, so it never exercises `selected_cards == 0`.

## Invariants

- `no_dated_sources` keeps its M024 meaning: at least one selected card and none with a
  parseable provider-declared timestamp.
- `all_sources_at_or_before_cutoff` is reachable only when at least one dated selected
  card exists and no delta was emitted.
- `retrieval_deadline_exhausted`, `retrieval_failed`, `no_cutoff_resolved`,
  `deltas_emitted`, and the four index reasons keep their current conditions and text.
- No change to cutoff derivation, cutoff-policy selection, provider selection, the
  budget split, the per-attempt divisor (M021), selection, ranking, or `not_evidence_of_absence`.
- No new tool, argument, provider, configuration key, or `WarningCode`; one additive
  `EmptyStateReason` value.
- The advertised surface stays at 34,050 bytes / `b564b005…`; reason values are response
  vocabulary, not schema properties.

## Expected production changes

1. `src/meta/knowledge_delta/plan.rs`: add `NoSelectedSources` to `EmptyStateReason`
   and `no_selected_sources` to `as_str()`.
2. `src/meta/knowledge_delta/execute.rs` fallback: replace the M024 guard with the
   complete carve-up.

   ```rust
   } else if accounting.selected_cards == 0 {
       EmptyStateReason::NoSelectedSources
   } else if accounting.dated == 0 {
       EmptyStateReason::NoDatedSources
   } else {
       EmptyStateReason::AllSourcesAtOrBeforeCutoff
   }
   ```

   The index branches above it stay unchanged: an `index` refresh with no delta is an
   index reason, and `index_matches > 0` implies a delta was merged
   (`merge_index_hits`, `:1163-1196`), so no index input reaches the new branch.
3. `empty_state_warning`: `NoSelectedSources` →
   `"live retrieval returned no selectable card, so no dated evidence was compared"`;
   the emitted line is `knowledge_brief_no_selected_sources: …`.
4. Documentation: add the value to the `docs/tool-matrix.md:13` list and to the
   `architecture/evidence-workflow.md:313-320` vocabulary, add the
   `no_dated_sources`-adjacent rule in `architecture/evidence-workflow.md` and
   `docs/knowledge-delta-cutoffs.md:122-131`, and repair both `docs/config.md:831-837`
   lists (`index_disabled`, `retrieval_deadline_exhausted`, and the new value).

## Migration and compatibility

Additive: one new response value. `all_sources_at_or_before_cutoff` narrows to runs with
a dated selected card; a caller that matched the old zero-card behavior sees
`no_selected_sources` instead. `no_dated_sources` becomes strictly narrower. No schema,
tool, or argument change.

## Work packages

1. **WP1 — Ladder and reason.** Add the variant and the three-branch fallback; unit-test
   the carve-up directly at `execute.rs` (zero cards, undated cards, dated-at-cutoff cards).
2. **WP2 — Warning and docs.** Add the warning text and repair the four documentation
   enumerations.
3. **WP3 — Behavioral tests.** Add `a_clean_live_zero_card_retrieval_reports_no_selected_sources`
   (mock providers returning empty result lists, resolved cutoff) asserting the reason,
   `selected_cards: 0`, the warning prefix, and the absence of the other two reasons;
   strengthen the `all_sources_at_or_before_cutoff` test with its dated-card precondition;
   add an ambiguous catalog id under `published_only` (stays `unknown` with candidates);
   assert the `index_disabled` warning appears exactly once.
4. **WP4 — Vocabulary guard.** Add a `tests/static_guards.rs` test that derives every
   value from `src/meta/knowledge_delta/plan.rs` and requires
   `architecture/evidence-workflow.md` and `docs/tool-matrix.md` to name each one, and
   requires `docs/config.md` to name the four index values in its index sentence and the
   seven non-index values in its live sentence. Fail-closed on any missing value.
5. **WP5 — Verification and closure.** Focused suites, a live re-probe, `make check`, and
   `plans/closure/mcp-tool-surface/027-status.md`.

## Verification commands

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta::execute
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Retain the live re-probe under `~/eggsearch-evidence/<date>/m027/`: the zero-result
request and its response JSON, plus the `all_sources_at_or_before_cutoff` control.

## Static guards and docs to update

- `tests/static_guards.rs`: the vocabulary guard (WP4).
- `docs/tool-matrix.md:13`, `architecture/evidence-workflow.md:313-320`,
  `docs/config.md:831-837`, `docs/knowledge-delta-cutoffs.md:122-131`.
- No `docs/test-inventory.md` change beyond the suite count if tests are added there.

## Acceptance criteria

1. A live or mock brief whose selected providers all return zero results, with a resolved
   cutoff, reports `no_selected_sources`, `selected_cards: 0`, and its warning; it
   reports neither `no_dated_sources` nor `all_sources_at_or_before_cutoff`.
2. `all_sources_at_or_before_cutoff` is reachable only with at least one dated selected
   card and is pinned with `at_or_before_cutoff >= 1`.
3. `no_dated_sources` remains reachable only with at least one selected card and no dated
   card.
4. Every current `EmptyStateReason` value appears in `architecture/evidence-workflow.md`,
   `docs/tool-matrix.md`, and the matching `docs/config.md` list; the new guard fails
   when a value is added without them.
5. An ambiguous catalog id under `published_only` still reports `unknown` with
   candidates; an `index_disabled` response carries one warning, not two.
6. `make check` exits 0; the advertised surface stays 34,050 / `b564b005…`.

## Stop conditions

Stop if the new value would require changing `coverage` shape, the
`not_evidence_of_absence` rules, or the index-reason conditions; if a live zero-result
retrieval cannot be produced, a mock case plus the retained pre-change trace is acceptable
closure evidence.

## Closure evidence

`plans/closure/mcp-tool-surface/027-status.md` with the retained re-probe paths, the
fallback truth table, the focused suite tallies, `GATE_EXIT`, and the measured surface.
Evidence root: `~/eggsearch-evidence/<date>/m027/`.
