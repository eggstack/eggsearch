# M063 — Local Workspace Warnings Publish as `unknown_warning`

Status: closed
Date: 2026-12-14
Owner: typed warning classification for `repo_search` local-workspace warnings
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `ec59899` on `release/v0.4.5` (`eggsearch 0.4.5`), dirty working tree with the 15 uncommitted M005 files
Predecessor (closed, not reopened): M010 (`plans/closure/mcp-tool-surface/010-status.md`) and M060 (`plans/closure/mcp-tool-surface/060-status.md`). M060 established prefix-stripped structured messages and a producer-prefix guard for `web_search_excerpts_unavailable`; this plan extends the same rule to the two local-workspace producer strings without changing the web-search table.
Registered by: the 2026-12-14 agent trial over `mcp stdio`; evidence `~/eggsearch-evidence/2026-12-14/agent-trial/TRIAL.md` and probe `default-probes/repo_search_local.json`.

Why ready and not proposed: the producer strings and their provider id are fixed in `src/meta/adapter/repo.rs`, and the warning taxonomy already uses typed wire codes in the same response shape. Mapping two known producer prefixes to typed codes with warning severity is a correction, not a vocabulary policy decision.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M063.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: a typed warning names the fact it reports and carries a useful next action.
- `plans/001-terminology-and-domain-model.md` §§1, 3: local workspace availability and a completed no-match search are distinct facts from an unclassified warning.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. The structured warning channel claims the local-workspace warning is unclassified while its own prefix and provider id identify the fact, and the no-match producer has no mapped code at all.

## Current implementation evidence at `ec59899`

### A1 — the probe

`repo_search_local` calls `repo_search` with `include_local: true` under a configuration with no enabled local workspace backend. The call succeeds (33,413 characters) and its raw `warnings` includes the object:

- `message: "local_workspace_unavailable: no enabled local workspace backend; configure [local] enabled and roots to search the working tree"`
- `provider_id: "local_workspace"`

The same response's `structured_warnings` contains:

    {"code":"unknown_warning","message":"local_workspace_unavailable: no enabled local workspace backend; configure [local] enabled and roots to search the working tree","provider_ids":["local_workspace"],"recommended_action":"Unclassified warning; review the original message for details.","severity":"warning"}

The response therefore publishes an incomplete classification and a generic action while the prefix already names the exact condition.

### A2 — the producer strings and missing mapping

- `src/meta/adapter/repo.rs:276` produces `local_search_completed_no_matches: Local workspace search completed without matching files.`
- `src/meta/adapter/repo.rs:314` produces `local_workspace_unavailable: no enabled local workspace backend; configure [local] enabled and roots to search the working tree`.
- `src/core/warning/prefixes.rs:7-80` tables `local_repo_match`, `local_repo_dirty`, `local_repo_state_unknown`, `local_repo_timeout`, and `local_repo_truncated` only; neither new prefix is present.
- `src/core/warning.rs` defines the local warning variants for those five cases and no variant for local-workspace unavailability or a local no-match completion.
- `src/core/warning/tests.rs` pins the exhaustive warning variant count at 94.
- `tests/schema_identity_registry.rs:1073` pins the wire codes; `tests/mcp_tool_contract.rs:1427 requested_local_search_warns_when_default_setup_has_no_backend` and `:1448 search_tools_publish_provider_message_warning_objects` exercise the local warning objects but do not require typed structured codes.
- The M060 producer-prefix guard scans only quoted `web_search_` literals in `src/meta/adapter/web.rs`; it does not read `src/meta/adapter/repo.rs`.

### A3 — the docs contract

`docs/features.md:70`, `docs/config.md:565`, `docs/tool-matrix.md:10`, and `architecture/local-workspace.md:95` describe the local-workspace warning behavior and the typed warning channel. They currently name the raw condition text without requiring a typed code.

### A4 — why M060's verification did not catch it

M060 was scoped to the `web_search` excerpt warning and to `src/meta/adapter/web.rs`. Its source guard was written against that producer file, its exhaustive count stopped at 94, and no local-workspace probe asserted `structured_warnings[].code`. The response-level warnings stayed valid strings, so M010's local-workspace behavior tests passed unchanged.

## Objective

1. Add typed wire codes `local_workspace_unavailable` and `local_search_completed_no_matches` with `severity: "warning"` and dedicated non-generic `recommended_action` text naming the local-workspace configuration/search condition.
2. Add both prefixes to the warning prefix table and map them to the new variants; strip the leading typed prefix from the structured `message` under the M060 rule while preserving the provider explanation.
3. Preserve the raw string `warnings` entries and their `provider_id` / `provider_ids` exactly.
4. Increase the exhaustive warning variant count from 94 to 96 and update the wire-code and response-contract pins.
5. Extend the producer-prefix guard to every quoted `SearchWarning::new` prefix literal in `src/meta/adapter/repo.rs`, so a newly added local prefix cannot silently become `unknown_warning`.
6. Update the four local-workspace warning references; no advertised tool or argument changes.

## Non-goals

- Do not add warning codes beyond these two.
- Do not change local workspace discovery, configured roots, matching, or the error behavior when no backend exists.
- Do not change the five existing `local_repo_*` codes or their actions.
- Do not remove or rename the raw string `warnings` channel.
- Do not change the advertised surface.

## Invariants that cannot regress

- An unknown producer prefix still maps to `unknown_warning` with the generic action.
- Existing `local_repo_match`, `local_repo_dirty`, `local_repo_state_unknown`, `local_repo_timeout`, and `local_repo_truncated` mappings, severity, and messages are unchanged.
- Raw string warnings keep `local_workspace_unavailable: ...` and `local_search_completed_no_matches: ...` in full.
- `provider_ids` remains `["local_workspace"]` for these warnings.
- `severity` stays `warning`; structured messages drop only the typed prefix and keep the diagnostic explanation.
- `repo_search` success shape and the advertised surface are unchanged.

## Expected production changes

- `src/core/warning.rs`: add both variants, wire-code strings, severity, recommended actions, and prefix mapping.
- `src/core/warning/prefixes.rs`: table the two producer prefixes.
- Tests: `src/core/warning/tests.rs` (exhaustive count 96 and per-code behavior), `tests/schema_identity_registry.rs:1073`, `tests/mcp_tool_contract.rs:1427,1448`, and the local-workspace integration coverage.
- The M060 producer-prefix guard: extend it to `src/meta/adapter/repo.rs` `SearchWarning::new` literals.
- Docs: `docs/features.md:70`, `docs/config.md:565`, `docs/tool-matrix.md:10`, `architecture/local-workspace.md:95`.

## Migration and compatibility

Additive typed codes for the structured warning channel; raw strings and provider ids are unchanged. A caller matching `unknown_warning` for local workspace warnings must switch to the specific codes, which is the repair this plan delivers. No tool, argument, or response field is added.

## Ordered work packages

1. **WP1 — Reproduce and pin.** Add a failing assertion that `repo_search_local` emits `unknown_warning` today for both local-workspace producer strings.
2. **WP2 — Vocabulary.** Add the two variants, wire strings, actions, and prefix table entries; strip the typed prefix in the structured message.
3. **WP3 — Guard.** Extend the producer-prefix guard to `src/meta/adapter/repo.rs` and raise the exhaustive count to 96.
4. **WP4 — Tests.** Update schema/contract pins and add both warning cases, including raw string preservation and unknown-prefix fallback.
5. **WP5 — Docs.** Update the four references.
6. **WP6 — Mutation.** Remove one prefix-table entry; observe the guard and focused test fail; revert.
7. **WP7 — Verify and record.** Focused suites, `make check`, closure and registry/addendum rows under `~/eggsearch-evidence/2026-12-14/m063/`.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib core::warning
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test schema_identity_registry
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- Extend the M060 producer-prefix guard to `src/meta/adapter/repo.rs` `SearchWarning::new` literals.
- `docs/features.md:70`; `docs/config.md:565`; `docs/tool-matrix.md:10`; `architecture/local-workspace.md:95`.
- `docs/test-inventory.md` when suite counts move; advertised-surface tests must confirm no byte change.

## Acceptance criteria

1. `repo_search_local` reports `structured_warnings[0].code == "local_workspace_unavailable"`, `severity: "warning"`, a dedicated action, prefix-stripped message, and `provider_ids: ["local_workspace"]`.
2. A local search completing with no matches reports `local_search_completed_no_matches` with its own dedicated action and prefix-stripped message.
3. Raw `warnings` strings and provider ids are unchanged.
4. An unknown producer prefix still yields `unknown_warning`.
5. The exhaustive variant count is 96, the `repo.rs` producer guard fails if a quoted prefix is untabled, and `make check` exits 0.
6. The advertised surface is byte-identical.

## Stop conditions

- If `local_search_completed_no_matches` is not in fact emitted on the reachable adapter path, still table and test it against the producer literal and record the reachability evidence; do not delete the producer string.
- If stripping the prefix would drop an identifier or path a caller needs, keep that fact in the message; only the exact typed prefix is removed.
- If another local-workspace producer literal is found outside `repo.rs`, include it in the same audit rather than widening the guard silently.

## Required closure evidence

- Before/after `repo_search_local` probe plus a direct no-match local workspace probe.
- Structured and raw warning payloads, exhaustive count, producer-guard failure on mutation, focused and `make check` logs under `~/eggsearch-evidence/2026-12-14/m063/`.
- Closure record `plans/closure/mcp-tool-surface/063-status.md` plus the registry and addendum rows.