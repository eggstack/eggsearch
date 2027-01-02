# M014 The Conditional Seeding Advice Names Only What the Call Can Do — Closure Evidence

Status: closed

Source plan: `plans/implementation/knowledge-delta/014-conditional-seeding-advice-and-retained-evidence.md`

Roadmap: `plans/subsystems/knowledge-delta-corrective-addendum.md` §4, row M014

Implementation: `e21b61f` on `release/v0.4.5`, base `0852e6e41e715acf110b5e230e46cbff5f56fceb` (`eggsearch 0.4.5`, `v0.4.5-130-g0852e6e`). The same commit carries M045, M046, and M047; none of them reopens this milestone, and this milestone reopens none.

Decision authority: ADR-0021 (the knowledge-index concurrency and durability policy), ADR-0029 (the cutoff provenance ladder), and ADR-0006 (keyless metasearch) are untouched. The index schema, the retention window, the partition rule, the busy-timeout and journal policy, the cutoff ladder, the retain report's shape, and the skip reasons are unchanged.

## Defect

The `index_not_seeded` advice was rendered through three arms. The first required a retain plan with a non-zero retained count and a non-zero skip count; the second required a zero retained count; the third was the generic arm.

`EmptyStateReason::IndexNotSeeded` is produced only on an index refresh, and `RefreshMode::Index.searches_live()` is `false`. An index refresh therefore performs no live retrieval, `candidate_delta_count` is zero, `budget_deltas` emits nothing, and the retain plan computed for that call holds `retained == 0` and `skipped == 0`. The first arm could not run, and the second always rendered the generic wording that describes a selection failure rather than the index-mode cause.

Three documents described the unreachable arm as live behaviour: `architecture/research.md`, `docs/config.md`, and the M013 closure record, which stated that a caller whose retain wrote nothing is told what was skipped. The skip reason is real, but it rides on the retain call's own `knowledge_brief_nothing_retained` warning; an index refresh cannot carry it, because the index holds no record of a retain that wrote nothing.

M013's plan required the index row counts before and after each retain and the candidate-side `cache_status` table with the indexability decision beside it. Neither artifact was retained.

## Change

1. `src/meta/knowledge_delta/execute.rs`: the `index_not_seeded` advice is rendered from the two states the call can be in — a caller who asked to retain, and a caller who did not. The retain-requested arm states the index-mode cause (an index refresh selects no live candidates, so this call retained nothing) and points at the seeding call's own `knowledge_brief_nothing_retained` warning for the skip reason. The arm that required a non-zero skip count is gone.
2. `src/meta/knowledge_delta/execute/seeding_advice_tests.rs` (new): four unit guards — one per reachable state, one that asserts the index-mode advice names no skip reason, and one that fails when an unreachable arm is reintroduced.
3. `tests/knowledge_delta_brief.rs`: a suite-level guard for the same two reachable states, beside M013's `the_seeding_advice_differs_for_a_caller_who_already_retained`. That test keeps its name and its `assert_ne!` identity, and the same commit changed its assertion message (`tests/knowledge_delta_brief.rs:1474`), added an assertion that reconstructs the index-mode cause (`:1477-1481`), and added `assert_eq!(retained["retain"]["retained"], 0)` (`:1485`), so it still passes but it is not unchanged.
4. `architecture/research.md` and `docs/config.md`: the sentences that describe the advice are corrected, and both state that the skip reason rides on the retain call's own warning.
5. `plans/closure/knowledge-delta/013-status.md`: the Change item, the live re-trial row, and the criterion-4 evidence row are corrected, and the missing evidence is named and pointed at this milestone's retained artifacts.

The Change list is corrected by the M015 milestone: item 1 names the warning code that carries the skip reason, item 3 replaces "unchanged" with the three changes the same commit made to M013's suite-level test, and criterion 1's evidence cell states the arm rule the guard establishes. `docs/test-inventory.md` and `architecture/testing.md` are unchanged, because the guard keeps its name and the `--lib knowledge_delta` suite stays at 33 tests.

No response field, warning code, empty-state reason, retain counter, skip reason, index table, or default changes. The advice's prefix, its empty-state reason, and every other field of the response stay as they are.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | The `index_not_seeded` advice names only behaviour the call can have, and a guard fails when an unreachable arm is reintroduced | Met by `the_index_not_seeded_advice_has_no_unreachable_arm` in src/meta/knowledge_delta/execute/seeding_advice_tests.rs, which takes the `IndexNotSeeded` arm and its inner `match retain_plan` and asserts exactly two arms, one `None` and one `Some(_)`, neither carrying an `if` guard and neither calling `retained()` or `skipped_count()`, so a third arm fails and a count-guarded replacement fails too; and by `the_index_mode_advice_names_no_skip_reason` in src/meta/knowledge_delta/execute/seeding_advice_tests.rs, which fails when the index-mode advice names a skipped count. The two reachable states are covered by `the_unseeded_advice_names_the_seeding_step_and_the_report_it_carries` and `the_retain_requested_advice_names_the_index_mode_cause` in src/meta/knowledge_delta/execute/seeding_advice_tests.rs. This cell is corrected by the M015 milestone, which strengthened the guard to the arm rule; the correction is recorded in `plans/closure/knowledge-delta/015-status.md`. |
| 2 | `architecture/research.md` and `docs/config.md` state the advice as it is delivered, including that the skip reason rides on the retain call's own warning | Both documents state the two reachable states, name the index-mode cause, and name the retain call's own warning as the carrier of the skip reason. |
| 3 | The M013 closure record states the same and names the retained evidence that was missing | `plans/closure/knowledge-delta/013-status.md` § Change item 5, § live re-trial row, and § criterion-4 row are corrected by this milestone, and the row names the retained artifacts under `~/eggsearch-evidence/2026-12-10/m014/`. |
| 4 | The index row counts before and after a retain and the candidate-side `cache_status` table are retained | Retained at `~/eggsearch-evidence/2026-12-10/m014/index_row_counts.txt` and `~/eggsearch-evidence/2026-12-10/m014/cache_status_table.md`, with the raw payloads in `~/eggsearch-evidence/2026-12-10/m014/live_capture.json`. |
| 5 | A retain that writes records still writes the same records, and the index read still returns the delta with `provenance: "index_only"` | Met by `retain_uses_fetched_public_evidence_and_index_mode_is_offline` in tests/knowledge_delta_brief.rs, and observed live: the retain wrote one document row and three subject rows, and the following index refresh returned one delta with `provenance: "index_only"`. |
| 6 | The canonical gate exits 0, and the closure record, registry row, and addendum row read `closed` | The gate log cited below; the three statuses are flipped in the closing commit. |

## Live re-trial on the candidate

Run against an index-enabled server whose partition held no retained document, with the keyless `hn_algolia` and `wikipedia` providers, and against a fresh partition for the two advice states. The captures are retained at `~/eggsearch-evidence/2026-12-10/m014/live_capture.json`, `~/eggsearch-evidence/2026-12-10/m014/index_row_counts.txt`, `~/eggsearch-evidence/2026-12-10/m014/cache_status_table.md`, and `~/eggsearch-evidence/2026-12-10/m014/advice_states.md`.

| Probe | Result |
|---|---|
| live retain, topic whose two selected deltas are not cacheable | retained 0, skipped 2, reason `evidence_not_cacheable`, warning `knowledge_brief_nothing_retained`; the four index tables stayed empty |
| live retain, topic whose selected delta is cacheable | retained 1, skipped 0, no warning; `documents` 0 to 1 and `subjects` 0 to 3 |
| index refresh after that retain | one delta with `provenance: "index_only"` |
| index refresh on a fresh partition, no retain requested | `index_not_seeded`; the advice names the seeding step and the report the seeding call carries |
| index refresh on a fresh partition, retain requested | `index_not_seeded`; the advice names the index-mode cause and points at the seeding call's own warning for the skip reason |

The candidate-side `cache_status` table pairs each candidate with the indexability decision the fetch vocabulary derives from it: the two skipped candidates were `not_cacheable` and the retained candidate was `miss`. The statuses are the ones a cold first fetch of each candidate produces, which is the condition the retain saw; the fetch cache is in-memory per process.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib knowledge_delta` | 33 passed, 0 failed |
| `cargo test --locked --all-features --test knowledge_delta_brief` | 64 passed, 0 failed |
| `cargo test --locked --all-features --test static_guards` | 83 passed, 0 failed |
| `python3 packaging/check-planning-consistency.py` | planning-consistency: ok |
| `./packaging/check-repo-hygiene.sh` | repo-hygiene: ok |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | GATE_EXIT: 0 |

The canonical gate log for the implementation candidate is retained at `~/eggsearch-evidence/2026-12-10/gate/make-check.log`; the gate re-run on the closing tree is retained at `~/eggsearch-evidence/2026-12-10/gate/make-check-closing.log`.

## Migration, security, and documentation

- Migration: none. The warning's prefix, its empty-state reason, and every other field of the response are unchanged; only the wording of the advice and the arms that render it change.
- Security: no change to the trust model, the sanitization tiers, the credential handling, the outbound-request policy, or the index's privacy bounds. The index schema, the `0700` directory and `0600` file modes, the retention window, and the busy-timeout policy are unchanged.
- Documentation: `architecture/research.md` and `docs/config.md` carry the corrected sentences, and the M013 closure record names the correction.

## Known limitations

- An index refresh still cannot name the reason an earlier retain wrote nothing, because the index keeps no record of it. The advice points at the seeding call, which carries the reason, rather than at a reason the index does not hold.
- The retain report's skip reasons are counts, not the identities of the skipped deltas. The deltas stay in the response's delta list with their own provenance and date source.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the retain-requested arm names the index-mode cause in prose rather than a code, because the empty-state reason already carries `index_not_seeded` and a second code would widen the vocabulary the tool-matrix guard owns.

## Recommendation

Close M014. The advice names only what the call can have, every arm it can reach is guarded, the three documents that described the unreachable arm are corrected, and the evidence M013's record required and did not keep is retained.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```
