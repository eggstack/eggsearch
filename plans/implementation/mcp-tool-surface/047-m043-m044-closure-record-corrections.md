# M047 — The M043 and M044 Closure Records State More Than the Delivered Tree Shows

Status: closed
Date: 2026-12-10
Owner: the closure records of M043 and M044
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `0852e6e41e715acf110b5e230e46cbff5f56fceb` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-130-g0852e6e`), clean working tree
Predecessor (closed, not reopened): M042 (the advertised-surface pin sites), M043 (the accepted-argument set), M044 (the advertised description truth). This plan corrects what those two closure records say about their own delivered work; it does not reopen them.
Registered by: the 2026-12-10 post-closure audit of `0852e6e` (M043, M044, and KD-M013); evidence `~/eggsearch-evidence/2026-12-10/audit/post-closure-audit-m043-m044-m013.md`, findings 5, 6, 7, 8, 9, and 10.

Why `ready`: every item is a statement in a document that is already written, each is checkable against the tree or the retained evidence, and the corrections are the M022 precedent (records corrected in place, with the correction recorded). No production code changes and no product decision are outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M047.

## Long-term requirements

- `plans/003-planning-process.md` §2.5: a closure record determines whether a milestone is actually complete, and every cited observation must be retained and verifiable.
- `plans/003-planning-process.md` §7: corrective work is a new plan rather than a silent amendment to a closed record.
- `plans/001-terminology-and-domain-model.md` §1: one contract, one source of truth.

## Applicable ADRs

- ADR-0022 (Nine-Tool Surface After Repository-Read Consolidation): the tool set is fixed; this plan changes no tool and no advertised byte.

## Primary class

Polish. The delivered behaviour is correct; what is wrong is what the records claim about it.

## Current implementation evidence at `0852e6e`

### A1 — a stale figure in the M043 closure

`plans/closure/mcp-tool-surface/043-status.md` § Change, item 3, states "The server module is 1,168 lines and the new file is 448." The first figure is right; the second is not. `src/mcp/server/tests.rs` is 555 lines. The file grew when M044's description guard was added to it in the same commit, after the sentence was written.

### A2 — a ceiling headroom stated as unchanged when one of the three moved

`plans/closure/mcp-tool-surface/044-status.md` § Deviation and the `CHANGELOG.md` entry say the three ceilings were re-derived to "the measured value plus the same small fixed headroom the previous ceilings used", and give 14,499 bytes for the search-schema sum. The previous headroom for that ceiling was 23 bytes (14,380 against 14,357) and the new one is 18 (14,499 against 14,481); the two full-profile ceilings kept 17 bytes each (36,515 against 36,498, and 36,505 against 36,488). `architecture/mcp.md` states the three headrooms exactly, so the closure record is the imprecise document.

`CHANGELOG.md` entries are append-only history, so the shipped entry stays as written; the precise figures belong in the closure record, which is where a reader looks for a milestone's measurements.

### A3 — the M044 addendum row is closed with an exit it does not meet

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` § 4, row M044, reads `closed` and its user-visible exit reads "The compact `security_search` description names `ecosystem` as required and lists its accepted values". The delivered compact description names `ecosystem` as required and lists no values: the compact profile removes every property description (`compact_schema_value`, `src/mcp/server.rs:651`), so the ecosystem vocabulary is published in the full profile only. The M044 closure discloses that as a Low limitation, but the row's own exit text was never met and the row now reads closed.

### A4 — a criterion cited against a guard that cannot establish it

`plans/closure/mcp-tool-surface/043-status.md` § Requirement-to-evidence mapping, row 2, cites `full_preset_advertisement_is_byte_identical_to_the_pinned_surface` as the evidence that the advertised surface is byte-identical to `083e88d`. That test pins the re-measured surface, so it cannot demonstrate identity with the baseline. M043's own diff moves no advertised byte; the delivered tree differs from `083e88d` because M044 moved the surface by +204 bytes in the same commit, which the same record states a row earlier. The criterion is met for M043's diff and not for the delivered tree, and the record currently reads as though it were met for the tree.

### A5 — the retained mutation artifact is a summary with a stale pointer

`~/eggsearch-evidence/2026-12-10/m043/guard-mutation.txt` is a hand-written summary, not a transcript: it quotes a panic at `src/mcp/server.rs:1500:25` and "8 passed; 1 failed". The test module now lives in `src/mcp/server/tests.rs` and `src/mcp/server.rs` is 1,168 lines, so that line no longer exists and the artifact cannot be re-verified against the delivered tree. The claim it records is corroborated by the M043 plan's baseline table and by the live control case in `m043/live_retrial.json`, where an undeclared argument is refused under both profiles.

### A6 — a criterion met under a reinterpretation that the record does not name

`plans/closure/mcp-tool-surface/044-status.md` § Requirement-to-evidence mapping, row 1, presents acceptance criterion 1 — "The A1 and A3 calls succeed on the first attempt, with no repair round trip" — as met. The A1 call, `security_search` with a package and no ecosystem, still fails with the ecosystem repair, and the same record says so two lines later. The M044 non-goals forbid behaviour changes, so that call cannot succeed; the criterion is met under the reading that a caller who follows the corrected description succeeds on the first attempt. The record should say so.

## Objective

1. Every figure, citation, and claim in the M043 and M044 closure records matches the delivered tree or the retained evidence.
2. The M044 addendum row's user-visible exit describes what was delivered, and the amendment is recorded in the roadmap.
3. The M043 mutation evidence is retained as a machine-produced artifact that can be re-verified against the tree it claims to describe.

## Non-goals

- Do not change any production code, test, advertised description, or advertised byte.
- Do not reopen M043 or M044, and do not restate or rewrite the shipped `CHANGELOG.md` entries.
- Do not delete the existing M043 mutation summary; the correction is additive and the original stays as the record of the first observation.

## Options considered

- **Correct the records in place under the M022 precedent (chosen).** The records are the artifact a reader checks; the correction is a sentence, and the amendment is recorded in the roadmap and in this milestone's closure record.
- **Leave the records and note the corrections in this plan only (rejected).** A reader of the closure record would still read the inaccurate statements.
- **Reopen M043 and M044 and re-close them (rejected).** Nothing about the delivered behaviour is wrong; a reopen would imply the milestones were not done.

## Invariants that cannot regress

- The M043 and M044 closure records keep their `closed` status and their implementation commit reference.
- The `CHANGELOG.md` history is unchanged.
- The retained M043 mutation summary stays on disk and stays cited.
- The M044 addendum row keeps its milestone number, class, dependencies, and `closed` status; only its exit wording and its revision note change.

## Expected production changes

- `plans/closure/mcp-tool-surface/043-status.md`: the new-file line count is corrected; the criterion-2 evidence row states that M043's diff moves no advertised byte and that the tree's difference from `083e88d` is M044's; the mutation-evidence section cites the re-performed, machine-produced artifact alongside the original summary.
- `plans/closure/mcp-tool-surface/044-status.md`: the ceiling derivation states the three headrooms exactly (17, 17, and 18 bytes); the criterion-1 row names the reinterpretation; the criterion-2 evidence citation is corrected under M045.
- `plans/subsystems/mcp-tool-surface-corrective-addendum.md`: the M044 row's user-visible exit is corrected, and a `Revised:` line records the correction and the milestone that made it.
- `~/eggsearch-evidence/2026-12-10/m047/`: the retained raw output of the re-performed M043 mutation.

## Migration and compatibility

No code, no wire, and no advertised change. This milestone changes documents and one retained artifact.

## Ordered work packages

1. **WP1 — Re-perform the M043 mutation.** Temporarily revert `argument_properties` to the advertised-schema path, run the M043 guard, capture the raw cargo output, revert the change, and retain the output under `~/eggsearch-evidence/2026-12-10/m047/`.
2. **WP2 — Correct the M043 record.** Fix the line count, restate the criterion-2 evidence, and point the mutation-evidence section at the retained raw output.
3. **WP3 — Correct the M044 record.** State the three ceiling headrooms exactly and name the criterion-1 reinterpretation.
4. **WP4 — Correct the M044 addendum row.** Amend the user-visible exit and add the `Revised:` line.
5. **WP5 — Guard the class.** Add a guard that fails when a closure record states a figure for a repository file that the file does not have, and prove it by mutating the figure. A closure record that can drift from the tree is the defect this milestone corrects.
6. **WP6 — Verify and record.** Run the planning consistency check and the canonical gate, write `plans/closure/mcp-tool-surface/047-status.md`, and update the registry and addendum rows.

## Focused and broad verification

```bash
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Static guards and docs to update

- `packaging/check-planning-consistency.py` owns the registry and addendum status parity, and must stay green after the corrections.
- `plans/closure/mcp-tool-surface/043-status.md` and `plans/closure/mcp-tool-surface/044-status.md` own the corrected statements.
- `plans/subsystems/mcp-tool-surface-corrective-addendum.md` owns the roadmap row.

## Acceptance criteria

1. Every figure and claim in the M043 and M044 closure records matches the delivered tree or the retained evidence, item for item against A1, A2, A4, A5, and A6.
2. The M044 addendum row's user-visible exit describes the delivered compact profile, and the amendment carries a `Revised:` line.
3. A guard fails when a closure record states a figure for a repository file that the file does not have, and the mutation is performed, observed, and reverted.
4. A machine-produced M043 mutation artifact is retained under `~/eggsearch-evidence/2026-12-10/m047/` and cited by the M043 closure record.
5. `CHANGELOG.md` is unchanged, and the precise headroom figures live in the closure record.
6. `make check` exits 0, and the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If a corrected statement cannot be supported by the tree or by retained evidence, stop and record the item as unverified rather than asserting it.
- Do not rewrite a shipped `CHANGELOG.md` entry.
- Do not reopen M043 or M044 to correct their records.

## Required closure evidence

- The retained raw mutation output and the reverted state.
- The planning-consistency and hygiene results.
- The `make check` log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/2026-12-10/m047/`.
- `plans/closure/mcp-tool-surface/047-status.md`, plus the registry and addendum updates.