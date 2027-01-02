# M082 — Structured warning projection preserves result and source identity

Status: closed
Date: 2026-12-17
Owner: `warning_views` structured warning projection dedupe
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `3f8d1c9` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (closed, not reopened): M079 (`plans/closure/mcp-tool-surface/079-status.md`), knowledge-brief structured warning identity; M008 (`plans/closure/mcp-tool-surface/008-status.md`), warning view dedupe; M040 (`plans/closure/mcp-tool-surface/040-status.md`), model-id resolution semantics. This plan completes M079's entity-aware identity through the shared MCP projection pass without changing warning strings, codes, fields, or the advertised surface.
Registered by: the 2026-12-17 post-fix review of M079 at `3f8d1c9`; fresh 80-probe trial evidence is retained under `~/eggsearch-evidence/2026-12-17/agent-trial-r2/`.

Why ready and not proposed: M079 already declares that `collapse_warnings` keeps warnings separate when sorted `provider_ids`, `result_ids`, or `source_ids` differ (`src/core/warning.rs:1206-1227`), and `AgentWarning` already serializes all three vectors (`src/core/warning.rs:837-845`). The shared projection key is an internal type; restoring the same identity there changes no policy, wire field, schema, warning code, tool, or fixture.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M082.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: an agent must be able to attribute a warning to the provider or source that caused it without parsing prose.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a field keeps its stated meaning; `provider_ids`, `result_ids`, and `source_ids` name every responsible entity.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. M079 compares code, message, and sorted provider/result/source ids in `collapse_warnings`, but the shared MCP projection runs a second dedupe on every response and keys structured warnings only by code, sorted provider ids, and message. Two structured warnings that differ only in `result_ids` or `source_ids` therefore merge again at the projection boundary, losing the second entity and gaining a count.

## Current implementation evidence at `3f8d1c9`

### A1 — the projection identity drops result and source ids

- `src/mcp/projection/warning_views.rs:1-52`: `WarningIdentity` is `(String, Vec<String>, String)`; for object warnings `warning_identity` extracts the lowercased code, the sorted/deduplicated `provider_ids` (or singular `provider_id`), and the message. It never reads `result_ids` or `source_ids`.
- `src/mcp/projection/warning_views.rs:54-94`: `deduplicate_warning_array` compares that identity and, for `structured_warnings` (`count_duplicates` true), adds the incoming counts into the first occurrence. This runs for every object that carries a `warnings` or `structured_warnings` array, including nested items.
- `src/mcp/projection.rs:194`: `project_with_budget` calls `warning_views::deduplicate_warning_views(&mut projected)` after per-tool projection for every advertised tool response. So the second pass is not brief-only; it applies to web/repo/research/security search, fetch, and bundle payloads that publish structured warnings.
- `src/core/warning.rs:1206-1227`: M079's `collapse_warnings` keeps entries separate when sorted `provider_ids`, `result_ids`, or `source_ids` differ. `src/mcp/projection/warning_views.rs:3-52` then merges entries that differ only in the latter two vectors, so M079's entity-aware rule is not preserved in the published view.

### A2 — why earlier verification did not catch it

- M079's unit tests call `collapse_warnings` directly (`src/core/warning/tests.rs:712-774`); they do not pass differing result/source id warnings through `project`.
- M079's brief integration test covers two provider timeout entries (`tests/knowledge_delta_brief.rs:1150-1205`); brief conversion never attaches `result_ids` or `source_ids`, so the projection pass's provider-only key is sufficient for that fixture.
- `tests/mcp_projection.rs:2333-2428` pins dedupe by code, provider ids, and message and adds provider counts; no fixture supplies two structured warnings that differ only in `result_ids` or `source_ids`. `tests/mcp_projection.rs:2431-2468` covers object-shaped `warnings` without entity arrays.
- M079's plan explicitly listed `warning_views.rs` as a non-goal because its key already kept provider identity; the review found that this only preserves the provider dimension, not the entity dimension M079's `collapse_warnings` and doc comment promise.

## Objective

1. Extend `WarningIdentity` in `src/mcp/projection/warning_views.rs` with the sorted/deduplicated `result_ids` and `source_ids` vectors (accepting singular `result_id` and `source_id` fallbacks like the existing provider fallback); string warnings keep empty entity vectors.
2. Deduplicate structured warnings only when code, message, and sorted provider/result/source id vectors match; keep the first occurrence's order and fields, add counts only for exact duplicates, omit `count` when one occurrence remains, and leave string warnings deduplicated without counts as today.
3. Add a `tests/mcp_projection.rs` regression that passes two warnings differing only in `result_ids`, two differing only in `source_ids`, and exact duplicates through `project` or `project_with_budget` for Compact, Standard, and Brief; Diagnostic stays byte-identical. Keep M079 provider identity, `collapse_warnings`, string warnings, and warning messages/codes/severity/actions unchanged.
4. Preserve the advertised MCP surface byte-for-byte; add no tool, argument, schema property, warning code, provider, config key, fixture, or dependency.

## Non-goals

- Do not change `collapse_warnings`, `WarningAccumulator`, `convert_brief_warnings`, `convert_fetch_warnings`, `assemble_fetch_warnings`, `brief_warning`, or `warning_short_form`.
- Do not change warning messages, codes, severities, recommended actions, field names, or ordering; do not add fields to the response schema.
- Do not change the `warnings` view (string or object) or its dedupe rule; do not add a count to a string warning.
- Do not change count accumulation for exact duplicate facts; do not publish a count for a single occurrence or merge distinct entity ids.
- Do not add a provider, tool, argument, schema property, config key, fixture, or new test dependency; do not edit closed M079 or earlier plans/closure records.
- Do not change the diagnostic payload; `ResponseDetail::Diagnostic` stays a passthrough.

## Invariants that cannot regress

- Diagnostic payloads remain byte-identical to their input.
- The `warnings` view (string and object forms) keeps its existing dedupe rule and never publishes a count.
- Structured warnings with matching code, message, and sorted provider/result/source ids collapse to one entry with the summed count; distinct result or source ids stay separate with their own ids and no invented count.
- The first occurrence's order, fields, and metadata stay intact; counts use saturating addition and remain omitted for one occurrence.
- Provider identity stays preserved for matching failures (M079); `collapse_warnings` behavior, brief warning strings, empty-state ladders, and advertised surface stay unchanged.
- `cargo fmt --check`, focused suites, and `make check` exit 0; the edited files stay within ordinary file-size ceilings.

## Expected production changes

- `src/mcp/projection/warning_views.rs`: extend `WarningIdentity` to carry result and source id vectors; add a small helper that reads a plural id array or singular fallback, sorts and deduplicates it; include both vectors in equality. Update the internal type and key construction only.
- `tests/mcp_projection.rs`: add a regression test that supplies structured warnings differing only in `result_ids`, differing only in `source_ids`, exact duplicates, and provider-distinct entries, then checks Compact, Standard, and Brief results plus Diagnostic passthrough. Existing provider/message dedupe tests stay unchanged.
- `architecture/mcp.md:453`: state that repeated structured warnings collapse only when code, message, and provider/result/source ids match, with one per provider/entity and the occurrence count.
- `docs/test-inventory.md`: update the `mcp_projection` suite count and focus sentence and re-measure the all-features and mock totals after the test lands.
- `plans/closure/mcp-tool-surface/082-status.md`, `plans/registry.md`, and `plans/subsystems/mcp-tool-surface-corrective-addendum.md`.

## Migration and compatibility

No request, response field, schema, warning code, tool, or alias changes. Response bodies can now retain two structured warnings that previously merged when they differed only in result or source ids; that is the M079 identity contract and does not alter string warnings, diagnostic payloads, or exact-duplicate counts. No config migration, provider change, or fixture re-pin is needed.

## Ordered work packages

1. **WP1 — Regress.** Add the projection regression test; on the pre-fix tree confirm it fails with the distinct entity warnings merged, and retain the log.
2. **WP2 — Identity fix.** Extend `warning_views::warning_identity` and its tuple to include sorted/deduplicated `result_ids` and `source_ids`; no change to count logic.
3. **WP3 — Focused suites.** Run `mcp_projection`, `mcp_tool_contract`, `tool_surface_live`, `static_guards`, `knowledge_delta_brief`, `mcp_tools`, and the `core::warning` library tests.
4. **WP4 — Mutation.** Restore the result/source id omission; confirm the new test fails; revert byte-identically and retain hashes plus the log.
5. **WP5 — Live re-run.** Re-run the retained 80-probe agent trial against the fixed binary and retain it under `~/eggsearch-evidence/2026-12-17/agent-trial-r3/`; verify all nine canonical tools, all three aliases, M079/M080/M081 probes, the model-name matrix, and validation repairs with no new defect.
6. **WP6 — Verify, document, record.** Run the canonical gate, re-measure test counts, write the closure record, and update the registry and addendum.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_projection
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib core::warning
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_brief
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tools
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract full_preset_advertisement_is_byte_identical_to_the_pinned_surface
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test tool_surface_live
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `src/mcp/projection/warning_views.rs`, `tests/mcp_projection.rs`; no new dependency.
- `architecture/mcp.md:453` entity-aware dedupe sentence; `docs/test-inventory.md` suite count, focus, and measured totals; closure, registry, addendum.
- Module ratchet: `src/mcp/projection/warning_views.rs` stays at or below 1,600 lines and 80 KB; `tests/mcp_projection.rs` is not a source ceiling.

## Acceptance criteria

1. A structured warning pair differing only in `result_ids` stays two entries, a pair differing only in `source_ids` stays two entries, and an exact pair merges with the summed count and no duplicate fields; each result keeps the first occurrence's order and ids.
2. The same behavior holds for Compact, Standard, and Brief projection; Diagnostic remains byte-identical; `warnings` string/object dedupe is unchanged and never adds a count.
3. M079's provider identity behavior, brief typed warnings, string warnings, and warning codes/severities/actions stay unchanged; focused suites and `make check` exit 0.
4. The advertised surface is byte-identical (61,361 bytes, SHA-256 `eca686137a1ffc46974e565d2d16195af740f0e2b8cecebc94f8427899a50a4f`); no tool, argument, schema property, provider, config key, warning code, or fixture changes.
5. The post-fix r3 trial exercises all nine canonical tools, all three aliases, M079/M080/M081 probes, the model-name matrix, and validation repairs with no new defect; any live variability is recorded rather than converted into a test change.
6. The closure record, registry row, and addendum row read `closed` with accurate evidence; M079 stays `closed` and unmodified; registry and addendum keep `active`, M005 `closed`, and M021 `proposed`.

## Stop conditions

- If preserving result/source ids changes string warnings, warning counts for exact duplicates, or the advertised surface, stop and record the conflict instead of broadening the change.
- If a new warning code, field, or fixture appears necessary, stop: this plan needs no wire or fixture change.
- If the live rerun produces a new tool or model-resolution defect, register it as a separate corrective plan rather than folding it into M082.

## Required closure evidence

- Pre-fix failing projection test log, mutation log with reverted file hashes, focused suite log, canonical gate log with `GATE_EXIT`, advertised-surface bytes/hash, measured test counts, closure record, registry/addendum updates.
- Fresh post-fix trial under `~/eggsearch-evidence/2026-12-17/agent-trial-r3/`, with one JSON per probe carrying probe id, date, version, and egress class, plus the baseline r2 directory retained unchanged.
