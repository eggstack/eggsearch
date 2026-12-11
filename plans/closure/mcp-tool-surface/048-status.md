# M048 The Headroom Sentence and the Description Count Now Match the Delivered Tree — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/048-document-headroom-and-record-description-counts.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md` §4, row M048

Implementation: `6e9380f` on `release/v0.4.5`, base `28d57441e3327e2b8e18acfd82a9f503dc12f309` (`eggsearch 0.4.5`, `v0.4.5-133-g28d5744`). The same commit carries M049 and KD-M015; none of them reopens this milestone, and this milestone reopens none.

Decision authority: ADR-0022 (the nine-tool surface) and ADR-0006 (keyless metasearch) are untouched. This milestone changes no production code, no advertised description, no advertised byte, and no ceiling. Two sentences are corrected, two guards are added, and the closure records that the guards read are left as the guards read them.

## Defect

Two sentences did not match the delivered tree.

1. `docs/tool-matrix.md:178` described the M044 corrective as re-deriving the three ceilings to the measured value plus "the same small headroom the previous ceilings used". The delivered headrooms are 17 bytes for the serialized array, 17 for the summed definitions, and 18 for the search-schema sum; the baseline ceilings at `083e88d` allowed 17, 17, and 23. The sentence was false for the search sum, and it was the sentence an operator read when asking how much room a ceiling left. `architecture/mcp.md:498` already stated the figure exactly, and `architecture/mcp.md:502` asks the tool matrix to stay aligned with that source, so the document contradicted the source it points at.
2. `plans/closure/mcp-tool-surface/044-status.md:15` stated "Six advertised descriptions and two prose statements". Its own defect table carries seven rows — five descriptions and two prose statements — and commit `5c96229` changed five distinct descriptions. The M043 record's corrected row and the registry both said five, so two records described one movement two ways. The slip came from `plans/implementation/mcp-tool-surface/044-advertised-description-contract-truth.md:129`, which counted the six A1-A6 findings where it meant descriptions.

## Change

1. `docs/tool-matrix.md`: the M044 paragraph now states 17 bytes of headroom for the serialized array, 17 bytes for the summed definitions, and 18 bytes for the search-schema sum, keeps every measured figure it carried, and keeps the sentence that the compact ceiling did not move.
2. `plans/closure/mcp-tool-surface/044-status.md`: the defect summary now counts five advertised descriptions and two prose statements, and a correction note beside it names the plan line the slip came from and this record as where the correction is kept. The record keeps its `closed` status, its implementation commit, and its baseline.
3. `tests/static_guards.rs`: `no_document_repeats_the_pre_correction_headroom_sentence` walks every Markdown file under `docs/` and `architecture/`, skipping symlinks, and fails on the pre-correction sentence. `CHANGELOG.md` lives at the repository root, outside that walk, which is how the append-only entry stays legal.
4. `tests/static_guards.rs`: `closure_records_count_the_descriptions_their_defect_tables_list` reads the two records it owns, `043-status.md` and `044-status.md`. It parses the count each defect summary states before "advertised descriptions" and before "prose statements", in digits or in a number word; it counts the data rows of the first Markdown table in that record's `## Defect` section; and it requires the two counts to sum to the row count. It also requires both records to state the same description count for the one movement they describe.
5. `docs/test-inventory.md` and `architecture/testing.md`: the `static_guards` suite count moves to 86 and the coverage wording names both guards.
6. Both plan files in this series carried a typographical corruption at registration: the two-character sequence `@@` stood where an apostrophe belongs, 28 times across `048-document-headroom-and-record-description-counts.md` (12) and `049-property-rule-skip-and-inventory-caller-truth.md` (16). The closing commit repairs those characters and changes no other character in either file. The repair is disclosed here and in `plans/closure/mcp-tool-surface/049-status.md` rather than made silently: a comparison of the pre-repair text with `@@` read as an apostrophe and the one status word changed against the repaired file is empty, and `git diff` on the two files shows only the substitutions. No claim, figure, order, or scope changed.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | The document states the three headrooms exactly, and a guard fails when the pre-correction sentence is restored to any file under `docs/` or `architecture/`; the mutation is performed, observed, and reverted | Met by `no_document_repeats_the_pre_correction_headroom_sentence` in tests/static_guards.rs, which failed on the restored sentence and passes on the tree; `docs/tool-matrix.md:178` states 17, 17, and 18 bytes beside the measured figures. The mutation is recorded below. |
| 2 | The record's summary matches its table and the M043 row, and a guard fails when a stated count drifts from the table; the mutation is performed, observed, and reverted | Met by `closure_records_count_the_descriptions_their_defect_tables_list` in tests/static_guards.rs, which failed on a changed description count and on the summary/table disagreement; `plans/closure/mcp-tool-surface/044-status.md:15` states five descriptions and two prose statements over a seven-row table. The mutation is recorded below. |
| 3 | The advertised surface is byte-identical to the baseline: 36,498, 36,488, and 21,771 bytes, and both fingerprints | No constant moved. `tests/support/advertised_surface.rs` still declares the serialized array at 36,498 bytes, the summed definitions at 36,488, and the compact full-preset array at 21,771, and this milestone edits no file that computes or pins them. |
| 4 | `CHANGELOG.md` is unchanged | `git show --stat 6e9380f` names no `CHANGELOG.md`, and the document guard's walk begins under `docs/` and `architecture/`, so the root changelog is outside it. |
| 5 | The canonical gate exits 0, and the closure record, registry row, and addendum row read `closed` | The closing gate log cited below carries `GATE_EXIT: 0`; the three statuses are flipped in the closing commit. |

## Mutation evidence

Two mutations were performed on the delivered tree, observed, and reverted.

- The pre-correction headroom sentence was restored to `docs/tool-matrix.md`. `no_document_repeats_the_pre_correction_headroom_sentence` failed with "an operator or architecture document must state the three headrooms the ceilings leave: docs/tool-matrix.md repeats the pre-correction headroom sentence". The corrected wording was restored and the suite is green. The raw output is retained at `~/eggsearch-evidence/2026-12-11/m048/guard-mutation-headroom.txt`.
- The M044 record's summary was changed from five advertised descriptions to six. `closure_records_count_the_descriptions_their_defect_tables_list` failed with both messages it can produce: "plans/closure/mcp-tool-surface/044-status.md counts 6 advertised descriptions and 2 prose statements, but its defect table lists 7 rows" and "plans/closure/mcp-tool-surface/044-status.md states 6 advertised descriptions where the movement changed 5". The count was restored and the suite is green. The raw output is retained at `~/eggsearch-evidence/2026-12-11/m048/guard-mutation-count.txt`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test static_guards` | 86 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 33 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_tool_contract` | 33 passed, 0 failed |
| `python3 packaging/check-planning-consistency.py` | planning-consistency: ok |
| `./packaging/check-repo-hygiene.sh` | repo-hygiene: ok |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | GATE_EXIT: 0 |

The canonical gate on the implementation tree is retained at `~/eggsearch-evidence/2026-12-11/gate/make-check-implementation.log`: 104 test-binary invocations reported `test result: ok`, none reported `FAILED`, and the log carries no `GATE_EXIT:` line because `make check` prints none. The gate re-run on the closing tree is retained at `~/eggsearch-evidence/2026-12-11/gate/make-check-closing.log` and carries `GATE_EXIT: 0`.

## Migration, security, and documentation

- Migration: none. No code, wire, advertised byte, response shape, or ceiling changes; the guards read documents and the tree.
- Security: no change to the trust model, the sanitization tiers, the credential handling, or the outbound-request policy.
- Documentation: the tool matrix states the three headrooms, the M044 record counts what its table lists, and the suite documentation names both guards.

## Known limitations

- The document guard matches the pre-correction sentence exactly. A paraphrase that restates the same false claim in other words is outside it; the figure itself stays sourced from `architecture/mcp.md`, which the tool matrix points at.
- The count guard recognises a count by the phrase "advertised descriptions" in a defect summary. A record that counts descriptions in another phrase is outside the guard, and its set is the two records that describe the one M044 movement.
- The number-word table covers zero through ten; a count above ten must be written in digits, which the guard also accepts.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the count guard reads the first table in a record's `## Defect` section. A record that placed a second, unrelated table above its defect table would be counted against that table; the two records it owns carry no such table.

## Recommendation

Close M048. The document states the three headrooms the ceilings leave, the two records count the same five descriptions, and a guard fails when either sentence drifts back.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```
