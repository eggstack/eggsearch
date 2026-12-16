# M067 — `provider_status` Ignores an Explicit `recipe_detail` in Compact and Brief Modes

Status: closed
Date: 2026-12-14
Owner: `provider_status` projection and recipe-detail routing
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `ec59899` on `release/v0.4.5` (`eggsearch 0.4.5`), dirty working tree with the 15 uncommitted M005 files
Predecessor (closed, not reopened): M007 (`plans/closure/mcp-tool-surface/007-status.md`) and M044 (`plans/closure/mcp-tool-surface/044-status.md`). M007 established compact context economy and M044 made advertised descriptions truthful; this plan restores the description's recipe-detail promise in every response profile without changing the compact default.
Registered by: the 2026-12-14 agent trial over `mcp stdio`; evidence `~/eggsearch-evidence/2026-12-14/agent-trial/TRIAL.md` and the `default-probes/ps_*` and `provider_status_*` probes.

Why ready and not proposed: the advertised `recipe_detail` description already states that `none` omits recipes, `summary` is the default and keeps summary fields, and `full` adds steps/fallbacks/trust notes. Compact and brief explicitly requestable modes drop `workflow_recipes` unconditionally. The correction is a deterministic projection fix with no new vocabulary or policy choice.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M067.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: an explicit request is honored, and a compact default is an optimization only when it preserves the requested contract.
- `plans/001-terminology-and-domain-model.md` §§1, 3: recipe summary and full detail are distinct requested views.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. The advertised property description says explicit `recipe_detail` controls recipe inclusion, but compact and brief silently discard it, so a caller cannot obtain the requested summary/full recipe view.

## Current implementation evidence at `ec59899`

### A1 — the probe matrix

| Probe | `response_detail` / `recipe_detail` | Bytes | `workflow_recipes` |
|---|---|---:|---|
| `provider_status_compact` | compact / omitted | 5,783 | absent |
| `provider_status_brief` | brief / omitted | 5,781 | absent |
| `ps_recipe_summary_explicit` | omitted (compact) / `summary` | 5,783 | absent |
| `ps_recipe_full` | omitted (compact) / `full` | 5,783 | absent |
| `ps_recipe_none` | omitted (compact) / `none` | 5,783 | absent |
| `ps_compact_recipe_none` | compact / `none` | 5,783 | absent |
| `provider_status_diagnostic` | diagnostic / omitted | 58,823 | 8 summary recipes |
| `ps_standard` | standard / omitted | 58,823 | 8 summary recipes |
| `ps_standard_recipe_none` | standard / `none` | 55,933 | absent |
| `ps_standard_recipe_full` | standard / `full` | 73,446 | 8 full recipes (including `steps`, `fallbacks`, `trust_notes`) |
| `ps_diagnostic_recipe_none` | diagnostic / `none` | 55,933 | absent |
| `ps_bad_recipe_detail` | invalid value | error field `recipe_detail`, accepted `none/summary/full` | n/a |

Summary recipe keys are `goal`, `id`, `optional_capabilities`, `required_capabilities`, `step_tools`, `support`, `title`. Full recipes add `avoid_when`, `expected_outputs`, `fallbacks`, `steps`, `suitable_when`, `trust_notes`. Standard and diagnostic honor `recipe_detail`; compact and brief do not.

### A2 — the code path

- `src/mcp/tools/provider_status.rs:9 COMPACT_FIELDS` includes `probe`, `recipe_detail`, and `response_detail`.
- Property description at `:20-23` states: `none` omits recipes, `summary` is default and keeps summary fields, `full` adds steps/fallbacks/trust_notes; `default_recipe_detail` at `:30-32` is `Summary`.
- `project_response` at `:65-127` strips `workflow_recipes` under `Brief` and `Compact` at `:109-120` and inserts only `response_detail`, ignoring `recipe_detail`.
- `build_payload_without_probe` at `:426-444` already honors `recipe_detail` (none omits, summary summarizes, full returns full); `:493-567` passes `args.recipe_detail` into the build.
- Tests: `tests/provider_routing.rs:1683-1769` exercises `recipe_detail` only for diagnostic/standard, not the compact/brief projection; `tests/mcp_http.rs:837` uses `recipe_detail: full` on a non-compact path.
- Docs: `architecture/mcp.md:473` says compact drops `workflow_recipes` unconditionally; `docs/agent-workflows.md` and `docs/codegg-integration.md` describe recipe detail control; `docs/tool-matrix.md:9` lists the `provider_status` modes/knobs.

### A3 — why existing verification did not catch it

The projection test matrix did not cross `response_detail` with `recipe_detail`. Existing assertions checked compact/brief omission without an explicit recipe request and checked `recipe_detail` only on standard/diagnostic. The architecture note documented the unconditional strip as if it were intended, so docs and implementation agreed with each other while disagreeing with the advertised property description.

## Objective

1. In compact and brief, honor an explicit `recipe_detail`:
   - omitted: omit `workflow_recipes` (preserve the current default compact 5,783 B and default brief 5,781 B payloads);
   - `none`: omit `workflow_recipes`;
   - `summary`: include the summary recipe fields shared with standard/diagnostic default;
   - `full`: include the full recipe fields, including `steps`, `fallbacks`, and `trust_notes`.
2. Keep standard and diagnostic behavior unchanged: default 58,823 B with 8 summary recipes, `none` 55,933 B without recipes, `full` 73,446 B with 8 full recipes.
3. Keep the invalid-value error and accepted vocabulary `none/summary/full` unchanged.
4. Update the property description, tool description if applicable, `architecture/mcp.md:473`, and `docs/agent-workflows.md` / `docs/codegg-integration.md` to state the exact profile behavior.
5. Re-pin the advertised surface after description changes and record measured bytes/headroom.

## Non-goals

- Do not add new recipe fields, change recipe ordering/content, or alter provider/probe data.
- Do not make compact/brief include recipes by default; omitted stays omitted to preserve the context-economy default.
- Do not change `response_detail` projection of non-recipe fields.
- Do not change the accepted `recipe_detail` values or validation error.
- Do not change `probe: true` behavior beyond recipe-detail consistency.

## Invariants that cannot regress

- Compact/brief with omitted or `none` `recipe_detail` keep the exact existing byte sizes (5,783 / 5,781 / equivalent none shape) and no `workflow_recipes` field.
- Compact/brief with explicit `summary` or `full` carry recipe entries with the same keys and content as the corresponding standard/diagnostic detail.
- Standard/diagnostic default, `none`, and `full` byte sizes and recipe counts stay as measured.
- Invalid `recipe_detail` still returns field `recipe_detail` with accepted `none/summary/full`.
- Surface re-pin matches measured full and compact bytes; ceilings remain truthful.

## Options considered

- **Honor explicit `recipe_detail` in every response profile while keeping omitted compact/brief recipe-free (chosen).** Satisfies the advertised contract and preserves the default economy.
- **Keep the unconditional strip and change the property description (rejected).** Removes a useful explicit request and contradicts the tool's own recipe_detail design already honored on standard/diagnostic.
- **Include recipes in compact/brief by default (rejected).** Breaks the existing compact/brief defaults and the context-economy decisions M007 closed.
- **Make compact/brief reject explicit summary/full (rejected).** Turns a working standard knob into a profile-specific rejection and adds a new error contract.

## Expected production changes

- `src/mcp/tools/provider_status.rs`: pass `recipe_detail` through `project_response` / compact and brief projections; preserve the omitted default branch.
- Tests: `tests/provider_routing.rs` cross-product for compact/brief/standard/diagnostic × omitted/none/summary/full; `tests/mcp_http.rs` end-to-end compact/brief explicit detail; surface pin tests.
- Docs: `architecture/mcp.md:473`; `docs/agent-workflows.md`; `docs/codegg-integration.md`; `docs/tool-matrix.md:9` if its wording needs the detail statement.

## Migration and compatibility

Response bodies for explicit compact/brief `summary` and `full` grow to include the requested recipes; omitted and `none` responses stay byte-identical. Standard/diagnostic are unchanged. No schema type, tool, or argument is added or removed; description text changes re-pin the surface.

## Ordered work packages

1. **WP1 — Reproduce.** Extend the probe fixture to cover compact/brief with explicit summary and full; confirm absence today.
2. **WP2 — Project.** Pipe `recipe_detail` through the compact/brief projection and reuse the existing summary/full recipe builders so key sets match standard.
3. **WP3 — Tests.** Add the full response_detail × recipe_detail cross-product, byte-size assertions for omitted/none, and validation coverage.
4. **WP4 — Docs and surface.** Correct `architecture/mcp.md:473` and related docs; re-pin the advertised surface with measured bytes/headroom.
5. **WP5 — Mutation.** Restore the unconditional strip; observe the new compact/brief recipe tests fail; revert.
6. **WP6 — Verify and record.** Focused suites, `make check`, closure and registry/addendum rows under `~/eggsearch-evidence/2026-12-14/m067/`.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test provider_routing
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_http
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_schema_slimming
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `architecture/mcp.md:473`; `docs/agent-workflows.md` recipe-detail guidance; `docs/codegg-integration.md`; `docs/tool-matrix.md:9`.
- `tests/support/advertised_surface.rs`, `tests/mcp_schema_slimming.rs`, and any description-vs-behavior guard.
- `docs/test-inventory.md` when suite counts change.

## Acceptance criteria

1. Compact and brief with explicit `recipe_detail: "summary"` include the summary recipe key set and 8 recipes under the same default provider payload.
2. Compact and brief with explicit `recipe_detail: "full"` include the full recipe key set, including `steps`, `fallbacks`, and `trust_notes`.
3. Compact and brief with omitted or `none` `recipe_detail` emit no `workflow_recipes` and preserve the measured default bytes (5,783 compact, 5,781 brief).
4. Standard and diagnostic retain 58,823 / 55,933 / 73,446 B for default / none / full as measured, with matching recipe counts and keys.
5. Invalid `recipe_detail` still names `recipe_detail` and accepted `none/summary/full`.
6. The advertised surface pin matches measured bytes and `make check` exits 0.

## Stop conditions

- If a compact/brief explicit recipe response would exceed an advertised response bound, cap only by the response's existing caps and report truncation truthfully; do not silently drop the requested recipes.
- If the recipe summary/full builders differ between standard and projection paths, reconcile on one shared builder before asserting key equality.
- If description text exceeds the full advertised ceiling, tighten without losing the profile behavior; do not silently raise the ceiling.

## Required closure evidence

- Before/after probe matrix JSON for compact/brief/standard/diagnostic × omitted/none/summary/full and measured byte differences.
- Recipe key sets, validation result, mutation failure output, focused and `make check` logs under `~/eggsearch-evidence/2026-12-14/m067/`.
- Closure record `plans/closure/mcp-tool-surface/067-status.md` plus the registry and addendum rows.