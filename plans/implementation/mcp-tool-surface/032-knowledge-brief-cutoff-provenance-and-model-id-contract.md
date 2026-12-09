# M032 — Knowledge Brief Cutoff Provenance and Model-Id Contract Truth

Status: closed
Date: 2026-12-09
Owner: `knowledge_brief` cutoff provenance, the advertised `model_id` sentence, and the `no_temporal_claim` definition
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `bf61699` on `release/v0.4.5` (the 2026-12-09 trial-r11 binary, `eggsearch 0.4.5`).
Predecessor (closed, not reopened): M016 (model-id resolution truth and near-miss repair) and M019 (case-fold resolution). This plan does not change the normalization ladder M016 defined; it corrects the advertised sentence that describes a broader ladder than the code implements, and it adds a distinct basis for a caller-supplied cutoff. M020, M024, and M027 remain closed.
Related open plan (not duplicated): M021 owns the `knowledge_brief` attempt-budget allocation and stays `proposed`; this plan does not change the budget, the split, or the warning text.
Registered by the 2026-12-09 agent trial r11 (`~/eggsearch-evidence/2026-12-09/trial-r11/`, 87 retained probes; findings in `findings.md`).

Why `ready`: the three corrections are one enum value, one advertised sentence, and one field definition. Each has a live probe and a code anchor, no product or measurement decision is outstanding, and the normalization extension is explicitly deferred as a non-goal.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M032.
Trial evidence: `~/eggsearch-evidence/2026-12-09/trial-r11/` (probes `kb-override`, `kb-spaces`, `kb-underscores`, `kb-prefix-openai`, `kb-dated-suffix-unknown`, `kb-verified-day`, `kb-nopub-release`, `kb-deadline-warning`).

## Long-term requirements

- `plans/000-long-term-specification.md` §§1, 2, 7: a response value that names the wrong provenance is a truth defect even when no other behavior is wrong.
- `plans/001-terminology-and-domain-model.md` §§1, 3: published, derived, and caller-supplied are different states and must not be collapsed.
- `plans/003-planning-process.md` §§2.5, 7, 9: live observations are retained and cited; corrective work is a new plan; the registry is the control surface.

## Applicable ADRs

- ADR-0006 (keyless deterministic retrieval).
- ADR-0020 (cutoff-aware knowledge brief).
- ADR-0029 (cutoff evidence tiers and derived upper bounds). No tier or derivation rule changes.

## Primary class

Invariant.

## Current implementation evidence at `bf61699`

### A1 — a caller override is labelled `cutoff_basis: published`

Probe `kb-override` calls `knowledge_brief` with `model_id: totally-unknown-model-xyz` and `cutoff_override { date: 2025-06-01, precision: day, source: 'vendor blog', reason: 'no catalog entry' }`. The response resolves to `cutoff_date: 2025-06-01`, `provider_official: false`, and `cutoff_basis: published`.

`parse_caller_override` builds the cutoff at `src/core/knowledge_delta.rs:1281-1291` with `origin: CutoffOrigin::CallerOverride`, `confidence: CutoffConfidence::Unknown`, and `basis: CutoffBasis::Published`. The enum at `:798-813` has only `Published` and `Derived`, and its doc comment says 'Whether a cutoff was published by its source or derived from a bound' — an override is neither. The model-resolution JSON at `src/meta/knowledge_delta/execute.rs:1458-1465` emits `cutoff.basis.as_str()` only under `upper_bound`, so the false label reaches the caller unchanged.

### A2 — the `model_id` sentence promises separators the ladder does not fold

The advertised sentence at `src/mcp/tools/knowledge_brief.rs:30` is: 'Catalog ID/alias; normalize case, separators, prefix. Unknown IDs: near-miss candidates; cutoff_override fallback.'

The ladder at `src/core/knowledge_delta.rs:586-616` trims, lowercases, folds `.` against `-`, strips a leading `~`, strips a trailing `:free`, and strips the prefix before the first `/`. It does not fold whitespace or underscores.

| Probe | Input | Result |
|---|---|---|
| `kb-prefix-openai` | `openai/gpt-5.5` | resolved, published 2025-12-01 |
| `kb-dated-suffix-unknown` | `gpt-5.5-2025-12-01` | unknown, candidates `['gpt-5', 'gpt-5.5']` |
| `kb-spaces` | `Claude Sonnet 5.5` | unknown, no candidates |
| `kb-underscores` | `claude_sonnet_5_5` | unknown, no candidates |

Why M016 and M019 missed it: M016 WP4 wrote the sentence from the ladder's categories without naming the separator set, and M019 pinned case-folded catalog ids and the collision rule, not the breadth of the sentence. No test compares the sentence to the separator set the ladder accepts.

### A3 — `no_temporal_claim` means 'no cutoff resolved'

`src/meta/knowledge_delta/execute.rs:699` sets `no_temporal_claim` to `cutoff.is_none()`. Probe `kb-deadline-warning` resolves the cutoff to 2025-12-01, ends at `empty_state_reason: retrieval_deadline_exhausted`, and reports `coverage.no_temporal_claim: false` beside `not_evidence_of_absence: true` on both the top level and `coverage`.

The absence guard is correct: `execute.rs:721-735` sets `not_evidence_of_absence` on both the top level and `coverage` when retrieval is exhausted. The field name is what misleads: a reader takes `no_temporal_claim: false` to mean 'this response makes a temporal claim', while the response cannot support one and the code means 'a cutoff was resolved'. No documentation defines the field.

### A4 — four documented ladder rungs have no bundled row

`docs/knowledge-delta-cutoffs.md:40-52` documents six upper-bound rungs. The bundled manifest `src/meta/knowledge_delta/catalog.json` (700 rows) carries zero `collection_end` facts, zero `measured_horizon` facts, zero `parent_model_id` facts, and no `family` row without a `release_date` (653 rows carry `family`, all with `release_date`; 499 `no_published_cutoff` rows all carry `release_date`). Rung 3 (`release_date_upper_bound`) is therefore the only derived rung any bundled row can reach. Probe `kb-nopub-release` reports `cutoff_basis: derived`, `derivation.policy: release_date_upper_bound`, `offset_days: 0`; no live probe can produce `collection_end_upper_bound`, `measured_horizon_margin`, `parent_cutoff_lower_bound`, or `family_first_release_lower_bound`.

Why it went unnoticed: the ladder text and the derivation code that walks it landed together at `a7cc189` (2026-12-02, `src/core/knowledge_delta.rs:930-1016`, `docs/knowledge-delta-cutoffs.md:40-52`). Every rung test synthesizes the fact it needs (`tests/knowledge_delta_catalog.rs:256-317`, `tests/knowledge_delta_quality.rs:717-721`, `tests/property_knowledge_delta.rs:324-326`), and no test derives rung reachability from the bundled catalog. The documentation describes the code's capability, which is true, but a reader cannot tell that four of the six rungs are unexercised by the shipped data.

## Objective

1. Make the caller-override basis distinguishable from a published cutoff, so a reader never treats an unverified caller date as vendor-published.
2. Make the `model_id` sentence true about the spellings the ladder accepts, without changing the ladder.
3. Define `no_temporal_claim` where the coverage fields are documented, so its false value on an exhausted brief is not read as a temporal claim.
4. State which derived rungs the bundled catalog can reach, and pin that reachability so a catalog change updates the documentation instead of silently widening the gap.

## Non-goals

- Do not extend the normalization ladder to whitespace or underscore spellings. That is a behavior change with a collision surface; it is recorded under Options considered and needs its own plan if chosen.
- Do not change cutoff derivation, the bundled catalog, the empty-state ladder, the retrieval budget or its split (M021), or the advertised tool set. Do not add catalog facts: a `collection_end`, `measured_horizon`, or `parent_model_id` fact needs vendor evidence and a catalog review, and this plan records the gap rather than inventing rows.
- Do not add a tool, argument, warning code, or response property.

## Options considered

- **Narrow the sentence (chosen).** State exactly which separators fold, and that other spellings do not resolve. No resolution behavior changes; the false claim disappears.
- **Extend the ladder to whitespace and underscore runs (deferred).** It would make 'Claude Sonnet 5.5' and 'claude_sonnet_5_5' resolve, but it changes resolution for every caller, needs collision tests against M019's folded keys, and can fold arbitrary prose into a model id. M016 WP3 explicitly excludes fuzzy scoring; this plan does not reopen that decision.

## Invariants that cannot regress

- A caller override never reports `provider_official: true`, never carries a published `source_url`, and never reports confidence above `unknown`.
- A published cutoff stays `published`; a derived cutoff stays `derived`; the catalog is unchanged.
- The advertised surface stays within the pinned ceiling; the byte delta is measured and recorded in the closure record.
- The absence guard (`not_evidence_of_absence`) keeps its current trigger set.

## Expected production changes

- `src/core/knowledge_delta.rs`: add `CutoffBasis::CallerOverride` with `as_str() == 'caller_override'`; set it in `parse_caller_override`; update the enum doc comment.
- `src/mcp/tools/knowledge_brief.rs`: narrow the `model_id` doc comment to the accepted forms and name the deferred forms.
- `src/meta/knowledge_delta/execute.rs`: no production change expected; the model-resolution JSON already reads `as_str()`.
- Tests: a unit test that the override basis serializes as `caller_override`; a brief test that `kb-override` reports `caller_override` and `provider_official: false`; a spelling test that a space-separated and an underscore-separated spelling return `unknown` with no candidates; a deadline test that pins `no_temporal_claim: false` beside `not_evidence_of_absence: true`.
- Docs: `docs/knowledge-delta-cutoffs.md` (override basis, the accepted spellings, and the reachable rung set), `architecture/evidence-workflow.md` (`no_temporal_claim` and `not_evidence_of_absence` definitions).
- Tests: a reachability test that derives the rung set from `catalog.json` and asserts the documented claim, so a future row addition or removal changes the answer.

## Migration and compatibility

`cutoff_basis` gains one serialized value, `caller_override`, which appears only when the caller supplies `cutoff_override`. Consumers that match on `published` or `derived` must accept the new value; no existing value changes and no field moves. The tool set and arguments do not change.

## Ordered work packages

1. **WP1 — Caller-override basis.** Add the variant, set it in `parse_caller_override`, update the enum doc, and pin the serialized value and the response with tests.
2. **WP2 — Model-id sentence.** Rewrite the `model_id` description to name the accepted forms, add the space/underscore negative tests, and update the cutoff doc's spelling table.
3. **WP3 — Coverage definition.** Document `no_temporal_claim` and `not_evidence_of_absence` in `architecture/evidence-workflow.md`, and pin the exhausted-brief pair with a test.
4. **WP4 — Ladder reachability.** Derive the reachable rung set from the bundled catalog, state it in the cutoff doc, and pin it with a test that fails when a row adds or removes a fact.
5. **WP5 — Verification and closure.** Run the focused suites and `make check`, measure the advertised surface, re-run the named probes against the candidate, write `plans/closure/mcp-tool-surface/032-status.md`, and update the registry and addendum.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming -- --nocapture
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-trial on the candidate: `kb-override`, `kb-spaces`, `kb-underscores`, `kb-verified-day`, `kb-nopub-release`, `kb-deadline-warning`, captured under `~/eggsearch-evidence/2026-12-09/m032/` with one JSON per probe.

## Static guards and docs to update

- `tests/mcp_schema_slimming.rs` pins the advertised byte count, SHA, and fingerprint; record the measured delta.
- `tests/knowledge_delta_brief.rs` owns the response-level assertions; `src/core/knowledge_delta.rs` owns the unit-level basis assertion.
- `docs/knowledge-delta-cutoffs.md`, `architecture/evidence-workflow.md`.
- `docs/test-inventory.md` if the test count changes.

## Acceptance criteria

1. Probe `kb-override` on the candidate reports `cutoff_basis: caller_override`, `provider_official: false`, and confidence `unknown`.
2. Probes `kb-verified-day` and `kb-nopub-release` still report `published` and `derived` respectively.
3. The advertised `model_id` sentence names the accepted separator set; space- and underscore-separated spellings return `unknown` and the sentence says they do not resolve.
4. Probe `kb-deadline-warning` reports `coverage.no_temporal_claim: false` beside `not_evidence_of_absence: true`, and `architecture/evidence-workflow.md` defines both fields.
5. The cutoff doc states that rungs 2, 4, 5, and 6 have no bundled row and that rung 3 is the only derived rung the shipped catalog reaches; a test derives the same set from `catalog.json`.
6. The advertised surface delta is measured and pinned; `make check` exits 0.
7. The closure record cites this plan, the probes, and the gate log; the registry and addendum read `closed`.

## Stop conditions

- If adding `caller_override` requires changing an existing serialized value or a consumer outside this repository, stop and record the conflict instead of changing the value.
- If the sentence correction cannot fit the pinned surface ceiling, record the measured delta and stop rather than trimming an unrelated description.
- Do not change the normalization ladder, the catalog, the budget split, or the absence guard.
- Do not add or edit catalog rows to make a rung reachable; a fact needs vendor evidence.

## Required closure evidence

- Candidate re-trial with the named probes under `~/eggsearch-evidence/2026-12-09/m032/`.
- `make check` log with `GATE_EXIT:0`.
- Advertised-surface measurement (bytes, SHA, fingerprint).
- `plans/closure/mcp-tool-surface/032-status.md`, plus registry and addendum updates.