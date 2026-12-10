# M042 — The Advertised Surface Is Pinned in Three Independent Places, and Every Surface Move Re-Pins All Three by Hand

Status: closed
Date: 2026-12-09
Owner: the pinned figures of the advertised MCP surface, and the process that moves them
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `1fc478462523793d57a926155d0b7861069eb64f` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-125-g1fc4784`), clean working tree
Predecessor (closed, not reopened): M011 (the first byte pins and the description budget), M013 (schema descriptions), M033 (advertised output-schema fidelity), M036 (advertised-property coverage), and M041 (the M037–M041 surface move, which had to re-pin all three sites below). This plan corrects the process gap those milestones left; it does not reopen them.
Registered by: the 2026-12-09 post-closure review of the M037–M041 tree, read against the retained canonical gate log `~/eggsearch-evidence/2026-12-09/gate/make-check-committed.log` and the two earlier attempts that failed on stale pins (`make-check-attempt2-stale-surface-pins.log`).

Why `ready`: the defect is one truth duplicated across three test files, the fix is a shared constant source plus a guard that names every affected site, and the measurement that proves the drift is already taken and retained. No product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M042.

## Long-term requirements

- `plans/000-long-term-specification.md` ``2, 7: the advertised contract is the product interface, and the checks that hold it in place are part of that contract rather than incidental scaffolding.
- `plans/001-terminology-and-domain-model.md` ``1, 3: one contract, one source of truth.
- `plans/003-planning-process.md` ``2.5, 7: retained observations are cited, and corrective work is a new plan rather than an amendment.

## Applicable ADRs

- ADR-0022 (Nine-Tool Surface After Repository-Read Consolidation): the tool count and names are fixed. This plan moves no byte of the advertisement.
- ADR-0016 (Unified Fetch Discovery and Legacy Alias Compatibility): the alias surface is unaffected.
- ADR-0006 (Keyless Metasearch and Deterministic Retrieval with Optional Extraction): the request knobs are the retrieval interface, so their advertised size is a measured budget with a named ceiling.

## Primary class

Polish on the correctness boundary of the advertised contract. The advertisement does not move; only the checks that pin it change.

## Current implementation evidence at `1fc4784`

### A1 — the same surface is pinned three times, in three different representations

| Site | File and line | What it pins | Representation |
|---|---|---|---|
| 1 | `tests/mcp_schema_slimming.rs:643` | `assert_eq!(full_bytes, 36_294, "tools/list byte count changed")` | absolute byte count of the serialized `tools/list` array |
| 1 | `tests/mcp_schema_slimming.rs:645` | SHA-256 `5ad362f329dfe04de315bfb7377c9019fd33ed3904a265f949423f1f74588801` | content digest of the same array |
| 2 | `tests/mcp_tool_contract.rs:725` | fingerprint `301a60a24579e937` | 16-hex content fingerprint of the same advertisement |
| 3 | `tests/tool_surface_live.rs:107` | `Some(-41_795)` | byte delta of the same surface against the M029 baseline |

Each site also carries neighbouring budgets: `tests/mcp_schema_slimming.rs:649` (`full_bytes <= 36_311`), `:653` (`compact_bytes < 22_114`), `:672` (`search_total <= 14_380`), `:685` (`total <= 36_301`), and `tests/mcp_tool_contract.rs:738` (`f32e9623e23dd93d`) with `:743` (`21_734` compact bytes).

The three sites are not three views of one number. `tests/mcp_schema_slimming.rs:685` and `tests/tool_surface_live.rs:107` measure the *sum of the per-tool definition objects* (`36_284`), while `tests/mcp_schema_slimming.rs:643` and `tests/mcp_tool_contract.rs:731` measure the *serialized array* (`36_294`). The ten-byte difference is the array framing. A reader who assumes one number is wrong about the other by ten bytes, and the failure messages do not say which measurement a figure is.

### A2 — the drift is observed, not hypothetical

The M037–M041 surface move was five bytes. It required re-pinning three independent sites: `36_299` to `36_294` with a new SHA at `tests/mcp_schema_slimming.rs:643`, a new fingerprint at `tests/mcp_tool_contract.rs:725`, and `-41_790` to `-41_795` with `-10_447` to `-10_449` at `tests/tool_surface_live.rs:107` and `:112`. The retained gate log `~/eggsearch-evidence/2026-12-09/gate/make-check-attempt2-stale-surface-pins.log` records the first attempt failing on a stale site, and the M041 closure record records a fourth correction: the ceiling *message* at `tests/mcp_schema_slimming.rs:685` still named the pre-change surface while the ceiling *value* was unchanged, so the site was simultaneously wrong and right.

Two failure shapes follow from the duplication. A site that was re-pinned partially fails with a message that names only itself (`"tools/list byte count changed"`), so the remaining sites are found by running the gate again rather than by reading the failure. A site whose message was not re-pinned passes with a stale claim in its text, which is worse: the guard is green and the record is wrong.

### A3 — the delta pin has no non-live equivalent

`tests/tool_surface_live.rs` reads as a live-evaluation file, but the delta assertions live in `tool_surface_live_report_contract` (`:89`), which runs in the default lane; only `tool_surface_live_model_comparison` (`:119`) is `#[ignore]`d. That is correct as it stands. The gap is that the delta is expressed against `BASELINE_TOTAL_BYTES = 78079` (`:30`), a constant that encodes the M029 measurement, so the delta can only be re-derived by recomputing the M029 baseline by hand. Nothing in the repository states the relationship between `78_079`, `36_284`, `36_294` and the four budgets.

## Objective

1. One authoritative source in the repository for the advertised-surface figures, read by all three pin sites, so that a surface move re-pins one place instead of three.
2. A stated relationship between the two byte representations (`36_284` summed, `36_294` serialized) and between the absolute figures and the M029 delta, so that a re-pin is derived rather than transcribed.
3. A guard that fails when any site is stale, and that names every other site that must move with it.
4. A written movement procedure for the advertised surface, so that the next move is one step rather than a discovery.

## Non-goals

- Do not change the advertised surface. The bytes, the SHA-256, both fingerprints, the compact bytes, the search-schema budget, and the M029 delta all stay exactly as they are at `1fc4784`.
- Do not add, remove, rename, or re-describe a tool, property, argument, alias, or default.
- Do not raise or lower any ceiling, and do not relax an assertion into a weaker one.
- Do not make the guards ignore the surface.
- Do not reopen M011, M013, M033, M036, or M041.

## Options considered

- **A shared constant source read by all three sites (chosen).** One module or one `include!`-style constant block holds the measured figures; each site asserts against it. A surface move edits one block. The sites keep their independent assertions, so the guards still fail independently, but they now fail against the same truth.
- **Derive the delta from the absolute figure (chosen, combined).** The M029 delta is computed from the shared absolute figure and the shared baseline constant, so it cannot disagree with the absolute pin. The measured `-41_795` and `-10_449` stay the expected values.
- **A re-pin script that rewrites all three files (rejected as the primary mechanism).** A script that silently rewrites pins removes the review step that makes a pin meaningful. A helper that *prints* the new values and the affected sites is acceptable as an addition, not as the source of truth.
- **Renaming the sites to clarify which measures what (rejected alone).** Naming is a documentation nicety; the defect is duplicated truth, and a rename does not remove a duplicate.
- **One site only, deleting the others (rejected).** The three sites exist because three different milestones each wanted a different guarantee (a byte ceiling, a fingerprint contract, and a reduction baseline). Collapsing them would remove coverage that the guard names claim.

## Invariants that cannot regress

- `tools/list` still advertises exactly nine tools and is byte-identical to the `1fc4784` surface: `36_294` serialized, `36_284` summed, SHA-256 `5ad362f3…`, full+full fingerprint `301a60a24579e937`, full+compact fingerprint `f32e9623e23dd93d`, compact `21_734` bytes.
- Every existing ceiling keeps its current value and its current meaning: `36_311`, `22_114`, `14_380`, `36_301`.
- The M029 delta stays `-41_795` bytes and `-10_449` estimated tokens.
- No tool, property, argument, alias, default, or `WarningCode` is added, removed, or renamed.
- Each of the three sites keeps asserting; none is deleted, skipped, or weakened.

## Expected production changes

None in `src/`. The advertised surface does not move.

- `tests/`: one shared constant source for the measured figures, reachable from `tests/mcp_schema_slimming.rs`, `tests/mcp_tool_contract.rs`, and `tests/tool_surface_live.rs` without adding a dependency.
- `tests/`: the delta assertions derived from the shared absolute figure and the shared baseline constant.
- `tests/`: a guard that compares the three sites' effective expectations and fails with a message naming every site that must move.
- `architecture/mcp.md` and, if it already carries the surface contract, `docs/tool-matrix.md`: the movement procedure and the list of affected sites.

## Migration and compatibility

Test-only. No client-visible change, no behaviour change, no advertised-byte change. The repository gains one source of truth and one procedure.

## Ordered work packages

1. **WP1 — Inventory.** Enumerate every place in the repository that states an advertised-surface figure — tests, docs, plans, and closures — and record each with its file, line, value, and measurement (serialized array versus summed definitions). No edits.
2. **WP2 — Decide the shared source.** Choose the mechanism (a test-support module, a shared constant block, or a generated file checked in with its generator) and record why. The mechanism must be readable by three test binaries without a build step that CI cannot reproduce.
3. **WP3 — Move the three sites onto it.** Re-point the three pin sites at the shared source without changing any expected value. The suite must be green with no re-pinning.
4. **WP4 — Derive the delta and add the cross-site guard.** Compute the M029 delta from the shared absolute figure, and add the guard that fails when one site's effective expectation disagrees with another, naming all affected sites.
5. **WP5 — Write the procedure.** Document the movement procedure and the site list in the architecture document that owns the advertised contract, so the next surface move is a checklist rather than an investigation.
6. **WP6 — Verification and record.** Run the focused suites and the canonical gate, write the closure record, and update the registry and addendum rows.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test tool_surface_live
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-trial: not required. No handler behaviour changes, and the advertisement does not move. The gate log is the evidence.

## Static guards and docs to update

- `tests/mcp_schema_slimming.rs` owns the byte ceiling, the SHA-256, and the description guard.
- `tests/mcp_tool_contract.rs` owns the advertisement fingerprint contract.
- `tests/tool_surface_live.rs` owns the M029 reduction baseline and delta.
- `tests/static_guards.rs` owns the repository-wide guard inventory.
- `architecture/mcp.md` owns the advertised contract; `docs/tool-matrix.md` owns the operator-facing surface table.

## Acceptance criteria

1. Every advertised-surface figure named in WP1 appears exactly once in the repository source of truth, and the three pin sites read it.
2. The three sites' effective expectations are provably consistent: the summed figure and the serialized figure are related by the array framing, and the M029 delta is derived from the absolute figure.
3. `tools/list` is byte-identical to `1fc4784`: `36_294` serialized bytes, the same SHA-256, both fingerprints, `21_734` compact bytes, and the same `-41_795` / `-10_449` deltas.
4. A guard fails when one site is deliberately made stale, and its message names every other site that must move. The mutation must be performed, observed, and reverted.
5. The movement procedure and the site list are documented, and the document names the measurement each figure is taken in.
6. `make check` exits 0, and the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If the shared mechanism would require a build step, a network fetch, or a generated file that CI cannot reproduce deterministically, stop and record the finding rather than shipping a mechanism that only works on one machine.
- If consolidating the sites would delete an assertion or weaken a ceiling, stop and record it. The three sites must survive as three assertions.
- Do not let the advertised surface move to make the consolidation easier. A byte movement is a separate milestone with its own measured delta and its own closure.
- Do not re-pin a site to make a failure disappear. Every value that changes must be re-derived and recorded.

## Required closure evidence

- The WP1 inventory, with the file, line, value, and measurement for every figure.
- The before/after measurement: serialized bytes, summed bytes, SHA-256, both fingerprints, compact bytes, the search-schema total, and both deltas, showing they are unchanged.
- The mutation evidence for WP4: the deliberately stale site, the failure message, and the reverted state.
- The focused suite results and the `make check` log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/2026-12-09/m042/`.
- `plans/closure/mcp-tool-surface/042-status.md`, plus the registry and addendum updates.
