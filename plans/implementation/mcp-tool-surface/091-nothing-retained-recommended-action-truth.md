# M091 — Nothing-retained recommended action truth

Status: closed
Date: 2026-12-23
Owner: `nothing_retained` warning recommended action
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `53a31e3646abc1e5b6dfffe5eb6a1895a4af3982` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (corrective to M052 and M056, not reopened): M052 (`plans/implementation/mcp-tool-surface/052-knowledge-brief-structured-warnings.md`; closure `plans/closure/mcp-tool-surface/052-status.md`) and M056 (`plans/implementation/mcp-tool-surface/056-knowledge-brief-typed-warning-classification-truth.md`; closure `plans/closure/mcp-tool-surface/056-status.md`), which publish the structured warning view and typed classification this recommendation rides.
Registered by: the 2026-12-23 agent trial at `53a31e3`; trial report `~/eggsearch-evidence/2026-12-23/agent-trial/TRIAL.md` and probes `kb/live-probes/kb_retain_again.json` and `kb/live-probes/kb_seed_hn.json`.

Why ready and not proposed: `docs/tool-matrix.md:175` states that every structured warning carries a `recommended_action`. The live probes both sent `refresh: "live"` with `retain: true`, and the warning told the caller to retry with `refresh=live` so live candidates can be written. The advice is factually impossible to satisfy and contradicts both the call and the documented retain rules. Stating the actual write conditions and pointing at `retain.skipped_reasons` is a truth correction, not a policy choice.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M091.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: an agent receives truthful, bounded recovery guidance.
- `plans/001-terminology-and-domain-model.md` §§1 and 3: warnings, recommended actions, and retained evidence keep their stated meanings.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, and 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. The default `recommended_action` for `WarningCode::NothingRetained` tells every caller to retry a live retain with `refresh=live`, including calls that already used `refresh: live` and calls that wrote nothing because no cutoff resolved, no delta was selected, every delta was skipped, or a bounded source fetch failed.

## Current implementation evidence at `53a31e3`

- `src/core/warning.rs:571` defines `WarningCode::NothingRetained => Some("Retry the retain call with refresh=live so live candidates can be written.")`.
- `AgentWarning::new` (`src/core/warning.rs:826-845`) copies `code.default_recommended_action()` into every structured warning, and `convert_brief_warnings` maps `knowledge_brief_nothing_retained` to `WarningCode::NothingRetained`.
- `src/meta/knowledge_delta/execute.rs:691` emits `knowledge_brief_nothing_retained: no index record was written; {reason}` when the retain plan retained zero records, with reason selected by `nothing_retained_reason` in `src/meta/knowledge_delta/retain.rs:10-68` (`no delta candidate was selected`, `a bounded source fetch failed before any delta candidate could be retained`, or `every selected delta was skipped ({counts})`).
- Retain writes only a delta that is not expanded, whose provenance is `live_checked`, that is indexable/cacheable, and whose `date_source` is `provider_index` (`src/meta/knowledge_delta/retain.rs:45-62,85-100`).
- Live probes at `53a31e3`: `kb_retain_again` (`{"refresh":"live","retain":true,"topic":"Rust","max_items":2}`) and `kb_seed_hn` (`{"refresh":"live","retain":true,"topic":"Rust","max_items":3}`) both returned `retain: {requested:true, retained:0, skipped:0, skipped_reasons:{}}` and structured warning `{code:"nothing_retained", message:"no index record was written; no delta candidate was selected", recommended_action:"Retry the retain call with refresh=live so live candidates can be written."}`. Both calls were already live.

## Why original verification did not catch it

- `src/core/warning/tests.rs:630-660` asserts only `recommended_action.is_some()` for every brief code family; `src/core/warning/tests.rs:788` checks severity, not the action.
- `tests/knowledge_delta_brief.rs:2389,2548,3635,3691,3745,3843,3896` assert the string `knowledge_brief_nothing_retained:` or the retain reason, never the `structured_warnings[].recommended_action`.
- No regression exercised a live retain that wrote nothing or inspected the recommendation's consistency with the request.

## Non-goals

- No change to warning codes, message text, string prefixes, severity, warning shape, warning views, retain skip rules, skip reason names, retain response fields, request fields, or advertised schema.
- No change to the other `WarningCode` default recommendations.
- No reopening of M052, M056, M085, or any other closed milestone.

## Invariants that cannot regress

- `knowledge_brief_nothing_retained` message, `retain.skipped_reasons`, retain counts, and the typed `nothing_retained` code stay unchanged.
- Every structured warning still carries a non-empty `recommended_action`; the other warning actions stay unchanged.
- Advertised `tools/list` bytes, schema pins, and contracts stay byte-identical.
- Retain continues to write only cacheable, live-checked, non-expanded, provider-index-dated deltas.

## Expected production changes

1. `src/core/warning.rs`: replace the `NothingRetained` default recommendation with a neutral, truthful action that states the write conditions and points at the retain report, for example `Read retain.skipped_reasons and the returned deltas; only cacheable, live-checked, non-expanded deltas dated by a provider index are written.`
2. `src/core/warning/tests.rs`: add a unit test asserting the `NothingRetained` recommendation names `retain.skipped_reasons`, names the cacheable/live-checked/non-expanded/provider-index conditions, and does not contain `refresh=live`; keep the existing severity and mapping tests.
3. `tests/knowledge_delta_brief.rs`: add a live-retain regression that sends `refresh: live` with `retain: true` and no resolved cutoff, then asserts `retain.retained == 0`, the string `knowledge_brief_nothing_retained`, and the typed `nothing_retained` warning whose `recommended_action` does not contain `refresh=live` and names the actual write rule. Assert the already-live request is visible in the test so a future `refresh=index` shortening cannot make the test vacuous.
4. Documentation: `docs/tool-matrix.md:175` and `docs/config.md:846-856` already describe `retain.skipped_reasons` and the typed warning contract; update them only if a sentence states the old recommendation. `docs/test-inventory.md` updates the affected suite counts.

## Work packages

1. **WP1 — Pre-fix regressions.** Add the unit and live-retain regressions; run before the recommendation fix and retain the failures.
2. **WP2 — Recommendation fix.** Replace the `NothingRetained` default recommendation; keep every other action, code, message, and warning shape unchanged.
3. **WP3 — Focused suites.** Run `knowledge_delta_brief`, `knowledge_delta_catalog`, `knowledge_delta_quality`, `knowledge_delta_index`, `knowledge_delta_discovery`, `mcp_tool_contract`, `mcp_schema_slimming`, `static_guards`, `cargo fmt --check`, planning consistency, and the canonical gate.
4. **WP4 — Mutation.** Restore the old recommendation string, confirm the new regressions fail, restore the fix byte-identically, and retain hashes and logs.
5. **WP5 — Docs, records, gate.** Update `docs/test-inventory.md` if counts changed, registry/addendum, write the closure record, commit implementation, then close and run the closing gate.
6. **WP6 — Live re-run.** Build the fixed binary and re-run `plan_kb_live.json` (including `kb_retain_again` and `kb_seed_hn`) under `~/eggsearch-evidence/2026-12-23/m091/`; verify the structured `nothing_retained` action is neutral and does not mention `refresh=live`, retain counts and skip reasons are unchanged, and the model-name matrix is unchanged. Retain probe id, date, version, and egress class in every probe file.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_brief
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_catalog
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_quality
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_index
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_discovery
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_schema_slimming
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo fmt --check
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `docs/test-inventory.md` test counts and suite descriptions.
- Closure record `plans/closure/mcp-tool-surface/091-status.md`, registry row/control cell, and addendum status/date/Revised paragraph/table row.
- Advertised surface stays byte-identical; no schema pins move.

## Acceptance criteria

1. A live retain with `refresh: live`, `retain: true`, and no resolved cutoff returns the unchanged `nothing_retained` message and a `recommended_action` that does not mention `refresh=live`, names `retain.skipped_reasons`, and states the cacheable/live-checked/non-expanded/provider-index write rule; every other warning action and all warning shapes stay unchanged.
2. Pre-fix regressions fail; post-fix focused suites and `make check` exit 0; the mutation fails and restores byte-identically; live probes show the corrected recommendation with unchanged retain counts, skip reasons, model-name parity, and advertised surface.
3. Planning consistency prints `planning-consistency: ok`; docs and test inventory are accurate; closure evidence is retained under `~/eggsearch-evidence/2026-12-23/m091/`.

## Stop conditions

- If any code, test, or doc requires a new warning code, message, field, or outcome to fix the action, stop and reconcile.
- If another warning's action or shape moves, or the advertised surface changes, stop.
- If a live retain that wrote nothing has a reason the new action cannot describe truthfully, stop and register a separate corrective.
- If a fresh live probe finds a new defect, register a separate corrective plan.

## Required closure evidence

- Pre-fix failing regression logs, mutation log with restored hashes, focused suite logs, canonical gate log ending `GATE_EXIT: 0`, measured test counts, `planning-consistency: ok`, and fresh live probes under `~/eggsearch-evidence/2026-12-23/m091/` carrying probe id, date, version, and egress class.
