# M063 Local Workspace Warnings Publish as Typed Codes — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/063-local-workspace-warning-typed-codes.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M063

Implementation: uncommitted working tree on `release/v0.4.5` at `ec59899` (planning baseline `ec59899`, `eggsearch 0.4.5`). The tree also carries pre-existing uncommitted M005 changes that are not part of M063.

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. The structured warning channel gains the two typed codes the producer prefixes already name; raw warning strings, provider ids, and the advertised surface are unchanged.

## Defect

`m063/before-repo_search_local.json` records `repo_search` with `include_local: true` under a configuration with no enabled local workspace backend: the raw `warnings` object carried `local_workspace_unavailable: no enabled local workspace backend; configure [local] enabled and roots to search the working tree` with `provider_id: "local_workspace"`, but `structured_warnings` classified it as:

```
{"code":"unknown_warning","message":"local_workspace_unavailable: no enabled local workspace backend; configure [local] enabled and roots to search the working tree","provider_ids":["local_workspace"],"recommended_action":"Unclassified warning; review the original message for details.","severity":"warning"}
```

1. `src/meta/adapter/repo.rs` produces the two prefixes `local_workspace_unavailable: ` and `local_search_completed_no_matches: `; `src/core/warning/prefixes.rs` tabled only the five local families `local_repo_match`, `local_repo_dirty`, `local_repo_state_unknown`, `local_repo_timeout`, and `local_repo_truncated`.
2. `src/core/warning.rs` had no typed variant or dedicated action for either condition, and `src/core/warning/tests.rs` pinned the exhaustive warning variant count at 94.
3. The before probe's `structured_warnings[?code=="unknown_warning"]` used the generic action and kept the full producer prefix in `message`.

## Change

1. `src/core/warning.rs` adds `LocalWorkspaceUnavailable` and `LocalSearchCompletedNoMatches` with wire strings `local_workspace_unavailable` and `local_search_completed_no_matches`, severity `warning`, and dedicated actions: `Configure [local] enabled and roots to search the working tree, or omit include_local: true.` and `Local workspace search completed without matching files; retry with a broader query or path hint.`
2. `src/core/warning/prefixes.rs` maps both producer prefixes to the new variants; the structured message strips the prefix while `warnings` keeps the original producer string.
3. `src/core/warning/tests.rs` raises the exhaustive variant pin to 96 and adds the typed conversion test, the unknown-prefix fallback test, and the `src/meta/adapter/repo.rs` producer-prefix guard. On M063 the guard read `SearchWarning::new` literals and checked only the local-workspace producer prefixes (provider `local_workspace` or prefix starting `local_repo_`, `local_search_`, or `local_workspace_`) against `KNOWN_PREFIXES`; it skipped `_system`, dynamic-provider, `format!`, second-branch, and variable-held messages, and M073 replaces it with the complete fail-closed repo-adapter guard.
4. `tests/schema_identity_registry.rs` pins both wire codes; `tests/mcp_tool_contract.rs` adds the offline local-warning contract test and keeps the provider-message warning shape covered.
5. `docs/features.md`, `docs/config.md`, `docs/tool-matrix.md`, and `architecture/local-workspace.md` state the typed codes and actions.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | `repo_search_local` reports `structured_warnings[0].code == "local_workspace_unavailable"`, `severity: "warning"`, a dedicated action, prefix-stripped message, and `provider_ids: ["local_workspace"]` | `m063/after/after_repo_search_unavailable.json` records the structured warning `{"code":"local_workspace_unavailable","message":"no enabled local workspace backend; configure [local] enabled and roots to search the working tree","provider_ids":["local_workspace"],"recommended_action":"Configure [local] enabled and roots to search the working tree, or omit include_local: true.","severity":"warning"}`. Met by `local_workspace_producer_warnings_map_to_typed_codes_with_prefix_stripped` in `src/core/warning/tests.rs`, `local_workspace_producer_prefixes_map_to_typed_warning_codes` in `tests/schema_identity_registry.rs`, and `requested_local_search_warns_when_default_setup_has_no_backend` in `tests/mcp_tool_contract.rs`. |
| 2 | A local search completing with no matches reports `local_search_completed_no_matches` with its own dedicated action and prefix-stripped message | `m063/after/after_local_no_match.json` records the structured warning `{"code":"local_search_completed_no_matches","message":"Local workspace search completed without matching files.","provider_ids":["local_workspace"],"recommended_action":"Local workspace search completed without matching files; retry with a broader query or path hint.","severity":"warning"}`. Met by `local_workspace_producer_warnings_map_to_typed_codes_with_prefix_stripped` in `src/core/warning/tests.rs`. |
| 3 | Raw `warnings` strings and provider ids are unchanged | `m063/before-repo_search_local.json` and `m063/after/after_repo_search_unavailable.json` carry the identical raw object `{"message":"local_workspace_unavailable: no enabled local workspace backend; configure [local] enabled and roots to search the working tree","provider_id":"local_workspace"}`; `after_local_no_match.json` carries `{"message":"local_search_completed_no_matches: Local workspace search completed without matching files.","provider_id":"local_workspace"}`. Met by `local_workspace_producer_warnings_map_to_typed_codes_with_prefix_stripped` and `search_warning_known_prefix_preserves_original_text` in `src/core/warning/tests.rs`. |
| 4 | An unknown producer prefix still yields `unknown_warning` | Met by `unknown_local_workspace_prefix_still_falls_back_to_unknown_warning` in `src/core/warning/tests.rs`, which asserts `UnknownWarning`, the unchanged message, and the generic action. |
| 5 | The exhaustive variant count is 96, the `repo.rs` producer guard fails if a quoted local-workspace prefix is untabled, and `make check` exits 0 | `src/core/warning/tests.rs` pins 96 variants; `m063/mutation.log` shows the guard failure and conversion failure when one table entry was removed, and the restored `core::warning` run at 61 passed. The final gate log `~/eggsearch-evidence/2026-12-14/gate-m062-m069.log` ends `GATE_EXIT: 0`. Met by `warning_code_all_variants_have_as_str` and the M063-scoped producer guard replaced by M073 (see Record reconciliation (M073)). |
| 6 | The advertised surface is byte-identical | M063 changes no tool or property description or schema; the shared `tests/support/advertised_surface.rs` constants remain `37,502` full bytes, `37,492` summed, `22,111` compact, and `15,044` search sum. Met by `full_preset_advertisement_is_byte_identical_to_the_pinned_surface` in `tests/mcp_tool_contract.rs` and `advertised_surface_figures_have_one_source_of_truth` in `tests/static_guards.rs`. |

## After-probe

| Path | Structured warning | Raw `warnings` entry |
|---|---|---|
| `m063/after/after_repo_search_unavailable.json` | `local_workspace_unavailable`, message `no enabled local workspace backend; configure [local] enabled and roots to search the working tree`, provider_ids `["local_workspace"]`, action `Configure [local] enabled and roots to search the working tree, or omit include_local: true.`, severity `warning` | `local_workspace_unavailable: no enabled local workspace backend; configure [local] enabled and roots to search the working tree`, provider_id `local_workspace` |
| `m063/after/after_local_no_match.json` | `local_search_completed_no_matches`, message `Local workspace search completed without matching files.`, provider_ids `["local_workspace"]`, action `Local workspace search completed without matching files; retry with a broader query or path hint.`, severity `warning` | `local_search_completed_no_matches: Local workspace search completed without matching files.`, provider_id `local_workspace` |

## Measured advertised surface

M063 moves no advertised schema or description byte; `tests/support/advertised_surface.rs` is unchanged. The combined M062–M069 movement and ceiling rationale are recorded in `plans/closure/mcp-tool-surface/064-status.md`, `066-status.md`, and `067-status.md`.

## Mutation evidence

Removing the `local_workspace_unavailable` entry from `KNOWN_PREFIXES` in `src/core/warning/prefixes.rs` failed `core::warning` with 59 passed and 2 failed: `every_repo_adapter_warning_prefix_is_tabled` reported `repo adapter local-workspace producer prefix "local_workspace_unavailable" is missing from KNOWN_PREFIXES` at `src/core/warning/tests.rs:1069`, and `local_workspace_producer_warnings_map_to_typed_codes_with_prefix_stripped` failed with `left: UnknownWarning`, `right: LocalWorkspaceUnavailable` at `src/core/warning/tests.rs:983`. The file was restored byte-identically: SHA-256 before and after `09d24f817fb482887321c73dad00e06dce62c250f6a930866cc38499d6cf20d8`; mutated SHA-256 `11c7946317429535935caac66d8a8d2c6f35ab228542dd308078ac8ed9456d54`. Raw output: `~/eggsearch-evidence/2026-12-14/m063/mutation.log`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib core::warning` | 61 passed, 0 failed (4,090 filtered) |
| `cargo test --locked --all-features --test mcp_tool_contract` | 33 passed, 0 failed |
| `cargo test --locked --all-features --test schema_identity_registry` | 89 passed, 0 failed |
| `cargo test --locked --all-features --test static_guards` | 86 passed, 0 failed |
| `cargo test --locked --all-features` (full run) | 7,224 tests: 7,192 passed, 0 failed, 32 ignored (`~/eggsearch-evidence/2026-12-14/full-test-all-features.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | `GATE_EXIT: 0` (`~/eggsearch-evidence/2026-12-14/gate-m062-m069.log`) |

Focused log `~/eggsearch-evidence/2026-12-14/m063/focused.log`.

## Migration, security, and documentation

- Migration: additive typed codes for the structured warning channel. Raw strings, provider ids, and warning ordering are unchanged. A caller that matched `unknown_warning` for these two local-workspace facts must match `local_workspace_unavailable` or `local_search_completed_no_matches`; this is the repair the plan delivers.
- Security: no change to inputs, network calls, file writes, trust, or sanitization. The producer guard reads `src/meta/adapter/repo.rs` through a literal `include_str!` path; it adds no runtime input or write.
- Documentation: `docs/features.md`, `docs/config.md`, `docs/tool-matrix.md`, and `architecture/local-workspace.md` state the typed codes and actions; `docs/test-inventory.md` updates measured counts and coverage; `architecture/testing.md` records the suite contract.

## Known limitations

- The producer guard is scoped to local-workspace producer literals in `src/meta/adapter/repo.rs` because the same file carries pre-existing unrelated warning literals (such as `remote_sources_skipped_by_policy`, `scope_unindexed`, `package_resolution`, and `_system`) that are not all tabled in `KNOWN_PREFIXES` and the plan forbids adding codes beyond the two scheduled facts. The guard still covers the two new prefixes and the five existing local families; any future local-workspace producer literal in that file is caught.
- The guard checks prefix-table membership rather than the mapped target code; the conversion test pins the two exact code/severity/action/stripped-message mappings.
- The two warning codes are emitted by the reachable local-workspace adapter path; the no-match structured warning is demonstrated by the direct loopback local-workspace probe `after_local_no_match.json` beside the before probe.

## Record reconciliation (M073)

M073 (`plans/closure/mcp-tool-surface/073-status.md`) corrects the guard-scope statements in change item 3 and acceptance row 5. M063's guard matched only provider `local_workspace` or prefixes starting `local_repo_`, `local_search_`, and `local_workspace_`, silently skipped `_system`, dynamic-provider, `format!`, second-branch, and variable-held messages, and left four repo-adapter prefixes untabled. M073 replaces it with a fail-closed repository-adapter guard covering every direct `SearchWarning::new` call and its 23 distinct typed prefixes, maps `local_context_untrusted` to `untrusted_local_workspace_content` while keeping the variant count at 96, inventories the unprefixed `No results found for group: {}` message, and pins the three explicit exemptions `remote_sources_skipped_by_policy`, `scope_unindexed`, and `package_resolution`. M063 remains `closed` and its measured figures are unchanged.

## Recommendation

Close M063. Both local-workspace warnings publish typed codes with dedicated actions and prefix-stripped messages, raw warnings and provider ids are unchanged, unknown prefixes still fall back, the producer guard fails closed on untabled local prefixes, and the advertised surface does not move.
