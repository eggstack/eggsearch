# M024 — Knowledge Brief Empty-State and Published-Only Resolution Truth

Status: closed
Date: 2026-12-08
Owner: `knowledge_brief` result truth: empty-state classification and model resolution
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `4ec0d48` (`release/v0.4.5`, M022 closed).
Predecessor (closed, not reopened): M009 and M018 (empty-state classification),
M016 and M019 (model-id resolution). M022 disclosed the all-cut aggregate
message and left it out of scope; this plan takes it up as registered work.

Why `ready`: three defects are reproduced live, each has a named code path,
and the corrections are bounded to the empty-state ladder, the model-resolution
view, and one description clause.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is
M024. Evidence: `~/eggsearch-evidence/2026-12-08/agent-trial-r10/`
(`out/w19-kb-canonical.json`, the 28 `out-kb-models/m*.json` files,
`out-extra/x09-kb-index.json`, `findings.md` §§F2-F4, `manifest.json`).

## Long-term requirements

- `plans/000-long-term-specification.md` §§1, 2, 7: a reported conclusion is a
  claim about evidence; an empty state that names the wrong cause is a defect
  even when the run itself behaved correctly.
- `plans/001-terminology-and-domain-model.md` §§1, 3: an interruption, a
  provider failure, a completed zero-result attempt, and a completed
  no-timestamp attempt are different outcomes; the aggregate reason must not
  collapse them.
- `plans/003-planning-process.md` §§2.4, 2.5: disclosed limitations may become
  registered corrective work; they are not silently fixed inside a closed plan.

## Applicable ADRs

- ADR-0020 (cutoff-aware knowledge brief).
- ADR-0021 (optional local knowledge index).
- ADR-0029 (cutoff evidence tiers and derived upper bounds).

## Primary class

Invariant. The brief's answer shape does not change; its stated cause does.

## Objective

Make `empty_state_reason` and `model_resolution` name what actually happened:
an all-cut retrieval is a deadline outcome, a known row with no published
cutoff is not an unknown id, and a disabled index is not a completed miss.

## Current evidence at the baseline

### F2 — an all-cut live brief reports `no_dated_sources`

`w19-kb-canonical` (model `gpt-5.5`, published cutoff `2025-12-01`) ran 4
subqueries x 5 providers: 8 `interrupted_by_deadline`, 8 `failed` (blocked),
4 `success_zero_results`. It selected 0 cards, attempted 0 fetches, emitted 0
deltas, and reported:

```json
{"empty_state_reason": "no_dated_sources",
 "selected_cards": 0, "fetch_candidates": 0, "fetch_attempted": 0}
```

with `knowledge_brief_no_dated_sources: selected live cards contain no
parseable provider-declared publication timestamp`. All 28 model probes
reproduce it. Each ends at ~4.1 s of 15,000 ms with `budget_exhausted: false`.

`src/meta/knowledge_delta/execute.rs:594-607` reaches the deadline branch only
when `zero_provider_live` is true; interrupted providers count as queried, so
`providers_ok > 0` and the branch is skipped. `deadline_exhausted` is false
because the cuts arrive as provider timeouts. The fallback at `:911-941`
returns `NoDatedSources` because `accounting.dated == 0`.

### F3 — `published_only` reports a known row as `unknown`

`m23-kb-published-only-derived` passes a stored row with no published cutoff
(`DeepSeek-V3.2-Exp`) under `cutoff_policy: published_only`. The response is
`{status: unknown, origin: unknown, provider_official: false}` with no
candidates and no disposition; `m21-kb-unknown` returns the same shape for an
id that is not in the catalog. The two are indistinguishable.

`resolve_cutoff_with_facts` correctly returns no cutoff under this policy
(`src/core/knowledge_delta.rs:1067` onward); `model_resolution` at
`execute.rs:1361-1390` labels every non-conflicted no-cutoff row `unknown`.

### F4 — a disabled index reports `no_matching_index_hits`

`x09-kb-index` (`refresh: index`, index disabled) returns in 0 ms with
`empty_state_reason: no_matching_index_hits` and `index_status: disabled`.
The warnings name the disabled index, but the primary reason says nothing
matched when nothing was read. `execute.rs:925-935` has `IndexNotSeeded` and
`IndexStale` and no index-disabled value.

## Invariants

- No change to cutoff derivation, cutoff-policy selection, search-provider
  selection, the 11,250/3,750 budget split, or the per-attempt divisor (M021
  owns the divisor).
- `no_temporal_claim`, `not_evidence_of_absence`, and the out-of-scope sixteen
  (M022) stay as they are.
- `empty_state_reason` may gain values; no existing value changes meaning.
  `no_dated_sources` keeps meaning 'at least one card was selected and none
  carried a parseable timestamp'.
- No new tool, argument, provider, configuration key, or `WarningCode`;
  warning text may change only where it currently states the wrong cause.
- The advertised surface must stay at or below 34,062 bytes. The `model_id`
  description edit has 13 bytes of headroom; any larger edit must shorten an
  adjacent clause or carry a measured ceiling re-pin in the same change.

## Expected production changes

- `src/meta/knowledge_delta/execute.rs`: derive the aggregate outcome from the
  attempt ledger as well as `zero_provider_live`. A live brief with zero
  selected cards and at least one `InterruptedByDeadline`/`TimedOut` attempt,
  and no attempt that completed with results, reports
  `RetrievalDeadlineExhausted`. `NoDatedSources` is reserved for a run that
  selected at least one card and dated none.
- `empty_state_warning`: give the per-attempt-cut case a truthful sentence.
  The current `RetrievalDeadlineExhausted` text says the aggregate deadline
  expired, which is false when only the per-attempt shares expired.
- `model_resolution`: when the cutoff is none and `Catalog::resolve` returns a
  non-conflicted row under `published_only`, report
  `status: "no_published_cutoff"`, `origin: "unknown"`,
  `provider_official: false`, `cutoff_disposition: "no_published_cutoff"`,
  `policy: "published_only"`, and the row's `model_id`; return no candidates.
  A genuinely unlisted id keeps `status: "unknown"` with no disposition.
- `EmptyStateReason`: add `IndexDisabled` for `refresh: index` when
  `index_status == "disabled"`; map its warning to the existing
  `knowledge_brief_index_disabled` text rather than the no-hits text.
- `KnowledgeBriefArgs.model_id` description: change `candidates` to
  `near-miss candidates` (or a byte-neutral equivalent); remeasure the
  surface.

## Work packages

1. **WP1 — Aggregate empty state.** Implement the ledger-based condition and
   split the warning text; unit-test the three cases (all-cut, all-failed,
   selected-but-undated).
2. **WP2 — Published-only resolution.** Add the cutoffless-known shape and
   its test; pin that an unlisted id keeps `unknown` and no candidates.
3. **WP3 — Disabled index.** Add `IndexDisabled`, its warning, and a test that
   `refresh: index` on a disabled index names the index, not a miss.
4. **WP4 — Description and surface.** Apply the `model_id` wording change,
   measure `tools/list`, and record the figure against 34,062.
5. **WP5 — Verification and closure.** Focused suites, the live re-probes, and
   `make check`; write `plans/closure/mcp-tool-surface/024-status.md`.

## Verification commands

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta::execute
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_catalog
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Retain the live re-probes under `~/eggsearch-evidence/<date>/m024/`: the
`w19` request, `m23`, `m21`, and `x09`, each as one JSON file.

## Static guards and docs to update

- `tests/knowledge_delta_brief.rs`: the empty-state expectations must state
  the new case; do not weaken the existing M009/M018 assertions.
- `docs/tool-matrix.md` `knowledge_brief` row: empty-state vocabulary and the
  `published_only` disposition.
- `docs/knowledge-delta-cutoffs.md`: the policy table and the empty-state
  section.
- `architecture/evidence-workflow.md` if it lists the empty-state reasons.
- Surface: record the measured bytes and sha in the closure record.

## Acceptance criteria

1. A live brief with zero selected cards and at least one cut attempt reports
   `retrieval_deadline_exhausted` (or the registered equivalent), and its
   warning does not claim the aggregate deadline expired when it did not.
2. `no_dated_sources` is reachable only with at least one selected card.
3. `published_only` on a stored no-published-cutoff row returns the distinct
   cutoffless-known shape; an unlisted id still returns `unknown` with no
   disposition and no invented candidates.
4. `refresh: index` on a disabled index returns the index-disabled reason, and
   the existing `knowledge_brief_index_disabled` warning is still present.
5. `make check` exits 0; the surface stays at or below 34,062 bytes or the
   re-pin is measured and recorded.

## Stop conditions

Stop if the aggregate change would require hiding the per-attempt ledger or
recomputing the deadline split; that is M021's subject, not this plan. Do not
change cutoff derivation to make `published_only` resolve a derived date.

## Closure evidence

`plans/closure/mcp-tool-surface/024-status.md` with the four retained re-probe
paths, the focused suite tallies, `GATE_EXIT`, and the measured surface.
Evidence root: `~/eggsearch-evidence/<date>/m024/`.
