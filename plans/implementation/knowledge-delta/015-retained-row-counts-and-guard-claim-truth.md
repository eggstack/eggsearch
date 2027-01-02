# M015 — The Retained Row Counts Contradict Their Own Table, and the Record States a Guard Stronger Than the One It Has

Status: closed

Date: 2026-12-11

Owner: the M014 retained evidence, the record claims that cite it, and the advice sentence those claims describe

Subsystem: knowledge-delta (corrective addendum)

Planning baseline: `28d57441e3327e2b8e18acfd82a9f503dc12f309` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-133-g28d5744`), clean working tree

Predecessor (closed, not reopened): M013 (the retain report, the cacheability vocabulary, and the conditional seeding advice) and M014 (the two-arm advice and the retained evidence). This plan corrects the evidence and the claims M014 left behind; it does not reopen either milestone.

Registered by: the 2026-12-11 post-closure review of `e21b61f` and `28d5744` (M045, M046, M047, KD-M014); evidence `~/eggsearch-evidence/2026-12-11/review/post-closure-review-m045-m046-m047-m014.md`, findings 3, 4, and 5, and the minor clause.

Why `ready`: four bounded items — one artifact sentence, one guard rule, two record sentences, and one word in a published warning. Each has a measured anchor on the delivered tree, and no product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/knowledge-delta-corrective-addendum.md` (active). This is M015.

## Long-term requirements

- `plans/000-long-term-specification.md` §3, §7: what the index holds must be knowable from the response that wrote it, so a retained count and the artifact reporting it are one contract.
- `plans/001-terminology-and-domain-model.md` §2: one vocabulary, one meaning. A warning that points at "that call" while two calls are in view has no single meaning.
- `plans/003-planning-process.md` §2.5, §7: a claim in a closure record must name evidence that establishes it, and corrective work is a new plan.

## Applicable ADRs

- ADR-0021 (Knowledge-Index Concurrency and Durability): the index schema, the retention window, the busy timeout, and the journal policy are untouched; only the artifact that reports a retain's row counts is corrected.
- ADR-0029 (Derived Cutoff Upper Bounds): the cutoff ladder, its provenance labels, and its confidence values are untouched.
- ADR-0006 (Keyless Metasearch and Deterministic Retrieval): the warning text is part of the response surface a keyless caller reads, so its prefix and its empty-state reason are fixed while its sentence is corrected.

## Primary class

Polish. The delivered behaviour is correct: the advice has exactly two arms and both are reachable, and the retain writes the rows the table reports. What is wrong is one evidence sentence that contradicts its own table, two record sentences that outrun what the code establishes, and one word in a published warning whose referent the reader cannot identify.

## Current implementation evidence at `28d5744`

### A1 — The retained row counts contradict their own table

`~/eggsearch-evidence/2026-12-10/m014/index_row_counts.txt` (881 bytes, 16 lines) reports one retain per probe. Its probe-1 row (`:10`) reads `retained 1, skipped 0` with `documents 0 -> 1`, `candidate_events 0 -> 1`, `subjects 0 -> 3`, and `subject_evidence_edges 0 -> 0`. The prose beneath it (`:15`) says "no candidate event and no subject-evidence edge was written".

Two independent readings agree with the table and none with the prose. The retained payload agrees: `live_capture.json` records the same probe at `retain_probes[1]` with `candidate_events 0 -> 1`, `documents 0 -> 1`, `subjects 0 -> 3`, and `subject_evidence_edges 0 -> 0`. The write path agrees: `EvidenceIndex::retain` writes each record through `insert_record` (`src/meta/knowledge_delta/index.rs:219`), which deletes and re-inserts that record's `candidate_events` row (`:419`), so a retain that writes one document necessarily writes one candidate event. The prose is the error, and it is the sentence a reader consults when asking which tables a retain touches.

The artifact lives outside the repository, so no guard can read it, and the correction is a labelled sentence rather than a re-capture: a fresh run would be a new observation on a different process, and the disproved sentence would disappear instead of being corrected. The M047 precedent — keep the original beside the correction — is what applies here.

### A2 — The record claims a guard stronger than the one it has

`plans/closure/knowledge-delta/014-status.md:37` (criterion 1) says `the_index_not_seeded_advice_has_no_unreachable_arm` "fails when a third arm returns".

The guard (`src/meta/knowledge_delta/execute/seeding_advice_tests.rs:80-95`) takes the `empty_state_warning` function body and asserts one thing: `!body.contains("skipped_count")` (`:92`). It does not count arms and does not inspect their guards.

The pre-M014 shape (`git show 0852e6e:src/meta/knowledge_delta/execute.rs`, `:1060-1072`) had two `Some(...)` arms. The second, `Some(plan) if plan.retained() == 0`, carries no `skipped_count`, so re-adding that arm alone passes the guard. The guard fails only when the reintroduced arm also branches on a skip count — which is the arm the milestone removed, not the class the criterion names.

The consequence is a claim, not a behaviour: the delivered advice has two arms, and `the_unseeded_advice_names_the_seeding_step_and_the_report_it_carries` plus `the_retain_requested_advice_names_the_index_mode_cause` cover both reachable states. What a reader loses is the protection the record says exists.

### A3 — The record calls M013's suite-level test unchanged

`plans/closure/knowledge-delta/014-status.md:27` (Change item 3) places the new suite-level guard "beside M013's `the_seeding_advice_differs_for_a_caller_who_already_retained`, which is unchanged and still passes".

`e21b61f` changed that test in three places, measured by diff against `0852e6e:tests/knowledge_delta_brief.rs`: the `assert_ne!` message at `tests/knowledge_delta_brief.rs:1474` (was "a caller who already retained is not told to repeat the step"), a new assertion at `:1477-1481` that reconstructs the index-mode cause, and `assert_eq!(retained["retain"]["retained"], 0)` at `:1485`. The test keeps its name and its `assert_ne!` identity, so "still passes" is true; "unchanged" is not.

### A4 — The advice names a call the reader cannot identify

`src/meta/knowledge_delta/execute.rs:1062` (the retain-requested arm) ends: "a live call with retain: true is the seeding step, and that call's own warning names the reason anything was skipped".

The call that renders the advice can carry its own `knowledge_brief_nothing_retained` warning. The retained payload for the retain-requested probe does exactly that: `nothing_retained: no index record was written; no delta candidate was selected` (`live_capture.json`, `advice_states.with_retain.payload.warnings`), and it names no skip. So "that call" has a nearest referent whose warning says nothing about skipping, while the intended referent is the seeding call, which has not run yet.

`architecture/research.md:337` and `docs/config.md:845` already resolve the ambiguity — both say "the seeding call's own warning names the reason anything was skipped" — while the assertion at `src/meta/knowledge_delta/execute/seeding_advice_tests.rs:58` repeats the ambiguous phrase. The code, the assertion, and the documents therefore disagree on one word.

## Objective

1. The retained row-count artifact agrees with its own table on every probe, and the correction is labelled beside the sentence it corrects rather than substituted for it.
2. The M014 record's criterion-1 claim is what the guard establishes: the `IndexNotSeeded` arm has exactly two arms, neither guarded, and a third arm fails whether or not it branches on a skip count.
3. The M014 record's Change item 3 names the three changes `e21b61f` made to M013's suite-level test instead of calling the test unchanged.
4. The advice names the call that carries the skip reason, the unit assertion pins that phrase, and the code agrees with `architecture/research.md` and `docs/config.md`.

## Non-goals

- Do not re-capture the live evidence. A fresh run is a new observation on a different process, not a correction of the retained one.
- Do not change the retain report, the skip reasons, the index schema, the retention window, or the empty-state vocabulary.
- Do not change the advised step, the empty-state reason `index_not_seeded`, or the warning prefix.
- Do not add a warning code, a response field, or an advertised property.
- Do not reopen M013 or M014; the correction lands in the M014 record and the evidence it cites.
- Do not add a guard that reads outside the repository: the evidence directory has no `~/eggsearch-evidence` in a keyless CI run.

## Options considered

- **Correct the prose, keep the original beside it, and disclose both the artifact and the guard claim in the M014 record (chosen).** The evidence stays a record of what was measured, and the claim a reader relies on is bounded by what the code establishes.
- **Re-capture the probe with the counting script (rejected).** A new run reads a different process and a fresh partition; the disproved sentence would vanish, and nothing would then record that the artifact once contradicted itself.
- **Correct the table to match the prose (rejected).** The table is the SQLite reading, the retained payload agrees with it, and the write path at `src/meta/knowledge_delta/index.rs:419` explains it. The prose is the error.
- **Guard the row-count script against the write path (rejected).** The script lives outside the repository, and the guard that would run in CI cannot see it.
- **Correct only the criterion-1 wording and leave the guard (rejected alone).** The record would then be honest about a guard that does not protect the class the milestone exists to prevent.
- **Make a third arm unrepresentable by extracting the advice into a `bool`-parameter function (rejected).** It moves production code for an invariant the arm rule already establishes, and it does not change what the reader sees.

## Invariants that cannot regress

- The `index_not_seeded` advice has exactly two arms, one per reachable state, and no arm branches on a count the call cannot carry.
- The advice's prefix, its empty-state reason, and the call that carries the skip reason stay as delivered.
- The retain report, the skip reasons, the index tables, the indexability rule, and the retention window are unchanged.
- The retained row counts keep matching the write path on all four tables: `documents`, `subjects`, `candidate_events`, and `subject_evidence_edges`.
- The advertised surface and the pinned figures do not move from `28d5744`.
- `make check` stays green.

## Expected production changes

- `src/meta/knowledge_delta/execute.rs`: one advice sentence names the seeding call rather than "that call".
- `src/meta/knowledge_delta/execute/seeding_advice_tests.rs`: the arm-count and no-guard rule replaces the `skipped_count` scan, and the assertion at `:58` pins the named phrase.
- `plans/closure/knowledge-delta/014-status.md`: criterion 1's evidence cell, Change item 1's sentence, and Change item 3's "unchanged" clause.
- `~/eggsearch-evidence/2026-12-10/m014/index_row_counts.txt` and `advice_states.md`: the labelled correction and the warning extract.
- `plans/closure/knowledge-delta/015-status.md`: this milestone's closure record.

## Migration and compatibility

One published warning text changes by one word: "that call's own warning" becomes "the seeding call's own warning". The prefix `knowledge_brief_index_not_seeded:`, the empty-state reason, and every other field stay. The repository's suite matches the warning prefix (`tests/knowledge_delta_brief.rs:1420`, `:1447`, `:1469`, `:1516`) and phrase fragments, never the whole sentence, so no test other than the assertion at `seeding_advice_tests.rs:58` moves. A caller that matched the whole sentence would break, and no such caller is in the repository; the string change is recorded as a published-surface change in the closure record. No schema, retention, default, or advertised change.

## Ordered work packages

1. **WP1 — Correct the retained artifact.** In `index_row_counts.txt`, make the probe-1 prose agree with its table on all four readings (`documents`, `candidate_events`, `subjects`, and no `subject_evidence_edges`), keep the original sentence beside the correction, and name the write path (`src/meta/knowledge_delta/index.rs:419`) that explains it. In `advice_states.md`, label the `Warning:` line (`:15`, `:27`) as the advice line, and add the retain-requested call's own `nothing_retained` warning, because WP3's sentence turns on which warning the reader can see.
2. **WP2 — Strengthen the guard.** Replace the `skipped_count` scan in `the_index_not_seeded_advice_has_no_unreachable_arm` with the arm rule: take the `IndexNotSeeded` arm (`src/meta/knowledge_delta/execute.rs:1060`) and its inner `match` block through `:1067`, split the arms at top-level `=>` by brace depth, and assert exactly two arms, one `None` and one `Some(_)`, neither carrying an `if` guard and neither calling `retained()` or `skipped_count()`. Keep both reachable-state tests and the guard's name.
3. **WP3 — Name the call in the advice.** Change `src/meta/knowledge_delta/execute.rs:1062` to say "the seeding call's own warning names the reason anything was skipped", and update the assertion at `src/meta/knowledge_delta/execute/seeding_advice_tests.rs:58` to pin that phrase.
4. **WP4 — Correct the record.** Criterion 1's evidence cell states the arm rule and what it establishes; Change item 1 names the seeding call; Change item 3 names `tests/knowledge_delta_brief.rs:1474`, `:1477-1481`, and `:1485` instead of "unchanged".
5. **WP5 — Mutation evidence.** Re-add the pre-M014 second arm `Some(plan) if plan.retained() == 0` and observe the strengthened guard fail where the old one passed; then restore the `skipped_count`-branching arm and observe the same failure; revert both and retain the raw outputs with the reverted state.
6. **WP6 — Verify and record.** Re-measure the suite counts, run the focused suites and the canonical gate, write `plans/closure/knowledge-delta/015-status.md`, and update the registry and addendum rows.

## Focused and broad verification

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Static guards and docs to update

- `src/meta/knowledge_delta/execute/seeding_advice_tests.rs` owns the arm rule and the phrase assertion.
- `src/meta/knowledge_delta/execute.rs` owns the advice sentence the rule reads.
- `plans/closure/knowledge-delta/014-status.md` owns the three claims.
- `architecture/research.md:337` and `docs/config.md:845` own the description and already carry the named phrase; they are checked, not edited.
- `docs/test-inventory.md` and `architecture/testing.md` are unchanged: the guard keeps its name, so the `--lib knowledge_delta` suite stays at 33 tests.
- The files under `~/eggsearch-evidence/2026-12-10/m014/` are outside the repository, and no guard reads them. `repo-hygiene` is unaffected.

## Acceptance criteria

1. The artifact's probe-1 prose agrees with its table and with the retained payload on all four readings, the original sentence is kept beside the correction, the write path is named, and no re-capture is claimed; the advice extract is labelled and carries the retain-requested call's own `nothing_retained` warning.
2. The strengthened guard fails on the pre-M014 second arm and on the `skipped_count`-branching arm, passes on the delivered code, and the M014 record's criterion 1 states that rule; both mutations are performed, observed, and reverted.
3. The M014 record's Change item 3 names `tests/knowledge_delta_brief.rs:1474`, `:1477-1481`, and `:1485` instead of calling the test unchanged.
4. The advice names the seeding call, the assertion at `seeding_advice_tests.rs:58` pins the phrase, and the sentence agrees with `architecture/research.md:337` and `docs/config.md:845`.
5. `make check` exits 0, and this plan's closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If the arm rule cannot separate the two arms without parsing Rust, stop and record it; the fallback is the record correction alone, because a text rule a reader cannot trust is worse than the claim it replaces.
- If the evidence extract cannot be labelled without re-capturing it, stop and disclose; the correction must never become an unlabelled edit.
- Do not re-capture the live evidence to make a statement true.
- Do not change the advice's prefix, its empty-state reason, the retain report, or the index — including to make the sentence easier to word.

## Required closure evidence

- The two mutation outputs with the guard's failure message for each, and the reverted state.
- The corrected artifact lines shown with the retained original beside them.
- The measured suite counts and the gate log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/2026-12-11/m015/`.
- `plans/closure/knowledge-delta/015-status.md` plus the registry and addendum rows.
