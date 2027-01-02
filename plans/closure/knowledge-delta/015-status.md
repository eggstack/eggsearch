# M015 The Retained Row Counts and the M014 Record Now State What the Code Establishes — Closure Evidence

Status: closed

Source plan: `plans/implementation/knowledge-delta/015-retained-row-counts-and-guard-claim-truth.md`

Roadmap: `plans/subsystems/knowledge-delta-corrective-addendum.md` §4, row M015

Implementation: `6e9380f` on `release/v0.4.5`, base `28d57441e3327e2b8e18acfd82a9f503dc12f309` (`eggsearch 0.4.5`, `v0.4.5-133-g28d5744`). The same commit carries M048 and M049; none of them reopens this milestone, and this milestone reopens none.

Decision authority: ADR-0021 (knowledge-index concurrency and durability), ADR-0029 (derived cutoff upper bounds), and ADR-0006 (keyless metasearch) are untouched. The index schema, the retention window, the busy timeout, the journal policy, the retain report, the skip reasons, the empty-state vocabulary, and the warning prefix are unchanged. One published advice sentence changes by one word.

## Defect

1. The retained row-count artifact contradicted its own table. Its probe-1 row reads `retained 1, skipped 0` with `documents 0 -> 1`, `candidate_events 0 -> 1`, `subjects 0 -> 3`, and `subject_evidence_edges 0 -> 0`; the prose beneath it said no candidate event and no subject-evidence edge was written. Two independent readings agree with the table: the retained payload in `live_capture.json` records the same four readings for the same probe, and `EvidenceIndex::retain` writes each record through `insert_record` (`src/meta/knowledge_delta/index.rs:219`), which deletes and re-inserts that record's `candidate_events` row (`:419`), so a retain that writes one document necessarily writes one candidate event.
2. The M014 record claimed a guard stronger than the one it had. Its criterion 1 said `the_index_not_seeded_advice_has_no_unreachable_arm` "fails when a third arm returns". The guard asserted one thing: that the advice function body does not contain the literal `skipped_count`. The pre-M014 second arm, `Some(plan) if plan.retained() == 0`, carries no skip count, so re-adding that arm alone passed the guard.
3. The M014 record called M013's suite-level test unchanged. `e21b61f` changed `the_seeding_advice_differs_for_a_caller_who_already_retained` in three places: the `assert_ne!` message at `tests/knowledge_delta_brief.rs:1474`, an added assertion that reconstructs the index-mode cause at `:1477-1481`, and `assert_eq!(retained["retain"]["retained"], 0)` at `:1485`. The test keeps its name and its `assert_ne!` identity, so "still passes" was true and "unchanged" was not.
4. The advice named a call the reader could not identify. The retain-requested arm ended "that call's own warning names the reason anything was skipped". The call that renders the advice can carry its own `knowledge_brief_nothing_retained` warning, and the retained payload shows that warning naming no skip; the intended referent is the seeding call, which has not run yet. `architecture/research.md:337` and `docs/config.md:845` already said "the seeding call's own warning", so the code and the documents disagreed on one word.

## Change

1. `~/eggsearch-evidence/2026-12-10/m014/index_row_counts.txt` and `advice_states.md`: the probe-1 prose now records one document row, one candidate-event row, and three subject rows, and no subject-evidence edge; the original sentence is kept beside the correction; the write path is named; the correction is labelled as the KD-M015 correction; and the artifact makes no claim to be a re-capture. In the advice extract, both `Warning:` lines are labelled as advice lines, the retain-requested call's own `knowledge_brief_nothing_retained: no index record was written; no delta candidate was selected` is added, and the pre-correction wording is noted.
2. `src/meta/knowledge_delta/execute.rs:1062`: "that call's own warning" becomes "the seeding call's own warning", so the sentence agrees with `architecture/research.md` and `docs/config.md`, which already named the seeding call.
3. `src/meta/knowledge_delta/execute/seeding_advice_tests.rs`: the assertion at `:58` pins the named phrase. `the_index_not_seeded_advice_has_no_unreachable_arm` now takes the `IndexNotSeeded` arm and its inner `match retain_plan`, splits the arms at top-level `=>` by brace depth through the helpers `match_arms` and `matching_brace`, and asserts exactly two arms, one `None` and one `Some(_)`, neither carrying an `if` guard and neither calling `retained()` or `skipped_count()`. The clippy finding the first draft raised (`patterns.iter().any(|p| *p == "Some(_)")`) was resolved with `patterns.contains(&"Some(_)")`.
4. `plans/closure/knowledge-delta/014-status.md`: criterion 1's evidence cell states the arm rule and what it establishes; Change item 1 names the `knowledge_brief_nothing_retained` warning code the skip reason rides on; Change item 3 names the three changes to M013's suite-level test instead of calling it unchanged; and a paragraph under the Change list records all three corrections and names this record.
5. The plan's expected-change list over-counted by one. Its Change item 1 reads "names the seeding call", and the record already said the retain-requested arm points at the seeding call's own `knowledge_brief_nothing_retained` warning, so no edit was needed to satisfy that clause as worded. Rather than invent one, the record's Change item 1 was used to name the warning code, which is what the A4 analysis establishes. That is a deviation from the plan's expected-change list, recorded here rather than silently absorbed.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | The artifact's probe-1 prose agrees with its table and with the retained payload on all four readings, the original sentence is kept beside the correction, the write path is named, no re-capture is claimed, and the advice extract is labelled and carries the retain-requested call's own `knowledge_brief_nothing_retained` warning | The two artifacts under `~/eggsearch-evidence/2026-12-10/m014/` carry the corrected sentences, the retained originals, the write path at `src/meta/knowledge_delta/index.rs:419`, and the correction labels; the advice extract adds the retain call's own warning. Both are shown in the table below. |
| 2 | The strengthened guard fails on the pre-M014 second arm and on a `skipped_count`-branching arm, passes on the delivered code, and the M014 record's criterion 1 states the rule; both mutations are performed, observed, and reverted | Met by `the_index_not_seeded_advice_has_no_unreachable_arm` in src/meta/knowledge_delta/execute/seeding_advice_tests.rs, which failed on both mutations and passes on the delivered code; `plans/closure/knowledge-delta/014-status.md` criterion 1 states the arm rule. The mutation outputs are recorded below. |
| 3 | The M014 record's Change item 3 names the three changes `e21b61f` made to M013's suite-level test | `plans/closure/knowledge-delta/014-status.md` Change item 3 names the assertion message at `tests/knowledge_delta_brief.rs:1474`, the added assertion at `:1477-1481`, and the equality at `:1485`. |
| 4 | The advice names the seeding call, the assertion pins the phrase, and the sentence agrees with the two documents | Met by `the_retain_requested_advice_names_the_index_mode_cause` in src/meta/knowledge_delta/execute/seeding_advice_tests.rs, which contains the phrase assertion at `:58`; `architecture/research.md:337` and `docs/config.md:845` carry the same sentence. |
| 5 | The canonical gate exits 0, and this plan's closure record, registry row, and addendum row read `closed` | The closing gate log cited below carries `GATE_EXIT: 0`; the three statuses are flipped in the closing commit. |

## Mutation evidence

Two mutations were performed on the delivered tree, observed, and reverted.

- The pre-M014 second arm `Some(plan) if plan.retained() == 0` was re-added after `Some(_)`. The compiler reported an unreachable pattern at `src/meta/knowledge_delta/execute.rs:1064`, which is itself evidence that the arm cannot run, and `the_index_not_seeded_advice_has_no_unreachable_arm` failed with the arm count comparison, left 3 against right 2, quoting the whole advice function. The arm was removed and the suite is green. The raw output is retained at `~/eggsearch-evidence/2026-12-11/m015/guard-mutation-second-arm.txt`.
- A `skipped_count`-branching arm was restored inside the `Some(_)` arm. The guard failed at `src/meta/knowledge_delta/execute/seeding_advice_tests.rs:171` with "the index-mode advice branches on no count the call cannot carry", quoting the arm. The arm was restored to the delivered text and the suite is green. The raw output is retained at `~/eggsearch-evidence/2026-12-11/m015/guard-mutation-skip-arm.txt`.

## Corrected evidence with the originals retained

| Artifact | Pre-correction statement | Correction |
|---|---|---|
| `index_row_counts.txt` | the probe-1 prose said no candidate event and no subject-evidence edge was written | one document row, one candidate-event row, and three subject rows were written, and no subject-evidence edge; the original sentence stays beside the correction, the write path at `src/meta/knowledge_delta/index.rs:419` explains it, and the file is labelled as the KD-M015 correction |
| `advice_states.md` | both advice lines were labelled `Warning:` | both are labelled as advice lines; the retain-requested call's own `knowledge_brief_nothing_retained: no index record was written; no delta candidate was selected` is added; the pre-correction wording is noted |

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib knowledge_delta` | 33 passed, 0 failed |
| `cargo test --locked --all-features --test knowledge_delta_brief` | 64 passed, 0 failed |
| `cargo test --locked --all-features --test static_guards` | 86 passed, 0 failed |
| `python3 packaging/check-planning-consistency.py` | planning-consistency: ok |
| `./packaging/check-repo-hygiene.sh` | repo-hygiene: ok |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | GATE_EXIT: 0 |

The canonical gate on the implementation tree is retained at `~/eggsearch-evidence/2026-12-11/gate/make-check-implementation.log`: 104 test-binary invocations reported `test result: ok`, none reported `FAILED`, and the log carries no `GATE_EXIT:` line because `make check` prints none. The gate re-run on the closing tree is retained at `~/eggsearch-evidence/2026-12-11/gate/make-check-closing.log` and carries `GATE_EXIT: 0`.

## Migration, security, and documentation

- Migration: one published warning text changes by one word. The prefix `knowledge_brief_index_not_seeded:`, the empty-state reason, and every other field stay. The repository's tests match the warning prefix and phrase fragments, never the whole sentence, so the assertion at `seeding_advice_tests.rs:58` is the only site that moved. A caller that matched the whole sentence would break, and no such caller is in the repository.
- Security: no change to the trust model, the sanitization tiers, the credential handling, the outbound-request policy, or the index's privacy bounds. The index schema, the directory and file modes, the retention window, and the busy-timeout policy are unchanged.
- Documentation: `architecture/research.md` and `docs/config.md` already carried the named phrase and were checked, not edited; the M014 record carries the three corrections.

## Known limitations

- The evidence directory is outside the repository and no guard reads it. A reader who checks the artifact sees the correction beside the original rather than a fresh capture; the milestone deliberately did not re-capture, because a new run observes a different process and would erase the contradiction instead of recording it.
- The arm rule parses Rust text: it splits the `match` at top-level `=>` by brace depth and requires exactly two arms. A reformatting that wraps an arm in an extra block changes what the splitter sees, and the mutation evidence records what it catches rather than proving the parser total.
- The published sentence changed by one word. A caller outside this repository that matched the whole string would need to match the new one; the prefix and the empty-state reason it can key on did not move.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the retain-requested arm names the index-mode cause in prose rather than a code, because the empty-state reason already carries `index_not_seeded` and a second code would widen the vocabulary the tool-matrix guard owns.

## Recommendation

Close KD-M015. The retained artifact agrees with its own table and with the write path, the M014 record claims the guard that exists, the suite-level test is described as it changed, and the advice names the call that carries the skip reason.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```
