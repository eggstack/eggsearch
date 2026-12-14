# M061 — Compact `repo_map` Ships the Root Listing Twice

Status: closed
Date: 2026-12-12
Owner: `repo_map` compact projection
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `3ae90db` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-149-g3ae90db`), clean working tree
Predecessor (closed, not reopened): M007 (agent-trial default path and context economy), M011 (request-surface descriptions). This plan extends the compact projection's context economy to the one response that repeats a row list.
Registered by: the 2026-12-12 agent trial over `mcp stdio`; evidence `~/eggsearch-evidence/2026-12-12/trial-run/TRIAL.md` and probes `repo_map`, `repo_map_small`.

Why ready and not proposed: the omission is lossless — it fires only when `entries` already carries every `root_entries` row — so no row is dropped and no mode loses information.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M061.

## Long-term requirements

- `plans/000-long-term-specification.md` §7: optimization is optimization-with-equivalence; a projection may drop a duplicate only when the same information survives.
- `plans/001-terminology-and-domain-model.md` §§1, 3: `entries` and `root_entries` describe one layout, so a row is a row.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Corrective of context economy. A compact response repeats the same rows in two arrays, so a caller pays twice for one listing.

## Current implementation evidence at `3ae90db`

### A1 — the probes

| Probe | Arguments | Response bytes | `entries` | `root_entries` |
|---|---|---:|---:|---:|
| `repo_map` | `owner`, `repo` | 33,275 | 14,865 B, 50 rows (capped, `projection_entries_truncated: true`) | 6,562 B, 28 rows |
| `repo_map_small` | `max_entries: 40`, `max_depth: 1` | 13,460 | 4,908 B, 19 rows | 4,908 B, 19 rows |

With `max_depth: 1` the two arrays are byte-identical and hold the same 19 rows: 4,908 of 13,460 bytes, 36% of the response. With the default depth, 19 of the 28 `root_entries` rows are byte-identical to rows already inside `entries`.

### A2 — the code path

`project_repo_map` (`src/mcp/projection.rs:1313-1331`) truncates both arrays at 50 and sets `projection_entries_truncated`, then drops unrelated fields; it never compares the two arrays. `architecture/mcp.md:466` records the current projection as capping `entries` and `root_entries` at 50.

### A3 — what the readers already allow

`tests/mcp_http.rs:1309` and `tests/native_forge_smoke.rs:117` accept either array, so neither reader requires the duplicate.

## Objective

1. In compact, when every row of `root_entries` is also present in `entries`, `root_entries` is omitted; `entries` is unchanged.
2. When `root_entries` carries a row `entries` does not, the field is kept unchanged and no row is lost.
3. `standard` and `diagnostic` are unchanged, and `projection_entries_truncated` keeps its meaning.
4. `architecture/mcp.md:466` and `docs/tool-matrix.md:11` state the rule.

## Non-goals

- Do not change `entries`, `max_entries`, `max_depth`, the tree walk, or the ordering.
- Do not remove `root_entries` from the response type or from a non-compact response.
- Do not deduplicate the partially overlapping default case (see Known limitation).
- Do not change the advertised surface.

## Options considered

- **Omit `root_entries` only when `entries` carries every row (chosen).** Lossless, one comparison, and it removes the whole duplicate in the depth-limited case.
- **Remove root rows from `entries` (rejected).** `entries` is the layout walk; dropping depth-1 rows from it changes what the field means.
- **Trim `root_entries` to the rows `entries` does not carry (rejected).** The field would no longer be a root listing.

## Known limitation

With the default depth, 19 of 28 root rows stay duplicated (about 4.4 KB of a 33 KB response). Removing them needs a decision about which array owns a root row, which this plan does not take; the closure record states the residue.

## Invariants that cannot regress

- No response loses a row it carried before.
- `entries` and `root_entries` keep their ordering and their 50-row cap.
- `projection_entries_truncated` still reports a truncation.
- A fallback-mode response keeps its shape.

## Expected production changes

- `src/mcp/projection.rs` (`project_repo_map`): the subset comparison in compact.
- Tests: `tests/mcp_projection.rs` for the identical and overlapping cases; `tests/repo_workflow.rs` or `tests/mcp_http.rs` for one end-to-end payload.
- Docs: `architecture/mcp.md:466`; `docs/tool-matrix.md:11`.

## Migration and compatibility

Compact only: a field disappears when its rows are already present. No type, cap, or ordering changes.

## Ordered work packages

1. **WP1 — Compare.** In compact, decide whether every `root_entries` row is present in `entries`.
2. **WP2 — Omit.** Remove `root_entries` only when the comparison holds; keep it otherwise.
3. **WP3 — Tests.** Two projection cases (identical arrays omit; one extra root row keeps) plus one payload probe.
4. **WP4 — Docs.** State the rule in the projection table and the tool matrix row.
5. **WP5 — Mutation.** Remove the comparison; observe WP3 fail; revert.
6. **WP6 — Verify and record.** Focused suites, canonical gate, closure record, registry and addendum rows.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_projection
    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test repo_workflow
    RUSTUP_TOOLCHAIN=1.89.0 make check

## Static guards and docs to update

- `architecture/mcp.md:466`; `docs/tool-matrix.md:11`; `docs/test-inventory.md` when the counts change.

## Acceptance criteria

1. The depth-limited probe returns no `root_entries` and loses no row; its response is smaller by the measured figure.
2. A probe whose `root_entries` carries a row outside `entries` keeps the field unchanged.
3. `standard` output is unchanged.
4. `make check` exits 0.

## Stop conditions

- If the compact `entries` cap can hide a root row that the full walk carries, compare against the capped array only and record that the rule follows the projected shape.
- If a caller-side use of `root_entries` needs the duplicate, keep the field and close the plan as `superseded` with the evidence.

## Required closure evidence

- Both probe payloads, the measured byte drop, and the mutation failure with the reverted state.
- Focused and gate logs under `~/eggsearch-evidence/2026-12-12/m061/`.
- The closure record plus the registry and addendum rows.