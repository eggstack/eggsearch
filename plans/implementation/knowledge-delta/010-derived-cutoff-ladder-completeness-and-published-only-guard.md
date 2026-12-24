# M010 — Derived Cutoff Ladder Completeness and the `published_only` Guard

Status: closed
Date: 2026-12-02
Subsystem: knowledge-delta research
Milestone class: polish (contract completeness and test coverage; a policy change needs its own
measured acceptance)
Baseline: commit `42b3bfb` on `release/v0.4.5`
Corrects: M008 (closed on `a7cc189`), closure `plans/closure/knowledge-delta/008-status.md`.
M008 is not reopened and none of its acceptance criteria is withdrawn. Its closure record is
corrected in place under WP4.
Closure: `plans/closure/knowledge-delta/010-status.md`

Decision authority: accepted ADR-0029 Decision 1 (a post-cutoff claim requires an upper bound on the
true cutoff), ADR-0020 as amended, ADR-0021, and `plans/003-planning-process.md` §7.
References: `plans/implementation/knowledge-delta/008-derived-cutoff-upper-bound-ladder.md`;
`plans/closure/knowledge-delta/008-status.md`;
`plans/closure/knowledge-delta/009-status.md`;
`src/core/knowledge_delta.rs`; `src/meta/knowledge_delta/execute.rs`;
`tests/knowledge_delta_brief.rs`; `tests/knowledge_delta_catalog.rs`.

## Objective

Make the derived-cutoff ladder match the ladder that was recorded, and put the `published_only`
guarantee inside the repository instead of outside it.

M008's ladder is sound: the rungs that could mislabel evidence are structurally unable to, and a
recorded conflict never resolves. Two things are wrong around it. One rung is unreachable and the
record does not say so, and the guarantee that `published_only` reproduces the pre-ladder response
rests on a comparison against a worktree that no longer exists.

## Current implementation evidence

Measured 2026-12-02 against the working tree at `42b3bfb`.

### F1 (medium) — one rung of the ladder is unreachable and the record does not disclose it

`src/core/knowledge_delta.rs:804-812`: `derive_cutoff` calls `resolve_collection_end(fact, false)`.
The `reduced` flag is always `false`, so the reduced collection-end rung — the plan-P2 alternative
that shifts the collection end by `COLLECTION_RESOLUTION_DAYS` (45) — is never produced. The only
caller that reaches the `reduced = true` branch is `tests/knowledge_delta_catalog.rs:355`.

`008-status.md` § The ladder as delivered lists five rungs and records no deviation. A reader of
that table would believe the reduced rung was part of the shipped ladder.

The direction of the effect matters: the as-is bound is the stricter of the two, because the reduced
bound would move the cutoff earlier. This is a completeness and disclosure defect, not a soundness
defect — no response claims more than the facts support.

### F2 (high) — the `published_only` byte identity has no in-repo guard

`008-status.md` § Requirement-to-evidence mapping, criterion 3 records a byte comparison against a
separate `HEAD` worktree at `/tmp/eggsearch-head` over six probes. That worktree is gone, so the
comparison cannot be re-run from the record.

The in-repo test that stands in its place,
`tests/knowledge_delta_brief.rs:1124 published_only_reproduces_the_pre_ladder_response`, asserts the
*absence* of the ladder's fields for one model (`glm-5.3`). It cannot fail if the ladder changes the
response for any other model, and it does not compare bytes.

The record itself already knows the result has moved: `008-status.md` § Known limitations 4 and
`009-status.md` § Known limitations 4 record that M009 advanced `model_resolution.catalog_as_of`
from 2026-11-20 to 2026-12-01, which is the one field where the byte identity held. The guarantee a
caller relies on — `published_only` sees exactly the pre-ladder response — currently has no
standing guard and no reproducible expectation.

### F3 (low) — the derived-cutoff warning is an untyped string

`src/meta/knowledge_delta/execute.rs:603` publishes
`knowledge_brief_cutoff_derived: no source published a cutoff for this model, so …`. It is a string
in the fetch-style warning list, with no `WarningCode` behind it and no entry in any warning table.
It is the one fact in this path that no code names.

### Why the original verification missed each finding

F1 is a coverage question that looked like a coverage answer. The reduced rung had a unit test
reaching its branch directly, so the branch looked exercised, and the ladder's table was written
from the plan rather than from the code's control flow. Nothing asked which rungs the production
path can actually take.

F2 came from the choice of evidence. M008 verified the guarantee by comparing two builds of the code
— a HEAD worktree against the candidate — rather than by pinning an expected output in the
repository. The evidence was real and is recorded with its retained artifact, but it lived outside
the tree and did not survive. A comparison that is not in the repository is not a guard.

F3 follows from M008's constraint set: the milestone added the warning as a string and did not
extend the warning table, so the path has one untyped fact and nothing recorded it.

## Contract and invariants

- The ladder's rule, its rung order, and its constants do not change — `CUTOFF_POLICY_VERSION` (1),
  `COLLECTION_RESOLUTION_DAYS` (45), `MEASURED_MARGIN_DAYS` (30), `SEARCH_WINDOW_PAD_DAYS` (183)
  — unless a work package records an explicit decision and the closure record states it.
- No published cutoff value changes. The eleven `verified` rows keep their dates, precision,
  sources, and aliases.
- `published_only` continues to stop before the ladder. A caller that passes `published_only`
  continues to see no derived-cutoff fields.
- A recorded conflict never resolves, under either policy.
- A lower-bound rung may only label `after_estimated_cutoff`, and only an upper bound may support
  `after_cutoff`.
- `core` does not import `meta`, and this milestone does not change that.
- The comparison is against an expectation recorded in the repository, never against a worktree
  outside it.

## Work packages

### WP1 — Decide the reduced collection-end rung (P1, M)

Decision: WP1 is disclosure, not Option A. Production calls
`resolve_collection_end(fact, false)`; the reduced rung is excluded from the shipped ladder, and
the stricter as-is default is unchanged.

Two options. The plan records the decision; it does not assume one.

- **Option A — keep it out of the shipped ladder and disclose it.** Remove the unreachable parameter
  or branch so the shipped ladder is exactly the five rungs `008-status.md` names, and record in
  M010's closure record that the plan-P2 reduced rung was not shipped and why.
- **Option B — make it reachable under a named rule.** Add a policy value or a documented derivation
  rule that selects the reduced collection end, with its own tests and its own recorded effect on the
  frozen-corpus ablation.

Under either option the default must not change unless the decision records that it does and states
the measured effect. The as-is bound is the stricter bound; weakening it is a policy change and needs
its own measured acceptance. A new `cutoff_policy` value would be an advertised change and would
need its own milestone and fingerprint re-pin — if Option B is taken and it requires an advertised
value, that is the trigger for a separate milestone, and M010 stops here and registers it.

Acceptance: the shipped ladder has no rung it cannot reach, or the unreachable rung is named as a
deliberate exclusion in both the plan and the closure record; the default bound is unchanged unless
the decision records a measured change.

### WP2 — Pin the `published_only` response in the repository (P1, M)

- Add a fixture under `tests/fixtures/` holding the expected `published_only` response bytes for
  a set of models: at minimum one that resolves from a published value, one that would resolve only
  through the ladder, and one that resolves to `unknown`. The fixture is the expectation, recorded
  in the repository.
- Add a test that compares the live response to the fixture byte for byte, so a change to any field
  fails. The comparison is over the response body, not over a selected subset of fields.
- The fixture records the current `catalog_as_of` (2026-12-01) and the test fails if that field
  moves without a fixture update. That is the point: the field is allowed to move only with a
  recorded refresh, and the refresh is then visible in the diff.
- The comparison is not made against a worktree outside the repository, and the
  `/tmp/eggsearch-head` comparison is not restored. The retained artifact
  `~/eggsearch-evidence/2026-12-01/m008/published-only-compare.json` stays as a dated observation.
- The fixture must not encode the ladder's absence by assertion; it must encode the whole expected
  response, so a field the ladder adds is caught as a difference.

Acceptance: the test fails when any field of the `published_only` response changes, including
`catalog_as_of`; the fixture's bytes are in the repository; the test covers a published model, a
ladder-only model and an unknown model.

### WP3 — Decide whether the derived-cutoff warning becomes a typed code (P2, S)

`src/meta/knowledge_delta/execute.rs:603` publishes an untyped string. Decide whether it becomes a
`WarningCode` in the existing table or stays a string, and record the decision.

- If it becomes typed, add the code to the table and to the published code list, with the same
  producer-to-table conformance the fetch table has, and add the producer constant so the table
  entry and the producer cannot drift.
- If it stays a string, record why, and state in M010's closure record that this path has one fact
  no code names — the same disclosure M071 makes for the fetch path's leftovers.

Acceptance: the decision is recorded in M010's closure record, and the published documentation states
the outcome.

### WP4 — Correct M008's closure record (P2, S)

- § The ladder as delivered: list the rungs the code actually produces, and record the reduced rung
  as excluded or as shipped, per WP1.
- § Requirement-to-evidence mapping, criterion 3: record that the byte comparison's evidence was a
  comparison against a worktree outside the repository that no longer exists, so the result is a
  dated observation, and that the in-repo fixture from WP2 is the standing guard. Keep the retained
  artifact reference and the recorded numbers; do not delete them.
- Annotate rather than rewrite: the acceptance matrix's other rows, the candidate, and the
  recommendation are untouched, and the correction is listed in M010's closure record under
  § Deviations.

Acceptance: the record's ladder table matches the code, and its evidence statement names what stands
in the repository and what is a historical observation.

## Ordering and dependencies

WP1 precedes WP4: the record follows the decision. WP2 and WP3 are independent of each other and of
WP1.

Dependencies: hard — none. Interface — M008 (closed), M009 (closed), ADR-0029 (accepted).

## Verification

```bash
cargo test --locked --all-features --test knowledge_delta_brief
cargo test --locked --all-features --test knowledge_delta_catalog
cargo test --locked --all-features --test property_knowledge_delta
cargo test --locked --all-features --test mcp_tool_contract
python3 packaging/sync-knowledge-cutoffs.py --check
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Acceptance criteria

- The shipped ladder has no unreachable rung, or the exclusion is recorded in the plan and the
  closure record; the ladder table in `008-status.md` matches the code.
- A `published_only` response is compared byte for byte against an expectation recorded in the
  repository, covering a published model, a ladder-only model and an unknown model, and it fails on
  any field change including `catalog_as_of`.
- The derived-cutoff warning's typing is decided and recorded, and the published documentation
  states the outcome.
- No published cutoff value changed, the eleven `verified` rows are unchanged, and no
  `unresolved_conflict` row resolves.
- No tool, argument, advertised-schema, or fingerprint change, unless a recorded decision in WP1 or
  WP3 states one.
- `make check` passes on the candidate.

## Stop conditions and non-goals

Stop and register a decision if pinning the `published_only` response would require moving
`catalog_as_of` back, if WP1's decision would change the default bound without a measured ablation
on the frozen corpus, or if WP3's typing decision would change an advertised surface.

This milestone does not change a published cutoff value, does not change the ladder's order or
constants, does not re-take the live corpus ablation, does not restore the comparison against a
worktree outside the repository, and does not delete the retained evidence.
