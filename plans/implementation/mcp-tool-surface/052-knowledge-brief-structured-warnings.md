# M052 — knowledge_brief Publishes No Machine-Readable Warnings

Status: closed
Date: 2026-12-11
Owner: `knowledge_brief` warning projection
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `8edd2d6` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-137-g8edd2d6`), clean working tree
Predecessor (closed, not reopened): M013 (cross-tool warning shape), M018 (deadline classification), M024 (empty-state truth). This plan adds the typed view those left on the string-only side.
Registered by: the 2026-12-11 agent trial r13; evidence `~/eggsearch-evidence/2026-12-11/trial/TRIAL.md`, probes `kb_live_published.json`, `kb_exact.json`, and `kb_override_unknown.json`.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M052.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: a warning an agent must act on is machine-readable, and a host can branch on its code without parsing prose.
- `plans/001-terminology-and-domain-model.md` §1: one warning fact, one typed code, one rendering.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (keyless deterministic retrieval).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Context. The answers are unchanged; the warning view is the only response shape an agent cannot branch on.

## Current implementation evidence at `8edd2d6`

### A1 — the brief is the only response without `structured_warnings`

`kb_live_published.json` has keys `budget_exhausted`, `coverage`, `deltas`, `model_resolution`, `next_actions`, `not_evidence_of_absence`, `retrieval_summary`, `topic`, `total_payload_chars`, `truncated`, and `warnings`; there is no `structured_warnings`. Its warnings are strings, for example `startpage: [blocked] engine 'startpage' blocked: ...` and `knowledge_brief_index_disabled: ...`.

`docs/codegg-integration.md:1086` says every MCP tool response includes both `structured_warnings` (machine-readable) and the string view. `docs/tool-matrix.md:168` lists object warnings for `web_search`, `repo_search`, `research_search`, `security_search`, and `repo_map`, and says the `fetch` family retains string `warnings` alongside `structured_warnings`; `knowledge_brief` appears in neither sentence. `docs/tool-matrix.md:13` says each non-emitting reason appears as a `knowledge_brief_<reason>: ...` warning but does not say which view carries it.

### A2 — the typed facts exist only as prose

The warning strings mix a provider id, a bracketed class, and a message (`startpage: [blocked] ...`), or a code and a message (`knowledge_brief_index_disabled: ...`). The same response already carries `retrieval_summary.dimensions[]` with typed `absence_kind`, `attempt_outcome`, `error_class`, `provider_id`, and `state`, and `coverage.index_status`/`empty_state_reason`, so the facts are available without parsing the string.

## Objective

1. Every `knowledge_brief` response includes `structured_warnings` built from the same facts as the string warnings, with a stable code, severity, provider ids, message, and recommended action where the fact has one.
2. The string `warnings` view stays, following the `fetch`-family precedent, so no caller breaks.
3. The typed view dedupes by code and provider and counts occurrences, matching the shared projection rule.
4. `docs/tool-matrix.md:168` names `knowledge_brief` in the string-plus-structured sentence, and `docs/codegg-integration.md:1086` is true as written.

## Non-goals

- Do not change the empty-state ladder, the warning strings, the retrieval budget, or the deltas.
- Do not add a new tool, argument, or advertised property.
- Do not add a second warning vocabulary: reuse `AgentWarning` and its codes.

## Options considered

- **Add `structured_warnings` and keep the strings (chosen).** It satisfies the documented machine-readable contract without breaking a caller that reads strings, exactly as the `fetch` family does.
- **Move `warnings` to objects like the other search tools (rejected).** It breaks every `knowledge_brief` caller that reads strings and goes beyond the documented shape.
- **Correct only the documentation (rejected).** The warning facts would still be unreadable to a host that branches on codes, and `docs/codegg-integration.md` would still be false.

## Invariants that cannot regress

- The warning strings keep their current order and text.
- The empty-state reason and the `deltas` are unchanged.
- `structured_warnings` uses the same schema, severity, and dedupe rules as the other tools.
- The advertised surface does not move.

## Expected production changes

- `src/meta/knowledge_delta/execute.rs`: build typed warning facts beside the strings.
- The response type and serialization: add `structured_warnings` (skip only when empty, as the other tools do).
- Tests: warning strings map to typed codes; typed codes cover provider failure, deadline/timeout, index status, derived, unverifiable, and empty state.
- `docs/tool-matrix.md:168` and the `knowledge_brief` row in `docs/tool-matrix.md:13`.

## Migration and compatibility

Additive response field; the strings are unchanged. A host that reads strings keeps working, and a host that reads codes gains the typed view.

## Ordered work packages

1. **WP1 — Typed facts.** Introduce a typed warning list in the brief execution with the code, severity, provider ids, message, and recommended action, and render the existing strings from it.
2. **WP2 — Response field.** Add `structured_warnings` to the brief response and apply the shared dedupe/count rule.
3. **WP3 — Tests.** Assert every string maps to a typed entry; assert codes for `provider_failed`, `deadline_interrupted`/`timed_out`, `index_disabled`, `cutoff_unverifiable_no_timestamp_providers`, `cutoff_derived`, and the empty-state reason; assert the typed view is present on a warning-free response as an empty list or omitted per the shared rule.
4. **WP4 — Docs.** Name `knowledge_brief` in `docs/tool-matrix.md:168` and complete the `:13` sentence; confirm `docs/codegg-integration.md:1086` now holds.
5. **WP5 — Mutation.** Remove the field; observe WP3 fail; revert.
6. **WP6 — Verify and record.** Focused suites, canonical gate, closure record, registry and addendum rows.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta
    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
    RUSTUP_TOOLCHAIN=1.89.0 make check

## Acceptance criteria

1. Every `knowledge_brief` probe carries `structured_warnings` or omits it under the shared empty rule, and each string warning has a typed counterpart.
2. The typed view carries the documented codes and dedupes by code and provider.
3. The string view and the empty-state reason are unchanged.
4. The advertised surface is byte-identical.
5. `make check` exits 0.

## Stop conditions

- If the shared warning type has no code for a brief fact, add the code through the warning-code process rather than inventing a string.
- Do not change any string warning to make the mapping easier.

## Required closure evidence

- A probe with warnings, showing both views side by side, and a warning-free probe.
- The mutation failure and reverted state.
- Focused and gate logs under `~/eggsearch-evidence/2026-12-11/m052/`.
- The closure record plus the registry and addendum rows.
