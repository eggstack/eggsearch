# M047 The M043 and M044 Closure Records Now Match the Delivered Tree — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/047-m043-m044-closure-record-corrections.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md` §4, row M047

Implementation: `e21b61f` on `release/v0.4.5`, base `0852e6e41e715acf110b5e230e46cbff5f56fceb` (`eggsearch 0.4.5`, `v0.4.5-130-g0852e6e`). The same commit carries M045, M046, and KD-M014; none of them reopens M043 or M044, and this milestone reopens none.

Decision authority: ADR-0022 (the nine-tool surface) is untouched. This milestone changes no production code, no advertised description, and no advertised byte; it adds one guard test, and it corrects two closure records, one roadmap row, and one retained artifact.

## Defect

The 2026-12-10 post-closure audit of `0852e6e` found six statements in the M043 and M044 closure records, and one roadmap row, that did not match the delivered tree.

1. A stale figure. The M043 record stated the server module and the new unit-test file as 1,168 and 448 lines. The second figure was never true for the delivered file: the unit-test module grew when M044's description guard was added to it in the same commit, and the delivered tree has a different count again after M045's property-description coverage.
2. A moved ceiling headroom stated as unchanged. The M044 record said the three ceilings were re-derived to the measured value plus the same small fixed headroom the previous ceilings used. The headrooms are 17 bytes for the serialized array, 17 for the summed definitions, and 18 for the search sum, where the baseline search-sum ceiling allowed 23.
3. A roadmap row closed with an exit it does not meet. The M044 addendum row's user-visible exit said the compact `security_search` description lists the accepted ecosystem values. The compact profile drops every property description, so the compact tool description names `ecosystem` as required and lists no values; the vocabulary is published in the full profile only.
4. A criterion cited against a guard that cannot establish it. The M043 record cited the re-pinned surface test as the evidence that the advertised surface is byte-identical to `083e88d`. That test pins the re-measured surface, so it cannot demonstrate identity with the baseline, and the delivered tree does differ from `083e88d` because M044 moved the surface in the same commit.
5. A mutation artifact that cannot be re-verified. The retained M043 mutation summary is a hand-written summary that quotes a panic at a line of the server module that no longer exists, because the unit-test module moved out of that file in the same commit.
6. A criterion met under an unnamed reinterpretation. The M044 record presented the first-attempt criterion as met, while the same record says the control call still fails with the ecosystem repair. The criterion holds for a caller who follows the corrected description, and the record did not say so.

## Change

1. `plans/closure/mcp-tool-surface/043-status.md`: the new-file line count is corrected and stated with the paths the guard can bind; the criterion-2 row states that M043's diff moves no advertised byte and that the tree's difference from `083e88d` is M044's; the mutation-evidence section cites the re-performed, machine-produced artifact alongside the original summary, which stays on disk.
2. `plans/closure/mcp-tool-surface/044-status.md`: the ceiling derivation states the three headrooms exactly; the criterion-1 row names the reinterpretation; the criterion-2 citation is corrected under M045.
3. `plans/subsystems/mcp-tool-surface-corrective-addendum.md`: the M044 row's user-visible exit is corrected, and a `Revised:` line records the correction and the milestone that made it. The row keeps its milestone number, class, dependencies, and `closed` status.
4. `tests/static_guards.rs`: a guard fails when a closure record states a line count for a repository file that the file does not have. It reads the records whose present-tense figures it owns, extracts the figures those records state, and compares them with the tree. The historical records state the figures that were true when their milestone closed, so the guard is scoped to the records it owns rather than to every closure record, and a correction never rewrites a shipped history.
5. `~/eggsearch-evidence/2026-12-10/m047/m043-mutation.txt`: the retained raw output of the re-performed M043 mutation.

The shipped `CHANGELOG.md` entries are unchanged: the history is append-only, and the precise headroom figures belong in the closure record, which is where a reader looks for a milestone's measurements.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | Every figure and claim in the M043 and M044 closure records matches the delivered tree or the retained evidence, item for item against the six findings | Met by `closure_records_state_the_line_counts_the_files_have` in tests/static_guards.rs, which extracts the line counts the two records state and compares them with the tree. The six corrections are the change list above. |
| 2 | The M044 addendum row's user-visible exit describes the delivered compact profile, and the amendment carries a `Revised:` line | The M044 row of `plans/subsystems/mcp-tool-surface-corrective-addendum.md` now states that the compact description names `ecosystem` as required for a `package` and that the accepted values are published in the full profile's property description, which the compact profile drops. The addendum header carries the `Revised:` line. |
| 3 | A guard fails when a closure record states a figure for a repository file that the file does not have, and the mutation is performed, observed, and reverted | Observed and reverted; see the mutation evidence below. |
| 4 | A machine-produced M043 mutation artifact is retained and cited by the M043 closure record | The raw output is retained at `~/eggsearch-evidence/2026-12-10/m047/m043-mutation.txt`, and the M043 record's mutation-evidence section cites it beside the original summary. |
| 5 | `CHANGELOG.md` is unchanged, and the precise headroom figures live in the closure record | `git diff` over the milestone names no `CHANGELOG.md` change, and the three headrooms are stated in the M044 record's deviation section. |
| 6 | The canonical gate exits 0, and the closure record, registry row, and addendum row read `closed` | The gate log cited below; the three statuses are flipped in the closing commit. |

## Mutation evidence

Two mutations were performed, observed, and reverted.

- The M043 mutation was re-performed on the delivered tree: `argument_properties` was reverted to read the advertised projected schema first, the pre-M043 path. `every_declared_argument_is_accepted_in_every_profile_and_preset` failed, naming the argument `knowledge_brief` must accept under the compact profile and the full preset, and the module reported 11 passed and 1 failed. The change was reverted and the suite is green. The raw output is retained at `~/eggsearch-evidence/2026-12-10/m047/m043-mutation.txt`; the original hand-written summary stays on disk as the record of the first observation.
- The figure guard's own mutation: a stated line count in the M043 record was changed by one line, the guard failed with the record, the file, the stated count, and the count the file has, and the figure was restored. The raw output is retained at `~/eggsearch-evidence/2026-12-10/m047/figure-mutation.txt`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test static_guards` | 83 passed, 0 failed |
| `python3 packaging/check-planning-consistency.py` | planning-consistency: ok |
| `./packaging/check-repo-hygiene.sh` | repo-hygiene: ok |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | GATE_EXIT: 0 |

The canonical gate log for the implementation candidate is retained at `~/eggsearch-evidence/2026-12-10/gate/make-check.log`; the gate re-run on the closing tree is retained at `~/eggsearch-evidence/2026-12-10/gate/make-check-closing.log`.

## Migration, security, and documentation

- Migration: none. No code, no wire, no advertised byte, and no response shape changes.
- Security: no change to the trust model, the sanitization tiers, the credential handling, or the outbound-request policy. The guard reads two documents and the tree.
- Documentation: the M043 and M044 closure records, the M044 roadmap row, and the addendum header carry the corrections.

## Known limitations

- The guard is scoped to the closure records whose present-tense figures it owns. A historical record states the figures that were true when its milestone closed, and rewriting that history would be worse than the drift the milestone corrects.
- The guard recognises a stated figure by the shape of the sentence that carries it: a backticked repository path, a verb, a number, and the word `lines`. A record that states a figure in another shape is outside the guard.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the guard reads the file's line count through the same counting the record's author would use, so a file whose last line has no trailing newline is counted the same way by both. That is the intended agreement, not a defect.

## Recommendation

Close M047. The two records state what the tree holds, the roadmap row states what the compact profile delivers, the M043 mutation evidence is machine-produced and re-verifiable, and a guard fails when a record drifts from the tree again.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```
