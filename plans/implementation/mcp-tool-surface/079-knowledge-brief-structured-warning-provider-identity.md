# M079 — Knowledge-brief structured warning collapse preserves provider identity

Status: closed
Date: 2026-12-17
Owner: `knowledge_brief` structured warning collapse
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `0112b7c` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (closed, not reopened): M052 (`plans/closure/mcp-tool-surface/052-status.md`), knowledge-brief structured warnings; M056 (`plans/closure/mcp-tool-surface/056-status.md`), brief typed warning classification. This plan restores M052's stated dedupe rule ('by code and provider') and the shared projection rule without changing the warning strings, codes, or view.
Registered by: the 2026-12-17 live agent trial over `mcp stdio` against `0112b7c`; probe `kb_exact_day` retained under `~/eggsearch-evidence/2026-12-17/agent-trial/probes/kb_exact_day.json` and copied to `~/eggsearch-evidence/2026-12-17/m079/before/`.

Why ready and not proposed: the identity rule is already documented in `architecture/mcp.md:453` (one entry per provider) and `docs/test-inventory.md:238` (by code and provider with an occurrence count), and the shared `WarningAccumulator` and projection `warning_identity` already key by provider ids. No product policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M079.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: an agent must be able to attribute a warning to the provider or source that caused it without parsing prose.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a field keeps its stated meaning; `provider_ids` names every provider responsible for the warning.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. `collapse_warnings` groups by code and message only, so two warnings from different providers with the same code and message become one entry that keeps the first provider's `provider_ids` and a `count` that includes the other providers.

## Current implementation evidence at `0112b7c`

### A1 — the collapse key drops provider and entity ids

- `src/core/warning.rs:1204-1218` (`collapse_warnings`) matches `entry.code == warning.code && entry.message == warning.message`; it keeps the first entry's `provider_ids`, `result_ids`, and `source_ids`, and sets `count` to the accumulated occurrence count.
- `src/core/warning.rs:1148-1153` (`convert_brief_warnings`) converts every brief string warning and immediately calls `collapse_warnings`; `src/core/warning.rs:1098-1106` (`convert_fetch_warnings`) does the same for fetch strings, and `assemble_fetch_warnings` collapses the combined list at `src/core/warning.rs:1254`.
- `src/meta/knowledge_delta/execute.rs:286-296` builds one string per provider warning as `{provider_id}: {message}`, with the budget suffix appended for `[timeout]` and `request_deadline_exceeded:` messages. `brief_warning` at `src/core/warning.rs:1156-1190` parses the provider prefix and turns `[timeout]` into code `provider_timeout` with message `provider timed out; ...` and `provider_ids: [prefix]`.
- The retained 2026-12-17 live probe `kb_exact_day` records 11 string warnings, including `brave: [timeout] provider timed out; aggregate budget ...`, `duckduckgo: [timeout] provider timed out; ...`, and `yahoo: [timeout] provider timed out; ...`. Its `structured_warnings` carries one `provider_timeout` entry with `count: 3` and `provider_ids: [brave]`; duckduckgo and yahoo disappear from the typed view. Probe `kb_related_disabled` shows the same collapse.
- `src/core/warning.rs:930-995` (`WarningAccumulator`) already uses a dedup key of `(code, sorted provider_ids, sorted result_ids, sorted source_ids)`, and `src/mcp/projection/warning_views.rs:3-58` keys structured warnings by `(code, sorted provider_ids, message)`; both keep provider identity. `architecture/mcp.md:453` says a repeated fact collapses to one entry per provider, with the occurrence `count` on the structured warning; `docs/test-inventory.md:238` says the structured view deduplicates by code and provider with an occurrence count.
- M052's closure criterion 2 claimed the typed view dedupes by code and provider (`plans/closure/mcp-tool-surface/052-status.md:32`), while M056's plan (`plans/implementation/mcp-tool-surface/056-brief-typed-warning-classification-truth.md:92`) restated it as by code and message and did not change the function.

### A2 — why earlier verification did not catch it

- `src/core/warning/tests.rs:704-709` (`convert_brief_warnings_collapses_identical_facts_with_a_count`) collapses two copies of one producer string, which has no provider id; it never supplies two providers with the same code and message.
- `tests/knowledge_delta_brief.rs` checks that typed warning counts sum to the string warning count (`the_brief_publishes_typed_warnings_beside_the_strings`), so one entry with `count: 3` satisfies the sum while losing provider attribution. No test reads `provider_ids` across two providers with matching messages.
- M060 and M056 tested code classification, not entity attribution; the shared `WarningAccumulator` tests pin provider preservation, but `collapse_warnings` was never routed through that accumulator.

## Objective

1. Make `collapse_warnings` treat two warnings as identical only when they share `code`, `message`, and the sorted entity sets `provider_ids`, `result_ids`, and `source_ids`. Keep the first occurrence's order and fields; when an identity matches, add the incoming warning's `count.unwrap_or(1)` to the existing count (starting from `unwrap_or(1)`), publishing `count` only when it is greater than one.
2. Distinct providers with the same code and message stay separate entries, each with its own `provider_ids`; repeated warnings from one provider and one message still collapse to one entry with an occurrence count.
3. Update the `collapse_warnings` doc comment, add unit tests for provider, result-id, and source-id identity and count accumulation, add a brief-level integration test with two failing timeout providers, and keep the string warnings, codes, severities, actions, order, and empty-state ladder unchanged.
4. Preserve the advertised MCP surface byte-for-byte and keep `src/core/warning.rs` under its ordinary 1,600-line / 80 KB ceiling.

## Non-goals

- Do not change any producer warning string, its insertion order, `WarningCode`, severity, or recommended action.
- Do not change `WarningAccumulator`, `convert_fetch_warnings` mapping tables, `brief_warning` parsing, `warning_short_form`, or the MCP projection dedupe in `warning_views.rs`.
- Do not change the string `warnings` view or add a count to it; do not make diagnostic raw repetition a target.
- Do not change the empty-state ladder, `no_temporal_claim`, coverage accounting, retrieval budget, deltas, or `retain` behavior.
- Do not add a `WarningCode`, tool, argument, schema property, provider, config key, fixture, or new test dependency.
- Do not edit the closed M052 or M056 plans or closure records; this plan records the conflict with M056's code-and-message sentence and supersedes it only for the code contract.

## Invariants that cannot regress

- Every string warning stays byte-identical and in insertion order; a string that converts to a typed code keeps the code's message and severity.
- `structured_warnings` stays always present and mirrors the string facts; the sum of structured `count` values still equals the number of string warnings where each string maps to one fact.
- Identical warnings from one provider and one message collapse to one entry with the occurrence count; `count` is omitted for one occurrence.
- Warnings with different provider ids, result ids, or source ids never merge, and no entry loses or invents a provider id.
- Fetch warning assembly, projection warning dedupe, and the advertised surface stay unchanged; `make check` exits 0.

## Expected production changes

- `src/core/warning.rs`: add a small identity comparison inside `collapse_warnings` that compares code, message, and sorted `provider_ids`/`result_ids`/`source_ids`; accumulate counts with saturating addition; update the doc comment to state the entity-aware identity and per-provider rule.
- `src/core/warning/tests.rs`: add `convert_brief_warnings_preserves_distinct_provider_timeouts` (three provider-prefixed timeout strings become three entries with brave, duckduckgo, and yahoo), extend the identical-fact test to assert the count, and add a `collapse_warnings` test that different `result_ids` or `source_ids` do not collapse and that pre-counted duplicates add their counts.
- `tests/knowledge_delta_brief.rs`: add `brief_structured_warnings_keep_provider_identity_for_matching_failures` with two `MockEngine::failure` timeout engines named `brave` and `duckduckgo`; assert two `provider_timeout` structured entries, each with its own `provider_ids` and no `count`, beside the two provider-prefixed string warnings.
- `architecture/mcp.md:453` and `docs/test-inventory.md:238`: keep the existing per-provider sentence accurate; adjust only if the entity-id qualification needs stating.
- `docs/test-inventory.md`: update measured totals and the `knowledge_delta_brief` suite count after the tests are added.
- `plans/closure/mcp-tool-surface/079-status.md`, `plans/registry.md`, and `plans/subsystems/mcp-tool-surface-corrective-addendum.md`.

## Migration and compatibility

No request, response field, schema, warning code, or tool changes. A host that previously read one collapsed `provider_timeout` entry with a count now reads one entry per provider, which is the documented M052 and `architecture/mcp.md:453` contract; the string view is unchanged, and the count total is unchanged. No config migration, provider change, or fixture re-pin is needed.

## Ordered work packages

1. **WP1 — Regress.** Add the unit and brief integration tests; on the pre-fix tree confirm the provider-timeout unit test fails with one entry carrying only brave, and retain the log.
2. **WP2 — Identity fix.** Change `collapse_warnings` to compare code, message, and sorted provider/result/source ids and to add incoming counts; update its doc comment.
3. **WP3 — Focused suites.** Run the warning unit tests, `knowledge_delta_brief`, `mcp_projection`, `mcp_tools`, the `mcp_tool_contract` surface pin, `tool_surface_live`, and `static_guards`; confirm the string warnings and total typed count are unchanged.
4. **WP4 — Mutation.** Restore the code+message comparison; confirm the new unit and integration tests fail; revert byte-identically and retain hashes plus the log.
5. **WP5 — Live probe.** Re-run the `kb_exact_day` and `kb_related_disabled` probes over `mcp stdio` with the same client and config and retain the after JSON under `~/eggsearch-evidence/2026-12-17/m079/after/`; check every `provider_timeout` structured entry's `provider_ids` against the string warnings and that no entry with a `count` names one provider while covering another provider's message.
6. **WP6 — Verify, document, record.** Run the canonical gate, update measured counts, write the closure record, and update the registry and addendum.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib core::warning
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_brief
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_projection
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tools
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract full_preset_advertisement_is_byte_identical_to_the_pinned_surface
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test tool_surface_live
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `src/core/warning.rs`, `src/core/warning/tests.rs`, `tests/knowledge_delta_brief.rs`; no new dependency.
- `architecture/mcp.md:453` if the entity-id qualification needs stating; `docs/test-inventory.md` measured counts and `knowledge_delta_brief` focus; closure, registry, addendum.
- Module ratchet: `src/core/warning.rs` stays at or below 1,600 lines and 80 KB; `tests/knowledge_delta_brief.rs` is not a source ceiling.

## Acceptance criteria

1. `collapse_warnings` keeps separate entries when `provider_ids`, `result_ids`, or `source_ids` differ, keeping the first occurrence order; identical entity sets collapse with the sum of counts; one occurrence omits `count`.
2. Three provider-prefixed timeout strings with the same message convert to three `provider_timeout` entries, each naming its own provider (brave, duckduckgo, yahoo) and no `count`.
3. The brief integration test with two timeout engines returns two `provider_timeout` structured entries, one per provider, beside the two provider-prefixed string warnings; the string warnings, severities, and actions are unchanged.
4. The post-fix retained live probe `kb_exact_day` shows structured `provider_timeout` entries whose provider ids cover the provider-prefixed string warnings, with no entry that carries a count while naming only one provider for another provider's message; `kb_related_disabled` is rechecked the same way.
5. New tests fail on the pre-fix tree and against the restored code+message mutation; focused suites and `make check` exit 0; the advertised surface is byte-identical; `src/core/warning.rs` stays within its ratchet; no tool, argument, schema, provider, config key, warning code, or fixture changes.
6. The closure record, registry row, and addendum row read `closed` with accurate evidence; M052 and M056 stay `closed` and unmodified; registry and addendum keep `active`, M005 `closed`, and M021 `proposed`.

## Stop conditions

- If preserving provider identity changes the string warning view, the empty-state ladder, or the advertised surface, stop and record the conflict instead of broadening the change.
- If a new `WarningCode` or a fixture re-pin appears necessary, stop: this plan needs no new code or fixture.
- If the live rerun does not reproduce three provider timeouts, record the observed provider set and rely on the deterministic unit and integration tests; do not edit a test to match a timing-dependent set.

## Required closure evidence

- Pre-fix and post-fix probe JSON for `kb_exact_day` and `kb_related_disabled` under `~/eggsearch-evidence/2026-12-17/m079/{before,after}/`, each retaining probe id, date, version, and egress class.
- Focused test log, mutation log with reverted file hashes, canonical gate log with `GATE_EXIT`, measured test counts, closure record, and the registry/addendum updates.
