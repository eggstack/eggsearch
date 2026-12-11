# M048 — The Headroom Sentence and the Description Count Still Contradict the Delivered Tree

Status: ready
Date: 2026-12-11
Owner: the operator-facing surface description and the M044 closure record
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `28d57441e3327e2b8e18acfd82a9f503dc12f309` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-133-g28d5744`), clean working tree
Predecessor (closed, not reopened): M042 (the advertised-surface pin sites), M044 (the advertised description truth), M047 (the M043 and M044 closure-record corrections). This plan corrects what M047 left behind; it does not reopen M044 or M047.
Registered by: the 2026-12-11 post-closure review of `e21b61f` and `28d5744` (M045, M046, M047, KD-M014); evidence `~/eggsearch-evidence/2026-12-11/review/post-closure-review-m045-m046-m047-m014.md`, findings 1 and 2.

Why `ready`: both defects are sentences, each is checkable against the tree and against the record@@s own table, and the correction follows the M022/M047 precedent with the correction recorded. No production code, no behaviour, and no product decision are outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M048.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: the advertised contract is the product interface, and the documents that describe its measurements are part of the delivered evidence a maintainer acts on.
- `plans/001-terminology-and-domain-model.md` §1: one contract, one source of truth.
- `plans/003-planning-process.md` §2.5, §7: a closure record must state what the delivered tree shows, and corrective work is a new plan rather than an amendment.

## Applicable ADRs

- ADR-0022 (Nine-Tool Surface After Repository-Read Consolidation): the tool set and the advertised surface are fixed; this plan moves no tool and no advertised byte.
- ADR-0006 (Keyless Metasearch and Deterministic Retrieval with Optional Extraction): the ceilings bound the advertised request interface, so their measurements are part of the interface@@s documentation.

## Primary class

Polish. The delivered behaviour and the advertised contract are correct; what is wrong is what one document and one record say about the measurements M047 corrected.

## Current implementation evidence at `28d5744`

### A1 — the operator document repeats the sentence M047 proved false

`docs/tool-matrix.md:178` describes the M044 corrective: "The three ratchets the truthful text outgrew were re-derived to the measured value plus the same small headroom the previous ceilings used; the compact ceiling did not move." The delivered headrooms are 17 bytes for the serialized array (`36_515` against `36_498`), 17 for the summed definitions (`36_505` against `36_488`), and 18 for the search-schema sum (`14_499` against the 14,481 measured at runtime). The baseline ceilings at `083e88d` allowed 17, 17, and 23, so the three headrooms are not the same and the sentence is false for the search sum.

`architecture/mcp.md:498` states the same movement exactly, and `architecture/mcp.md:502` directs that `docs/tool-matrix.md` keep its prose aligned with the shared figure source. M047 corrected the same sentence in `plans/closure/mcp-tool-surface/044-status.md` and did not correct this one, so the document and the record now describe one movement two ways and the document is the wrong one.

### A2 — the M044 record counts one item more than its own table lists

`plans/closure/mcp-tool-surface/044-status.md:15` states "Six advertised descriptions and two prose statements misstated the request contract". The defect table beneath it (rows 19-25) lists seven items: five advertised descriptions (`security_search`, `ecosystem`, `provider_status`, `cutoff_override`, `model_id`) and two prose statements (`src/lib.rs` inventory, `src/mcp/advertisement.rs` comment). Six plus two is eight where the table has seven.

The tree supports five. Commit `5c96229` changed five distinct descriptions and seven description strings, counting the full and compact tool descriptions separately: `src/mcp/tool_contract.rs:212` and `:305` for the full `provider_status` and `security_search` descriptions, the compact pair at `src/mcp/server.rs:422` and `:425`, and the three property descriptions set through `src/mcp/server.rs:478` and `:486` and described in `src/mcp/tools/knowledge_brief.rs`. M047@@s corrected row in `plans/closure/mcp-tool-surface/043-status.md:45` and the registry row for M044 both state five, so the two records now disagree about one movement.

The slip is inherited from the A1-A6 defect list, whose six findings include one prose item: `plans/implementation/mcp-tool-surface/044-advertised-description-contract-truth.md:129` says "the six descriptions and the two prose statements in A1-A6", counting findings where it means descriptions.

## Objective

1. `docs/tool-matrix.md` states the three headrooms exactly as the constants compute them and as `architecture/mcp.md` already states them.
2. The M044 record@@s defect summary counts what its own table lists, and the M043 and M044 records state the same number for the same movement.
3. A guard fails when a document under `docs/` or `architecture/` repeats the pre-correction headroom sentence, and a guard fails when a closure record@@s defect summary and its defect table disagree.

## Non-goals

- Do not change any production code, test expectation, advertised description, advertised byte, or response shape.
- Do not change the ceilings, the measured figures, or the shared constants in `tests/support/advertised_surface.rs`.
- Do not rewrite `CHANGELOG.md`: its entries are append-only history and the shipped sentence stays as written.
- Do not rewrite the M044 plan@@s registered defect analysis. A plan records the defect as registered and a reader checks a milestone@@s measurements in its closure record, which is why M047 corrected the record rather than the plan; this plan names the plan@@s line as the origin of the slip and corrects the record.
- Do not reopen M044 or M047.

## Options considered

- **Correct the document and the record in place, with the correction recorded (chosen).** Both are sentences a reader checks, each correction is one line, and the M022/M047 precedent records the amendment in the milestone that makes it.
- **Correct only the record (rejected).** The operator document is what a maintainer reads when asking how much headroom a ceiling leaves, and it would keep a claim the corrected record no longer makes.
- **Rewrite the M044 plan and the shipped `CHANGELOG.md` entry as well (rejected).** Both are history: the plan registers the analysis as it was accepted and the changelog is append-only, so the record and the document carry the corrected figures.

## Invariants that cannot regress

- The advertised surface stays byte-identical to `28d5744`: the serialized array 36,498 bytes, the summed definitions 36,488, the compact array 21,771, and both fingerprints.
- The ceilings stay 36,515, 36,505, and 14,499 bytes, and the headrooms stay 17, 17, and 18.
- `CHANGELOG.md` is unchanged.
- The M043 and M044 records keep their `closed` status, their implementation commit, and their baseline.
- `make check` stays green.

## Expected production changes

- `docs/tool-matrix.md`: the M044 paragraph states the three headrooms exactly.
- `plans/closure/mcp-tool-surface/044-status.md`: the defect summary states five descriptions and two prose statements, matching its own table and the M043 row, with the correction noted.
- `tests/static_guards.rs`: the two guards below.
- `docs/test-inventory.md` and `architecture/testing.md`: the `static_guards` count and the guard coverage wording.

## Migration and compatibility

No wire change, no advertised change, and no behaviour change. The measured surface, the ceilings, and every response are exactly as they are; two sentences change and two guards are added.

## Ordered work packages

1. **WP1 — Correct the document.** Rewrite the M044 paragraph in `docs/tool-matrix.md` so the three headrooms are stated as 17 bytes, 17 bytes, and 18 bytes, keeping the measured figures and the compact headroom unchanged.
2. **WP2 — Correct the record.** Fix the M044 record@@s defect summary to five descriptions and two prose statements, and record the correction and the plan line it came from.
3. **WP3 — Guard the sentence.** Add a guard in `tests/static_guards.rs` that fails when any file under `docs/` or `architecture/` contains the pre-correction sentence. The changelog lives at the repository root and is outside that walk, which is how the append-only entry stays legal.
4. **WP4 — Guard the count.** Add a guard in `tests/static_guards.rs` that, for each closure record in the set it owns that carries both a defect summary and a defect table, asserts that the stated description count plus the stated prose count equals the rows of that table, and that the two records state the same description count for the same movement. The set is `043` and `044`, matching the M047 figure guard@@s scope.
5. **WP5 — Mutation evidence.** Restore the headroom sentence in the document and observe WP3 fail; change a stated count by one and observe WP4 fail; revert both and retain the raw output.
6. **WP6 — Verify and record.** Re-measure the suite counts, run the focused suites and the canonical gate, write `plans/closure/mcp-tool-surface/048-status.md`, and update the registry and addendum rows.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Static guards and docs to update

- `tests/static_guards.rs` owns both guards.
- `docs/tool-matrix.md` owns the sentence a maintainer reads.
- `plans/closure/mcp-tool-surface/044-status.md` owns the corrected summary.
- `docs/test-inventory.md` and `architecture/testing.md` own the suite count and the guard description.

## Acceptance criteria

1. `docs/tool-matrix.md` states the three headrooms exactly, and a guard fails when the pre-correction sentence is restored to any file under `docs/` or `architecture/`; the mutation is performed, observed, and reverted.
2. The M044 record@@s defect summary matches its table and the M043@@s corrected row, and a guard fails when a stated count drifts from the table; the mutation is performed, observed, and reverted.
3. The advertised surface is byte-identical to `28d5744`: 36,498, 36,488, and 21,771 bytes, and both fingerprints.
4. `CHANGELOG.md` is unchanged.
5. `make check` exits 0, and the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If correcting the document would require changing a measured figure or a ceiling, stop and record it; the figures are not in dispute.
- If the two records cannot agree because the tree supports a different count, stop and state the measured count rather than the convenient one.
- Do not move the advertised bytes or the shared constants to satisfy a sentence.

## Required closure evidence

- The two guard failure messages under the deliberate mutations, and the reverted state.
- The measured surface figures, showing no movement from `28d5744`.
- The focused suite results and the `make check` log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/2026-12-11/m048/`.
- `plans/closure/mcp-tool-surface/048-status.md`, plus the registry and addendum updates.