# M061 Compact `repo_map` Omits a Fully Duplicated Root Listing — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/061-repo-map-compact-duplicate-root-listing.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M061

Implementation: `ffa3e49` on `release/v0.4.5`, registration `033e2f4`, planning baseline `3ae90db` (`eggsearch 0.4.5`, `v0.4.5-149-g3ae90db`).

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. The tree walk, `entries`, `max_entries`, `max_depth`, field ordering, the 50-row caps, `projection_entries_truncated`, standard/diagnostic output, and every advertised byte are unchanged; the milestone adds one subset comparison in the compact projection, tests, and documentation.

## Defect

The plan's registering live trial observed two compact `repo_map` payloads:

| Probe | Arguments | Response bytes | `entries` | `root_entries` |
|---|---|---:|---:|---:|
| `repo_map` | `owner`, `repo` | 33,275 | 14,865 B, 50 rows (capped, `projection_entries_truncated: true`) | 6,562 B, 28 rows |
| `repo_map_small` | `max_entries: 40`, `max_depth: 1` | 13,460 | 4,908 B, 19 rows | 4,908 B, 19 rows |

1. With `max_depth: 1` the two arrays were byte-identical and held the same 19 rows: 4,908 of 13,460 bytes, 36% of the response. With the default depth, 19 of the 28 `root_entries` rows were byte-identical to rows already inside the capped `entries` array.

2. `project_repo_map` (`src/mcp/projection.rs:1313`) truncated both arrays at 50, set `projection_entries_truncated`, and dropped unrelated fields; it never compared the two arrays, so compact paid twice for one listing.

3. Existing readers already accepted either array: `tests/mcp_http.rs:1309` and `tests/native_forge_smoke.rs:117` did not require the duplicate.

The retained closure probes are offline mock probes in `~/eggsearch-evidence/2026-12-12/m061/` (`before-probe.log`, `after-probe.log`, `repo_map.json`, `repo_map_small.json`, `overlap.json`; date 2026-12-14; version 0.4.5; `egress_class: none`). They reproduce the two-array shapes with local fixtures rather than live network access.

## Change

1. `src/mcp/projection.rs:1313` (`project_repo_map`) keeps the compact 50-row cap and truncation flag at `:1316-1324`, then computes `root_entries_covered` at `:1325-1329`: both fields must be arrays and every `root_entries` row must be present in the capped `entries` array (`root_entries.iter().all(|row| entries.contains(row))`). When true, `:1330-1332` removes `root_entries`; when false, the loop leaves it untouched. The comparison follows the projected, capped arrays rather than the full walk, which satisfies the plan's first stop condition and keeps the rule conservative.

2. `standard` and `diagnostic` are unchanged; `brief` already drops both arrays through its allow-list; fallback-mode responses keep their shape. No response loses a row: a removed `root_entries` is a subset of the retained `entries`, and a partial overlap or an uncovered root row keeps the field.

3. `tests/mcp_projection.rs:2159` adds `compact_repo_map_omits_root_entries_when_every_row_is_in_entries`, covering identical arrays, brief omission, standard and diagnostic preservation, a 60-row capped input that omits `root_entries` while keeping `entries` at 50 and `projection_entries_truncated: true`, and removal of `telemetry`. `:2208` adds `compact_repo_map_keeps_root_entries_when_a_row_is_outside_entries`, covering a partial overlap, a root-only payload, and a root row outside the capped `entries`. `tests/repo_workflow.rs:5414` adds `repo_map_compact_omits_duplicate_root_entries_for_a_depth_limited_tree`, which builds the native depth-limited diagnostic payload, asserts `root_entries == entries` there, then asserts the compact response omits `root_entries`, preserves every entry, keeps `projection_entries_truncated: false`, is smaller than the diagnostic serialization, and leaves standard output with both arrays.

4. `architecture/mcp.md:466` states the compact omission rule beside the 50-row cap; `docs/tool-matrix.md:11` states that compact omits `root_entries` when every row is already in `entries` while standard and diagnostic keep it.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | The depth-limited probe returns no `root_entries` and loses no row; its response is smaller by the measured figure | `~/eggsearch-evidence/2026-12-12/m061/after-probe.log` and `repo_map_small.json` record `has_root_entries: false`, `entries_len: 19`, `root_entries_len: 0`, and input bytes `13,460` → output bytes `8,536`, a drop of `4,924` bytes (`4,908`-byte root array plus `16` bytes of key framing). All 19 rows remain in `entries`. Met by `repo_map_compact_omits_duplicate_root_entries_for_a_depth_limited_tree` in `tests/repo_workflow.rs:5414` and by `compact_repo_map_omits_root_entries_when_every_row_is_in_entries` in `tests/mcp_projection.rs:2159`. |
| 2 | A probe whose `root_entries` carries a row outside `entries` keeps the field unchanged | `overlap.json` and the after-probe `overlap` line record `entries_len: 2`, `root_entries_len: 3`, `has_root_entries: true`; the default-depth `repo_map` also keeps its 28 root rows because 9 rows sit outside the capped 50-row `entries`. Met by `compact_repo_map_keeps_root_entries_when_a_row_is_outside_entries` in `tests/mcp_projection.rs:2208`, which asserts the original arrays are preserved. |
| 3 | `standard` output is unchanged | Before-probe and after-probe `repo_map_standard` (entries 50, root 28) and `repo_map_small_standard` (entries 19, root 19) are identical, and the depth-limited workflow test asserts standard carries both arrays. The projection test also asserts diagnostic equality with the original payload. |
| 4 | `make check` exits 0 | `~/eggsearch-evidence/2026-12-12/gate-m058-m061.log` and `~/eggsearch-evidence/2026-12-12/gate-closing-m058-m061.log` both end `GATE_EXIT: 0`; 104 suites, 7,157 passed, 0 failed, 32 ignored. |
| 5 | `architecture/mcp.md:466` and `docs/tool-matrix.md:11` state the rule | Both rows state that compact omits `root_entries` when every row is already present in `entries` and that standard/diagnostic keep it; the edits are in `ffa3e49`. |
| 6 | Caps, ordering, `projection_entries_truncated`, and no-row-loss invariant hold | The compact projection caps at 50 and reports truncation as before, the projection test pins the 60-row capped case and the 50-row tail-root case, and all pre-existing repository and projection tests pass in the closing gate. |

## After-probe

`~/eggsearch-evidence/2026-12-12/m061/after-probe.log` prints, with offline fixtures (`egress_class: none`):

```
PROBE repo_map {"entries_len":50,"has_root_entries":true,"input_bytes":33275,"output_bytes":33276,"projection_entries_truncated":false,"root_entries_len":28}
PROBE repo_map_standard {"entries_len":50,"has_root_entries":true,"root_entries_len":28}
PROBE repo_map_small {"entries_len":19,"has_root_entries":false,"input_bytes":13460,"output_bytes":8536,"projection_entries_truncated":false,"root_entries_len":0}
PROBE repo_map_small_standard {"entries_len":19,"has_root_entries":true,"root_entries_len":19}
PROBE overlap {"entries_len":2,"has_root_entries":true,"root_entries_len":3}
```

The before-probe differed on `repo_map_small` only: `has_root_entries: true`, `root_entries_len: 19`, `output_bytes: 13460` (both probes report `projection_entries_truncated: false` there). `repo_map_small.json` stores the measured drop as `total_bytes: 4924`, `root_entries_array_bytes: 4908`, and `key_framing_bytes: 16`, alongside the unchanged `standard` control.

## Mutation evidence

Removing the `root_entries` subset comparison from `project_repo_map` failed `compact_repo_map_omits_root_entries_when_every_row_is_in_entries` at `tests/mcp_projection.rs:2169` with the message `compact must omit the duplicate root listing` and a payload still carrying `root_entries`; it also failed `repo_map_compact_omits_duplicate_root_entries_for_a_depth_limited_tree` at `tests/repo_workflow.rs:5470` with the same duplicate listing. The mutated probe kept `root_entries` and the `13,460`-byte output.

The log shows a first restore step that left the mutated behavior in place: the two tests still failed (`mcp_projection` 49 passed / 1 failed, `repo_workflow` 17 passed / 1 failed on the filtered selection) and the probe still reported `repo_map_small` `has_root_entries: true` at `13,460` bytes. The file was then re-edited with unique context (`src/mcp/projection.rs` root_entries subset comparison re-applied), after which `mcp_projection` reported 50 passed, the `repo_map`-filtered `repo_workflow` selection reported 18 passed, the full `repo_workflow` suite reported 118 passed, and the probe reported `has_root_entries: false`, `root_entries_len: 0`, and `output_bytes: 8536`. Raw output is retained at `~/eggsearch-evidence/2026-12-12/m061/mutation.log`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_projection` | 50 passed, 0 failed |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test repo_workflow` | 118 passed, 0 failed |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | `GATE_EXIT: 0`; 104 suites, 7,157 passed, 0 failed, 32 ignored |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` on the closing tree | `GATE_EXIT: 0`; 104 suites, 7,157 passed, 0 failed, 32 ignored (`~/eggsearch-evidence/2026-12-12/gate-closing-m058-m061.log`) |

Focused log `~/eggsearch-evidence/2026-12-12/m061/focused.log`; implementation gate log `~/eggsearch-evidence/2026-12-12/gate-m058-m061.log`.

## Migration, security, and documentation

- Migration: compact-only field omission. When every `root_entries` row is already present in the capped `entries`, the `root_entries` key is absent from the compact response; `entries` carries the same rows. A partial overlap, an uncovered root row, a standard/diagnostic response, and a brief response keep their previous shapes, and existing readers already accepted either array. No type, cap, ordering, or truncation semantics change. M061 adds no advertised byte; the only advertised-surface movement in `ffa3e49` is M059's +15-byte full movement recorded in `059-status.md`.
- Security: no change to inputs, network calls, file writes, trust, or sanitization. The projection removes only data already present in the same response.
- Documentation: `architecture/mcp.md:466` and `docs/tool-matrix.md:11` state the rule; `docs/test-inventory.md` moves `mcp_projection` to 50 tests and adds the compact `repo_map` coverage phrases for `mcp_projection` and `repo_workflow`.

## Known limitations

- The plan's known limitation remains: at the default depth, 19 of the 28 `root_entries` rows stay byte-identical to rows in the capped `entries` array (about 4.4 KB of a 33 KB response) because 9 of the 28 root rows sit outside the capped 50-row `entries`. Removing that partial residue needs a decision about which array owns a root row, which the plan leaves out of scope.
- The rule follows the projected, capped arrays as the plan's first stop condition requires. When the 50-row cap hides a root row from `entries`, the comparison sees an uncovered row and keeps `root_entries`; this is conservative and loses no row, but it can retain the whole field even when most rows overlap.
- The retained default-depth probe fed an already-compact trial payload back through `project_repo_map`, so the probe summary reports input 33,275 → output 33,276 bytes (+1) and `projection_entries_truncated` true → false in both the before and after artifacts; the flag is recomputed from the already-capped arrays. Root stayed because 9 root rows are outside the capped entries. This is a retained-probe re-projection artifact and pre-existing projection behavior, not a production movement from M061; the measured 4,924-byte drop comes from the depth-limited payload where the arrays are 19 rows and the flag is false.
- The retained before/after probes are offline mock probes (`egress_class: none`); the registering live trial probes remain at `~/eggsearch-evidence/2026-12-12/trial-run/probes/` (`repo_map.json`, `repo_map_small.json`).
- The mutation log records a first restore step that did not restore the branch; the unique-context second restore is the state verified by the focused suites, the full `repo_workflow` suite, and the probe. No mutated code remains in `ffa3e49`.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the default-depth partial duplication residue is deliberately unaddressed by the plan's non-goal and remains a context-economy opportunity if an array-ownership decision is taken later.
- Low: because the comparison uses the capped arrays, a capped `entries` can force `root_entries` to stay even when the full walk would cover it; this trades extra bytes for never dropping a row.
- Low: the retained default-depth probe's re-projection flag quirk (true → false, +1 byte) could confuse a future reader; it is explained here and does not affect the depth-limited measurement or production behavior.

## Recommendation

Close M061. Compact `repo_map` now omits `root_entries` exactly when every row is already present in the capped `entries`, dropping the depth-limited response from 13,460 to 8,536 bytes with all 19 rows preserved; partial overlaps, capped-tail root rows, standard output, and diagnostic output keep their previous shapes, and the default-depth residue is recorded as the plan's known limitation.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_projection
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test repo_workflow
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```
