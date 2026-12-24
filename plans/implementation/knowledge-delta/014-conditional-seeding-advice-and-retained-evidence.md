# M014 — The Conditional Seeding Advice Has a Branch That Cannot Run, and the Skip Reason Rides on a Different Call

Status: closed
Date: 2026-12-10
Owner: the knowledge-delta index write path and the empty-state advice it feeds
Subsystem: knowledge-delta (corrective addendum)
Planning baseline: `0852e6e41e715acf110b5e230e46cbff5f56fceb` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-130-g0852e6e`), clean working tree
Predecessor (closed, not reopened): M006 (the opt-in index), M012 (the index write-contention budget and the two-process observability), M013 (the retain report, the cacheability vocabulary, and the conditional seeding advice). This plan corrects the gap M013 left; it does not reopen it.
Registered by: the 2026-12-10 post-closure audit of `0852e6e` (M043, M044, and KD-M013); evidence `~/eggsearch-evidence/2026-12-10/audit/post-closure-audit-m043-m044-m013.md`, findings 1 and 3.

Why `ready`: the defect is one unreachable match arm and two sentences that describe it, the reachability argument is a short chain of code facts, and the missing evidence is re-capturable on the same tree. No product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/knowledge-delta-corrective-addendum.md` (active). This is M014.

## Long-term requirements

- `plans/000-long-term-specification.md` §3, §7: the local index is part of the retrieval contract, and what it holds must be knowable from the response that wrote it.
- `plans/001-terminology-and-domain-model.md` §2: one vocabulary, one meaning.
- `plans/003-planning-process.md` §2.5: a closure record must cite retained evidence, and an observation that was not retained is written as unverified rather than cited.
- `plans/003-planning-process.md` §7: corrective work is a new plan rather than an amendment.

## Applicable ADRs

- ADR-0021 (accepted, the knowledge-index concurrency and durability policy): the index stays a local, opt-in, privacy-bounded store; this plan changes no policy in it and no schema.
- ADR-0029 (the knowledge-delta cutoff provenance ladder): the ladder and the derived rungs are unaffected.

## Primary class

Invariant. The advice a caller receives must describe a behaviour the call can have, and the record that cites an observation must have retained it.

## Current implementation evidence at `0852e6e`

### A1 — the `skipped` arm cannot be reached

`empty_state_warning` (`src/meta/knowledge_delta/execute.rs:1023`) renders the `index_not_seeded` advice through three arms (`src/meta/knowledge_delta/execute.rs:1060-1075`). The first requires `plan.retained() == 0 && plan.skipped_count() > 0`; the second requires `plan.retained() == 0`; the third is the generic arm.

`EmptyStateReason::IndexNotSeeded` is produced at `src/meta/knowledge_delta/execute.rs:960`, inside the branch that requires `refresh == RefreshMode::Index`. `RefreshMode::Index.searches_live()` is `false` (`src/core/knowledge_delta.rs:1185`), so an index refresh performs no live retrieval and `deltas` is empty; `candidate_delta_count` (`src/meta/knowledge_delta/execute.rs:592`) is therefore zero, `budget_deltas` (`src/meta/knowledge_delta/execute.rs:1344`) emits nothing, and the retain plan computed at `src/meta/knowledge_delta/execute.rs:627` holds `retained == 0` and `skipped == 0`. The first arm therefore never fires, and the second always renders "no delta candidate was selected" — which in an index refresh is not a failure the caller caused, because that mode selects no live candidates at all.

M013's verification compared two states of the advice and asserted that they differ; it never exercised the `skipped_count() > 0` arm, because no reachable state produces it, and the guard it added passes on the arm that cannot run.

The retained live capture confirms the reachable text: `~/eggsearch-evidence/2026-12-10/m013/advice_and_read_back.json` holds "this call retained nothing because no delta candidate was selected; a live call with retain: true is the seeding step".

### A2 — three documents describe the unreachable arm as live behaviour

`architecture/research.md` § the knowledge-delta index contract says the `index_not_seeded` advice is "conditional on that report: a caller whose retain wrote records is not told to seed the index, a caller whose retain wrote nothing is told what was skipped, and only a caller that never asked to retain is told that a live call with `retain: true` is the seeding step". `docs/config.md` § the index states says the same of the operator-facing advice. `plans/closure/knowledge-delta/013-status.md` § Change, item 5, says "a caller whose retain wrote nothing is told what was skipped and what the seeding step is", and its live re-trial table says the index-refresh advice "names what this call retained and what it skipped".

None of those statements is what the code does. The skip reason is real, and it rides on the retain call's own `knowledge_brief_nothing_retained` warning; the index-mode advice cannot carry it, because the index holds no record of a retain that wrote nothing.

### A3 — the M013 closure's required evidence was not retained

M013's plan requires, under § Required closure evidence, "the index row counts before and after each retain" and "the `cache_status` table from the candidate, with the indexability decision beside it". A search of `~/eggsearch-evidence/2026-12-10/` finds no file containing `candidate_events` or `subject_evidence_edges`; `cache_status` appears only in the pre-fix `agent-trial/calls.jsonl` and in the gate logs. The M013 closure cites the retain counters and the index read-back, which are retained, and does not disclose that the row counts and the candidate-side `cache_status` table are not.

### A4 — the main M013 fix is sound and stays

The retain report itself is correct and stays: `src/meta/knowledge_delta/retain.rs:85` plans the write, the response publishes the `retain` object, and a retain that wrote nothing emits `knowledge_brief_nothing_retained` naming the reason. The live capture shows `retained 0 / skipped 2 / evidence_not_cacheable` and `retained 1 / skipped 0`, and the index read-back returns one delta with `provenance: "index_only"`.

## Objective

1. The `index_not_seeded` advice names only behaviour the call can have, and no branch of it is unreachable.
2. `architecture/research.md` and `docs/config.md` say what the advice does, including that the skip reason rides on the retain call's own warning.
3. The M013 closure record says the same, and names the evidence that was missing.
4. The index row counts before and after a retain, and the candidate-side `cache_status` table, are retained.

## Non-goals

- Do not change the index schema, the retention window, the partition rule, the busy-timeout and journal policy (M012), or the catalog.
- Do not change the retain report's shape, the skip reasons, or the `knowledge_brief_nothing_retained` warning.
- Do not make the index remember a retain that wrote nothing; that is a schema decision and a separate milestone.
- Do not change the cutoff ladder, the derivation, or any empty-state reason other than the `index_not_seeded` advice text.
- Do not reopen M006, M012, or M013.

## Options considered

- **Reduce the advice to its reachable states and say what actually happened (chosen).** The index-mode advice states that an index refresh selects no live candidates, so the call retained nothing, and points at the seeding step and the report the seeding call carries. The skip reason stays where it is real: the retain call's own warning.
- **Make the skip reason reachable in the index advice (rejected).** It would require the index to remember a retain that wrote nothing, which is a schema change and outside M013's non-goals and this milestone's scope.
- **Leave the advice and the documents alone (rejected).** A branch that cannot run, described in three places as if it could, is a false statement in the contract a caller reads.

## Invariants that cannot regress

- A retain that writes records still writes the same records, and still publishes the same `retain` object.
- A page whose `cache_status` is `not_cacheable` is never written to the index.
- The `index_not_seeded` empty-state reason keeps its name, and a caller who never asked to retain still receives the seeding advice.
- The index schema, the `0700` directory and `0600` file modes, the retention window, and the busy-timeout policy are unchanged.

## Expected production changes

- `src/meta/knowledge_delta/execute.rs`: the `index_not_seeded` advice is rendered from the states the call can actually be in — a caller who asked to retain, and a caller who did not — and the retain-requested arm states the index-mode cause instead of a plan-derived reason it cannot have.
- `src/meta/knowledge_delta/retain.rs`: unchanged unless the implementer finds a cleaner way to express the reachable states; the retain report's shape, the skip reasons, and `nothing_retained_reason` keep their current contract.
- `architecture/research.md` and `docs/config.md`: the sentences that describe the advice are corrected.
- `plans/closure/knowledge-delta/013-status.md`: the Change item 5 sentence, the live re-trial row, and the criterion-4 evidence row are corrected, with the correction recorded here and in this milestone's closure record.
- `~/eggsearch-evidence/2026-12-10/m014/`: the retained index row counts before and after a retain, and the candidate-side `cache_status` table with the indexability decision beside it.

## Migration and compatibility

No wire change and no schema change. A caller reading the `index_not_seeded` warning sees a sentence that describes what the call did; the warning's prefix, the empty-state reason, and every other response field stay as they are.

## Ordered work packages

1. **WP1 — Fix the advice.** Render the `index_not_seeded` advice from the reachable states, and drop the arm that cannot run.
2. **WP2 — Guard it.** A unit guard asserts the advice for each reachable state: a caller who asked to retain, and a caller who did not. The guard must fail if an unreachable arm is reintroduced.
3. **WP3 — Correct the documents.** Fix the two sentences in `architecture/research.md` and `docs/config.md`.
4. **WP4 — Correct the M013 record.** Fix the three statements in `plans/closure/knowledge-delta/013-status.md` and point the missing-evidence item at this milestone's retained artifacts.
5. **WP5 — Re-capture the missing evidence.** Re-run the M013 retain probes on this tree and retain the index row counts before and after each retain and the candidate-side `cache_status` table under `~/eggsearch-evidence/2026-12-10/m014/`.
6. **WP6 — Verify and record.** Run the focused suites and the canonical gate, write `plans/closure/knowledge-delta/014-status.md`, and update the registry and addendum rows.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_index
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Static guards and docs to update

- `src/meta/knowledge_delta/execute.rs` owns the empty-state advice.
- `tests/knowledge_delta_brief.rs` owns the advice and the retain-report assertions.
- `tests/knowledge_delta_index.rs` owns the index write, lookup, and partition behaviour.
- `architecture/research.md` owns the knowledge-delta contract; `docs/config.md` owns the operator-facing index documentation.

## Acceptance criteria

1. The `index_not_seeded` advice names only behaviour the call can have, and a guard fails when an unreachable arm is reintroduced.
2. `architecture/research.md` and `docs/config.md` state the advice as it is delivered, including that the skip reason rides on the retain call's own warning.
3. The M013 closure record states the same and names the retained evidence that was missing.
4. The index row counts before and after a retain and the candidate-side `cache_status` table are retained under `~/eggsearch-evidence/2026-12-10/m014/`.
5. A retain that writes records still writes the same records, and the index read still returns the delta with `provenance: "index_only"`.
6. `make check` exits 0, and the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If making the advice truthful would require the index to store a retain that wrote nothing, stop and record it; that is a schema decision and a separate milestone.
- If the retained record shape would change, stop and record it.
- Do not reopen M012's busy-timeout and journal policy to make a write land.

## Required closure evidence

- The retained index row counts before and after each retain, and the candidate-side `cache_status` table with the indexability decision beside it.
- The live capture of the corrected advice for a caller who asked to retain and for one who did not.
- The focused suite results and the `make check` log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/2026-12-10/m014/`.
- `plans/closure/knowledge-delta/014-status.md`, plus the registry and addendum updates.