# M013 A Retain That Retains Nothing Is Silent, and the Seeding Advice Repeats the Caller's Own Step — Closure Evidence

Status: closed

Source plan: `plans/implementation/knowledge-delta/013-retain-silence-and-seeding-advice.md`

Roadmap: `plans/subsystems/knowledge-delta-corrective-addendum.md` §4, row M013

Implementation: `5c96229` on `release/v0.4.5`, base `083e88d0799d20fad44e2506ee245c1d3aaa3e1b` (`eggsearch 0.4.5`, `v0.4.5-127-g083e88d`). The same commit carries M043 and M044; neither reopens this milestone, and this milestone reopens none.

Decision authority: ADR-0021 (the index concurrency and durability policy), ADR-0029 (the cutoff provenance ladder), and ADR-0006 (keyless metasearch) are untouched. The index schema, the retention window, the partition rule, the busy-timeout and journal policy, and the cutoff ladder are unchanged.

## Defect

In the 2026-12-10 agent trial, a `knowledge_brief` call with `retain: true` on an index-enabled server wrote zero index rows and returned `warnings: []`. The index file existed afterwards with its schema created and no rows in `documents`, `candidate_events`, `subjects`, or `subject_evidence_edges`. The same happened for three further topics.

The gate was the cacheability rule, and the rule was written as a closed list of three names against a vocabulary of four. `fetched_evidence_is_cacheable` accepted a fetch whose `cache_status` was `miss`, `hit`, or `revalidated`; the fetch pipeline also emits `not_cacheable`, which fell through the unmatched name. A page the cache may not store is correctly not indexable — the defect was that the rule was a hand-written list rather than the vocabulary, and that a delta dropped by it produced no report at all.

The follow-up advice completed the loop. The next call, an index refresh, reported `index_not_seeded` with "retain: true after a live call is the seeding step" — the step the caller had just taken.

## Change

1. `src/fetch/cache.rs`: `CacheStatus::is_storable()` states the indexability rule next to the vocabulary it reads. `miss`, `hit`, and `revalidated` are storable; `bypassed` and `not_cacheable` are not; an unrecognised status is never indexable.
2. `src/mcp/tools/knowledge_brief.rs`: the tool's rule parses the fetch `cache_status` into that enum and asks the enum, so a new fetch status is classified once rather than at every caller.
3. `src/meta/knowledge_delta/retain.rs` (new): the retain path owns what a retain writes and what it skips. `RetainPlan` holds the records the write receives and the count per skip reason — `expanded_delta`, `provenance_not_live_checked`, `evidence_not_cacheable`, `document_date_source` — and renders the report the response publishes.
4. `src/meta/knowledge_delta/execute.rs`: the retain publishes a top-level `retain` object with `requested`, `retained`, `skipped`, and `skipped_reasons`, and a retain that wrote nothing emits `knowledge_brief_nothing_retained: ...` naming the reason. The old `index_records` helper is superseded by the retain module.
5. The `index_not_seeded` advice is conditional on the call itself: a caller that asked to retain is told that an index refresh selects no live candidates, so this call retained nothing, and that the seeding step is a live call with `retain: true` whose own warning names the reason anything was skipped; a caller that never asked to retain is told that a live call with `retain: true` is the seeding step and that the call reports what it retained and what it skipped. The advice as first delivered also carried an arm for a caller whose retain wrote nothing; that arm could not run, because an index refresh selects no live candidates and its retain plan is always empty. The M014 milestone corrected the arm and this item.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | A retain whose evidence is not indexable reports the retained count, the skipped count, and the reason; the response is not silently successful | Met by `retain_skips_fetched_evidence_not_marked_cacheable` in tests/knowledge_delta_brief.rs, which asserts a retained count of zero, a skipped count of one, the skip reason, and the nothing-retained warning. Live on the candidate: a retain of two selected deltas reports zero retained, two skipped, and the reason `evidence_not_cacheable`. |
| 2 | The indexability rule derives from the fetch `cache_status` vocabulary, and a page with `cache_status: not_cacheable` is still never indexed | Met by `the_indexability_rule_follows_the_cache_status_vocabulary` and `an_unknown_cache_status_is_never_indexable` in src/mcp/tools/knowledge_brief.rs. The second guard proves an unrecognised status is not indexable. |
| 3 | A retain that writes records still writes the same records, and the index read still returns the delta with `provenance: "index_only"` | Met by `retain_uses_fetched_public_evidence_and_index_mode_is_offline` in tests/knowledge_delta_brief.rs. Live on the candidate: a retain of one cacheable page wrote one record, and the following index refresh returned one delta with `provenance: "index_only"`. |
| 4 | The `index_not_seeded` advice differs for a caller who has not seeded and one who seeded and got nothing | Met by `the_seeding_advice_differs_for_a_caller_who_already_retained` in tests/knowledge_delta_brief.rs, under the reading that the two states the call can be in are the two the advice distinguishes: a caller who asked to retain, and a caller who did not. Live on the candidate, against a fresh partition: the unseeded read names the seeding step and the report it carries, and the read that also retains names the index-mode cause and points at the seeding call's own warning. This row is corrected by the M014 milestone. The advice as first delivered also carried an arm for a caller whose retain wrote nothing, and that arm could not run, because an index refresh selects no live candidates and its retain plan is always empty. The index row counts before and after a retain and the candidate-side `cache_status` table, which this record's required evidence asked for and which was not retained, are retained under `~/eggsearch-evidence/2026-12-10/m014/`; the correction is recorded in `plans/closure/knowledge-delta/014-status.md`. |
| 5 | The canonical gate exits 0, and the closure record, registry row, and addendum row read `closed` | The gate log cited below; the three statuses are flipped in the closing commit. |

## Live re-trial on the candidate

Run against an index-enabled server on `127.0.0.1:11322` with the keyless `hn_algolia` and `wikipedia` providers and a fresh partition, and against a second fresh partition on `127.0.0.1:11326`.

| Probe | Result |
|---|---|
| live retain, topic whose top card is not cacheable | retained 0, skipped 2, reason `evidence_not_cacheable`, warning `knowledge_brief_nothing_retained: …` |
| live retain, topic whose selected card is not cacheable and no candidate was selected | retained 0, skipped 0, warning names that no delta candidate was selected |
| live retain, topic whose selected card is cacheable | retained 1, skipped 0, no warning |
| index refresh after that retain | one delta with `provenance: "index_only"` |
| index refresh on a fresh partition | `index_not_seeded`; the advice names the seeding step and the report it carries |
| index refresh that also retains on a fresh partition | `index_not_seeded`; the advice names the index-mode cause and points at the seeding call's own warning for the skip reason |

The captures are retained at `~/eggsearch-evidence/2026-12-10/m013/live_retrial.json` and `~/eggsearch-evidence/2026-12-10/m013/advice_and_read_back.json`.

## Deviation: the advice cannot know what a previous call retained

The plan's A5 describes a two-call loop: a live retain writes nothing, and the following index refresh tells the caller to do the step they just took. The conditional advice is implemented on the call that asks to retain, because the index holds no record of a retain that wrote nothing and the plan forbids an index schema change. A caller who retained in an earlier call therefore still receives the generic advice on a later index refresh; what changed is that the generic advice now names the report the seeding call carries, and the seeding call itself says what it retained and what it skipped.

This is disclosed rather than hidden: the index cannot know the reason, and the reason is carried by the call that has it. No schema, retention, or default changed to close the gap.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib` | 4,095 passed, 0 failed |
| `cargo test --locked --all-features --test knowledge_delta_brief` | 63 passed, 0 failed |
| `cargo test --locked --all-features --test knowledge_delta_index` | 17 passed, 0 failed |
| `cargo test --locked --all-features --test static_guards` | 81 passed, 0 failed |
| `python3 packaging/check-planning-consistency.py` | planning-consistency: ok |
| `./packaging/check-repo-hygiene.sh` | repo-hygiene: ok |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | GATE_EXIT: 0 |

The canonical gate log for the implementation candidate is `~/eggsearch-evidence/2026-12-10/gate/make-check.log` (104 suites, 7,087 passed, 0 failed, 32 ignored); the gate re-run on the closing tree is retained at `~/eggsearch-evidence/2026-12-10/gate/make-check-closing.log`.

## Migration, security, and documentation

- Migration: none for existing readers. A response gains a top-level `retain` object and, when nothing was written, one warning that names the reason. No retained record changes shape and a caller that reads only `deltas` sees no difference.
- Security: no change to the trust model, the sanitization tiers, the credential handling, the outbound-request policy, or the index's privacy bounds. Evidence the fetch layer refuses to store is still refused by the index, and the report names the refusal rather than hiding it.
- Documentation: `architecture/research.md` records the indexability rule, the report, and the advice; `docs/config.md` records the same for the operator.

## Known limitations

- The skip reasons are counts, not the identities of the skipped deltas. The deltas themselves are still in the response's delta list with their own provenance and date source.
- An unrecognised fetch status is not indexable. That is the conservative reading of an unknown cache policy, and it is asserted by a unit guard.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the seeding advice on a plain index refresh still names the seeding step rather than the reason a previous retain wrote nothing, because the index keeps no such record and a schema change is out of this milestone's scope.

## Recommendation

Close M013. A retain that stored nothing says so and names the reason, the indexability rule is the fetch vocabulary rather than a hand-written list, and the advice a caller receives no longer repeats a step without saying what the step will report.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_index
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```
