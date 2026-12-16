# M067 provider_status Explicit recipe_detail in Compact and Brief — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/067-provider-status-explicit-recipe-detail-fidelity.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M067

Implementation: uncommitted working tree on `release/v0.4.5` at `ec59899` (planning baseline `ec59899`, `eggsearch 0.4.5`). The tree also carries pre-existing uncommitted M005 changes that are not part of M067.

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. The advertised `recipe_detail` property description already promised that explicit `none`, `summary`, and `full` control recipe inclusion; compact and brief projections ignored it. M067 restores the advertised contract in every response profile while keeping the compact/brief omitted and `none` defaults recipe-free and byte-identical. Standard and diagnostic behavior is unchanged; no new tool, argument, default set, provider, or selection semantics were added. The property description changed and the advertised surface was re-measured and re-pinned under the combined ceiling decision recorded in `064-status.md`, `066-status.md`, and this record (the ceiling decision itself is carried in `064-status.md`, `066-status.md`, and this record).

## Defect

The before probes under `m067/before-*.json` showed compact and brief dropping `workflow_recipes` even when `recipe_detail` was explicit:

| Before probe | `response_detail` / `recipe_detail` | Response chars | `workflow_recipes` |
|---|---|---:|---|
| `before-provider_status_compact.json` | compact / omitted | 5,783 | absent |
| `before-provider_status_brief.json` | brief / omitted | 5,781 | absent |
| `before-ps_recipe_summary_explicit.json` | omitted (compact default) / `summary` | 5,783 | absent |
| `before-ps_recipe_full.json` | omitted (compact default) / `full` | 5,783 | absent |
| `before-ps_recipe_none.json` | omitted (compact default) / `none` | 5,783 | absent |
| `before-ps_compact_recipe_none.json` | compact / `none` | 5,783 | absent |
| `before-ps_standard.json` | standard / omitted | 58,823 | 8 summary |
| `before-ps_standard_recipe_none.json` | standard / `none` | 55,933 | absent |
| `before-ps_standard_recipe_full.json` | standard / `full` | 73,446 | 8 full |

1. `src/mcp/tools/provider_status.rs` stripped `workflow_recipes` unconditionally in `project_response` for both `Brief` and `Compact` and never passed `recipe_detail` through the projection, while `build_payload_without_probe` already honored `none`/`summary`/`full` and standard/diagnostic returned the requested view.
2. The advertised `recipe_detail` property description promised that `none` omits recipes, `summary` is the default and keeps summary fields, and `full` adds steps, fallbacks, and trust notes. Compact and brief therefore silently discarded an explicit request and contradicted the tool's own contract.
3. No test crossed `response_detail` with `recipe_detail` for compact and brief; existing tests covered recipe detail only on standard/diagnostic, and the architecture note documented the unconditional strip as intended.

## Change

1. `src/mcp/tools/provider_status.rs`: `project_response(payload, response_detail, recipe_detail)` now keeps `workflow_recipes` in compact and brief only when `recipe_detail` is explicitly `Summary` or `Full`, projecting through the same summary and full recipe builders used by standard/diagnostic; omitted and `None` still omit the field. `run_provider_status` and the async path pass `args.recipe_detail`. Standard and diagnostic projection is unchanged, and no recipe field, ordering, or content was added or altered.
2. The `provider_status.recipe_detail` property description was updated to state the profile behavior: `Recipe verbosity: none omits workflow_recipes; summary (default) keeps id/title/goal/support/step_tools; full adds steps, fallbacks, trust_notes. Compact and brief honor it only when explicitly set.` It is 204 bytes, grows 45 bytes against the prior description, and drops two escaped newlines, for a net +43 serialized advertised bytes.
3. Docs updated: `architecture/mcp.md` (compact/brief recipe-detail behavior), `docs/agent-workflows.md` (recipe discovery and bootstrap guidance), `docs/codegg-integration.md` (bootstrap and codegg flow), and `docs/tool-matrix.md` (`provider_status` row).
4. Tests added: `tests/provider_routing.rs` adds the compact/brief recipe matrix and standard-equivalence checks (`compact_and_brief_omit_recipes_unless_the_detail_is_explicit`, `explicit_recipe_detail_matches_the_standard_projection`, `explicit_recipe_detail_keeps_the_summary_and_full_key_sets`, `compact_and_brief_recipe_cost_matches_the_standard_projection`); `tests/mcp_http.rs` adds the end-to-end HTTP coverage (`explicit_recipe_detail_survives_compact_and_brief_over_mcp_http`); surface pins in `tests/mcp_tool_contract.rs`, `tests/mcp_schema_slimming.rs`, and `tests/static_guards.rs` are re-measured.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | Compact and brief with explicit `recipe_detail: "summary"` include the summary recipe key set and 8 recipes under the same default provider payload | `m067/after/ps_compact_summary.json` is 8,673 response chars with 8 recipes and summary keys `goal`, `id`, `optional_capabilities`, `required_capabilities`, `step_tools`, `support`, `title`; `m067/after/ps_brief_summary.json` is 8,671 chars with the same 8 recipes and keys; `ps_omitted_summary.json` (omitted response detail defaults to compact) is 8,673 chars with the same view. Met by `explicit_recipe_detail_matches_the_standard_projection` and `explicit_recipe_detail_keeps_the_summary_and_full_key_sets` in `tests/provider_routing.rs`. |
| 2 | Compact and brief with explicit `recipe_detail: "full"` include the full recipe key set, including `steps`, `fallbacks`, and `trust_notes` | `m067/after/ps_compact_full.json` is 23,296 response chars with 8 recipes and the 12-key full set `avoid_when`, `expected_outputs`, `fallbacks`, `goal`, `id`, `optional_capabilities`, `required_capabilities`, `steps`, `suitable_when`, `support`, `title`, `trust_notes`; `ps_brief_full.json` is 23,294 chars with the same 8 recipes and keys; `ps_omitted_full.json` is 23,296 chars. Met by `explicit_recipe_detail_matches_the_standard_projection` and `explicit_recipe_detail_keeps_the_summary_and_full_key_sets` in `tests/provider_routing.rs`. Met by `explicit_recipe_detail_survives_compact_and_brief_over_mcp_http` in `tests/mcp_http.rs`. |
| 3 | Compact and brief with omitted or `none` `recipe_detail` emit no `workflow_recipes` and preserve the measured default bytes (5,783 compact, 5,781 brief) | `m067/after/ps_compact_omitted.json` and `ps_compact_none.json` are 5,783 chars with `workflow_recipes` absent; `ps_brief_omitted.json` and `ps_brief_none.json` are 5,781 chars with it absent; `ps_omitted_omitted.json` and `ps_omitted_none.json` are 5,783 chars with it absent. Met by `compact_and_brief_omit_recipes_unless_the_detail_is_explicit`, `compact_and_brief_recipe_cost_matches_the_standard_projection`, and `provider_status_recipe_detail_none_omits_workflow_recipes` in `tests/provider_routing.rs`. |
| 4 | Standard and diagnostic retain 58,823 / 55,933 / 73,446 B for default / none / full as measured, with matching recipe counts and keys | `m067/after/ps_standard_omitted.json` and `ps_standard_summary.json` are 58,823 chars with 8 summary recipes; `ps_standard_none.json` is 55,933 chars with recipes absent; `ps_standard_full.json` is 73,446 chars with 8 full recipes. `ps_diagnostic_omitted.json` and `ps_diagnostic_summary.json` are 58,823, `ps_diagnostic_none.json` is 55,933, and `ps_diagnostic_full.json` is 73,446 with the same recipe counts and keys. Met by `explicit_recipe_detail_matches_the_standard_projection` and `explicit_recipe_detail_keeps_the_summary_and_full_key_sets` in `tests/provider_routing.rs`. |
| 5 | Invalid `recipe_detail` still names `recipe_detail` and accepted `none/summary/full` | `m067/after/ps_bad_recipe_detail.json` returns code `invalid_request`, field `recipe_detail`, accepted `["none","summary","full"]`, message `invalid arguments for provider_status: unknown variant verbose, expected one of none, summary, full`. The `RecipeDetail` enum and validation path were not changed. |
| 6 | The advertised surface pin matches measured bytes and `make check` exits 0 | Measured surface and explicit combined ceiling decision are recorded below and in `064-status.md` and `066-status.md`; the focused suites in `m067/focused.log` pass (`provider_routing` 106, `mcp_http` 15 passed/1 ignored, `mcp_schema_slimming` 36) and `~/eggsearch-evidence/2026-12-14/gate-m062-m069.log` ends `GATE_EXIT: 0`. Met by `search_four_schema_bytes_stay_slim` in `tests/mcp_schema_slimming.rs`. Met by `descriptions_stay_within_size_budget` and `full_preset_advertisement_is_byte_identical_to_the_pinned_surface` in `tests/mcp_tool_contract.rs`. Met by `advertised_surface_figures_have_one_source_of_truth` in `tests/static_guards.rs`. |

## After-probe matrix

All after probes are under `m067/after/`. `ps_omitted_*` is the omitted `response_detail` case, which resolves to the compact profile.

| Probe | Response chars | `workflow_recipes` | Recipe keys |
|---|---:|---|---|
| `ps_compact_omitted.json` | 5,783 | absent | — |
| `ps_compact_none.json` | 5,783 | absent | — |
| `ps_compact_summary.json` | 8,673 | 8 summary | `goal`, `id`, `optional_capabilities`, `required_capabilities`, `step_tools`, `support`, `title` |
| `ps_compact_full.json` | 23,296 | 8 full | 12-key full set including `steps`, `fallbacks`, `trust_notes` |
| `ps_brief_omitted.json` | 5,781 | absent | — |
| `ps_brief_none.json` | 5,781 | absent | — |
| `ps_brief_summary.json` | 8,671 | 8 summary | same 7 summary keys |
| `ps_brief_full.json` | 23,294 | 8 full | same 12 full keys |
| `ps_omitted_omitted.json` | 5,783 | absent | — |
| `ps_omitted_none.json` | 5,783 | absent | — |
| `ps_omitted_summary.json` | 8,673 | 8 summary | same 7 summary keys |
| `ps_omitted_full.json` | 23,296 | 8 full | same 12 full keys |
| `ps_standard_omitted.json`, `ps_standard_summary.json` | 58,823 | 8 summary | same 7 summary keys |
| `ps_standard_none.json` | 55,933 | absent | — |
| `ps_standard_full.json` | 73,446 | 8 full | same 12 full keys |
| `ps_diagnostic_omitted.json`, `ps_diagnostic_summary.json` | 58,823 | 8 summary | same 7 summary keys |
| `ps_diagnostic_none.json` | 55,933 | absent | — |
| `ps_diagnostic_full.json` | 73,446 | 8 full | same 12 full keys |
| `ps_bad_recipe_detail.json` | 281 | n/a | code `invalid_request`, field `recipe_detail`, accepted `["none","summary","full"]` |

The summary key set is 7 keys (`goal`, `id`, `optional_capabilities`, `required_capabilities`, `step_tools`, `support`, `title`); the full key set is 12 keys (`avoid_when`, `expected_outputs`, `fallbacks`, `goal`, `id`, `optional_capabilities`, `required_capabilities`, `steps`, `suitable_when`, `support`, `title`, `trust_notes`). Compact and brief explicit summary/full match the standard key sets; omitted and `none` bytes are unchanged from before (5,783 compact, 5,781 brief).

## Measured advertised surface

Before is the dirty tree at `ec59899` before M062–M069; after is the delivered tree. The description measurements are in `tests/support/advertised_surface.rs` and the focused `mcp_schema_slimming` run.

| Measure | Before | After M062–M069 | Ceiling |
|---|---|---|---|
| serialized nine-tool array | 36,861 bytes (SHA-256 `3f742ed8c4026a396c0cf9c88e17b70b15c7304c3c6d775560bcdfbc9d119eaa`) | 37,502 bytes (SHA-256 `8625c2a06b099661d1c314795080875799e8c8492c37efb659180855dc52cf91`), +641 | 37,519 (17 bytes) |
| summed per-tool definitions | 36,851 bytes | 37,492 bytes, +641 | 37,509 (17 bytes) |
| full advertisement fingerprint | `72356b0d13a040dd` | `27712a21c74d9329` | — |
| full preset plus compact schema | 21,910 bytes | 22,111 bytes, +201 | 22,114 (3 bytes) |
| compact fingerprint | `50dfb86e11373571` | `46ab53bf0b084b9a` | — |
| four-search schema sum | 14,481 bytes | 15,044 bytes, +563 | 15,062 (18 bytes) |
| M029 byte delta (summed − 78,079) | — | −40,587 | — |
| M029 token delta (ceil(37,492/4) − 19,520) | — | −10,147 (9,373 vs 19,520) | — |

Itemization of the +641 full / +201 compact movement: M066 contributed +563 full (+26 for the `repo_search` tool description and +537 across the eight property descriptions) and +201 compact (the derived compact `repo_search` description); M067 contributed +43 serialized full-profile bytes (the `provider_status.recipe_detail` description grew 45 bytes and dropped two escaped newlines; compact drops property descriptions so compact contribution is zero); M064 contributed +35; M062, M063, M065, M068, and M069 contributed zero advertised schema bytes.

Ceiling decision (recorded explicitly): following the M044/M054 precedent, the serialized-array ceiling was re-derived to measured 37,502 + 17 = 37,519, the summed-definition ceiling to measured 37,492 + 17 = 37,509, and the four-search-schema ceiling to measured 15,044 + 18 = 15,062. The compact ceiling did not move (measured 22,111 against 22,114, leaving 3 bytes). The full itemized rationale is carried in the three ceiling assertion messages in `tests/mcp_schema_slimming.rs` and in this record plus `064-status.md` and `066-status.md`; the ceilings were not raised silently.

## Mutation evidence

A `keeps_recipes = false` mutation was applied in `src/mcp/tools/provider_status.rs` (restoring the unconditional strip for compact and brief). The first attempt was run against `compact_and_brief_omit_recipes_unless_the_detail_is_explicit` and passed, because that test checks only the omitted/none absence branch; the mutation was restored and then re-applied against the stronger projection test `explicit_recipe_detail_matches_the_standard_projection`, which failed at `tests/provider_routing.rs:1895` with `left: Null` against `right` recipe array and message `Compact with Some(Summary) must carry the standard recipe content`. The file was restored byte-identically after both attempts: final SHA-256 before and after `23f1626f56df8192e268778b04612e8de56aa0cfaed76a239b0cbd2e81787316`; mutated SHA-256 `9dc464ac98ef68c3dd1c64f33fc3c698d3031741f4ad5c37a9bc01f0124fdfe5`. Raw output: `~/eggsearch-evidence/2026-12-14/m067/mutation.log`. The first-attempt limitation is disclosed: the omission-only test is not a load-bearing detector of this mutation; the projection test is.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test provider_routing` | 106 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_http` | 15 passed, 0 failed, 1 ignored (16 total) |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 36 passed, 0 failed |
| `cargo test --locked --all-features` (full run) | 7,224 tests: 7,192 passed, 0 failed, 32 ignored (`~/eggsearch-evidence/2026-12-14/full-test-all-features.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | `GATE_EXIT: 0` (`~/eggsearch-evidence/2026-12-14/gate-m062-m069.log`) |

Focused log `~/eggsearch-evidence/2026-12-14/m067/focused.log`.

## Migration, security, and documentation

- Migration: compact and brief responses with explicit `recipe_detail: "summary"` or `"full"` grow to carry the requested recipes (5,783 → 8,673 and 5,781 → 8,671 for summary; 5,783 → 23,296 and 5,781 → 23,294 for full). Omitted and `none` responses are byte-identical, and standard/diagnostic are unchanged. No schema type, tool, or argument was added or removed; the property description text changed and the surface was re-pinned.
- Security: no change to untrusted input handling, network calls, file writes, trust, or sanitization. Recipe content remains static workflow metadata.
- Documentation: `architecture/mcp.md`, `docs/agent-workflows.md`, `docs/codegg-integration.md`, and `docs/tool-matrix.md` state that standard/diagnostic default to summary recipes while compact/brief include recipes only for explicit summary/full; `docs/test-inventory.md` updates counts and coverage; `architecture/testing.md` records the suite contract.

## Known limitations

- Explicit compact/brief summary and full requests grow the payload as requested (5,783 → 8,673 / 5,781 → 8,671 for summary; 23,296 / 23,294 for full). The default omitted/none economy is preserved byte-for-byte.
- Existing response caps were not changed and were not reached by the default provider payload; a larger live provider set could reach an existing cap and must report truncation truthfully rather than silently dropping requested recipes.
- The first mutation attempt passed the omission-only test and only the stronger standard-projection test caught the restored unconditional strip; both attempts are recorded above.
- The `recipe_detail` property description still names `summary` as the default for the tool, while compact and brief honor only an explicit request; this matches the plan's chosen contract and preserves the M007/M044 default-economy decision.
- The re-derived full/search ceilings sit 17/17/18 bytes above measured values and the compact ceiling 3 bytes above measured; future description edits must re-measure and record any re-derivation.
- No other live provider/probe data changed.

## Recommendation

Close M067. Explicit `recipe_detail` is honored in compact and brief with the same summary and full key sets as standard/diagnostic, omitted and `none` defaults stay byte-identical, standard/diagnostic remain unchanged, invalid values still name `recipe_detail` with accepted `none/summary/full`, the surface is re-pinned with the combined ceiling decision recorded, and the focused, mutation, and gate evidence pass.
