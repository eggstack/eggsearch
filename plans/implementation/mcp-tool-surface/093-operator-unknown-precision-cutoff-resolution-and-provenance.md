# M093 — Operator unknown-precision cutoff resolution and provenance

Status: closed
Date: 2026-12-23
Owner: operator `precision = "unknown"` cutoff resolution, disposition, and warning wording
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `53a31e3646abc1e5b6dfffe5eb6a1895a4af3982` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (corrective to M050, M064, M080, and M090, not reopened): M050 (`plans/implementation/mcp-tool-surface/050-undated-caller-cutoff-resolution-truth.md`; closure `plans/closure/mcp-tool-surface/050-status.md`), M064 (`plans/implementation/mcp-tool-surface/064-knowledge-brief-cutoff-wire-and-near-miss-repair-truth.md`, resolved by the operator cutoff path), M080 (`plans/implementation/mcp-tool-surface/080-undated-caller-cutoff-empty-state-priority.md`; closure `plans/closure/mcp-tool-surface/080-status.md`), and M090 (`plans/implementation/mcp-tool-surface/090-cutoff-date-year-range-strictness-and-record-reconciliation.md`; closure `plans/closure/mcp-tool-surface/090-status.md`), which define caller unknown cutoffs, empty-state priority, operator validation, and year ranges.
Registered by: the 2026-12-23 agent trial at `53a31e3`; trial report `~/eggsearch-evidence/2026-12-23/agent-trial/TRIAL.md`, config `kb/operator.toml`, and probe `kb/operator-probes/op_unknown_precision_model.json`.

Why ready and not proposed: `docs/knowledge-delta-cutoffs.md:113-160` and `docs/config.md:780-800` treat operator cutoffs as validated declared cutoffs that keep precedence over bundled rows. Config validation explicitly permits `precision: unknown` and `resolve_cutoff` returns `Option<ResolvedCutoff>`; silently dropping a valid operator declaration and telling the caller to supply `cutoff_override` contradicts both the config contract and the declared unknown-cutoff semantics. Resolving it as an operator-declared unknown cutoff with its own disposition preserves the existing no-temporal-claim rules and matches the caller-override arm.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M093.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: an agent receives honest cutoff provenance and empty-state guidance.
- `plans/001-terminology-and-domain-model.md` §§1 and 3: cutoff origins, precision, and no-temporal-claim states keep their stated meanings.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, and 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0020 (model cutoff resolution).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. `KnowledgeDeltaSection::validate` accepts an operator entry with `precision = "unknown"` and any `date`, but `resolve_cutoff_with_facts` calls `parse_calendar_date(&entry.date, precision)?`, which returns `None` for `DatePrecision::Unknown`, so the operator declaration resolves nothing. `model_resolution` then reports `origin: "unknown"`, no disposition, no source, no `verified_at`, and the generic `no_cutoff_resolved` warning. If it did resolve, `unknown_precision_resolution` hardcodes `cutoff_disposition: "caller_declared_unknown"`, and both unknown-cutoff warnings say "the caller declared".

## Current implementation evidence at `53a31e3`

- `src/core/knowledge_delta.rs:289-299` `parse_calendar_date` returns `None` for `DatePrecision::Unknown`; `parse_caller_override` (`:1306-1350`) builds `CalendarDate { year: 0, month: None, day: None, precision: Unknown }` directly.
- `src/core/knowledge_delta.rs:377-386` defines `OperatorCutoff { date, precision, source, verified_at }`; `:438-467` `KnowledgeDeltaSection::validate` skips the date check when `precision == Unknown` and requires non-empty model and source; `:1076-1105` `resolve_cutoff_with_facts` operator branch parses precision then calls `parse_calendar_date(&entry.date, precision)?` and returns `ResolvedCutoff` with `origin: CutoffOrigin::Operator`, `basis: Published`, `confidence: Unknown`.
- `src/core/knowledge_delta.rs:110` defines `CUTOFF_DISPOSITION_CALLER_DECLARED_UNKNOWN`; `src/meta/knowledge_delta/execute/resolution.rs:4-40` `unknown_precision_resolution` hardcodes `cutoff_disposition`, and `:113` routes every `cutoff.date.precision == DatePrecision::Unknown` there.
- `src/meta/knowledge_delta/execute.rs:1058-1078` `cutoff_unverifiable_warning` unknown arm says `"the caller declared an unknown cutoff (origin: {}) ..."`; `:1091-1101` `empty_state_warning` unknown arm says `"the caller declared a cutoff with precision: unknown, ..."`.
- Live probe `kb/operator-probes/op_unknown_precision_model.json` with `kb/operator.toml` entry `unknown-precision-model` (`date = ""`, `precision = "unknown"`, `source = "trial operator unknown"`, `verified_at = "2026-12-16"`) returned `model_resolution: {"model_id":null,"supplied_model_id":"unknown-precision-model","status":"unknown","origin":"unknown","provider_official":false,"catalog_as_of":"2026-12-01"}`, no `cutoff_disposition`, no `source`, no `verified_at`, and `empty_state_reason: no_cutoff_resolved` with `knowledge_brief_no_cutoff_resolved` telling the caller to pass `cutoff_override`.
- Contrast: caller unknown override probe `kb/index-probes/kbm_override_unknown.json` returns `status: "unknown"`, `cutoff_disposition: "caller_declared_unknown"`, `origin: "caller_override"`, `precision: "unknown"`, `source: "trial"`, no `cutoff_date`, and the caller-declared warning.

## Why original verification did not catch it

- `src/meta/knowledge_delta/execute/caller_cutoff_tests.rs` covers only `CallerOverride` unknown cutoffs; no test resolves an operator `unknown` entry.
- `tests/config_validation.rs:1506-1565` validates and resolves operator day/month/year entries but no `precision = "unknown"` entry.
- `tests/knowledge_delta_catalog.rs:160-180` checks that an operator day override precedes the bundled snapshot, not the undated-but-declared operator case.
- No test asserts origin-aware disposition or warning wording.

## Non-goals

- No change to caller-override behavior, messages, disposition, or precedence; the caller override still wins over an operator entry.
- No change to date spelling, precision enum, year range, trim policy, validation error messages, or the rejected operator date cases.
- No change to the operator entry's shape, config keys, catalog, derived-cutoff ladder, `cutoff_basis`/`confidence` addition under `upper_bound`, or suppression under `published_only`.
- No change to advertised schema, tool descriptions, or response keys beyond the new disposition value; no reopening of M050, M064, M080, or M090.

## Invariants that cannot regress

- Caller override precedence, unknown-precision resolution, `caller_declared_unknown`, no `cutoff_date`, `no_temporal_claim: true`, and the caller warning text stay unchanged.
- Operator dated entries still validate, resolve with `origin: operator`, preserve `source`/`verified_at`, and keep `basis: published`/`confidence: unknown` under `upper_bound` and suppressed `cutoff_basis`/`confidence` under `published_only`.
- Operator unknown entries resolve with `origin: operator`, `precision: unknown`, no `cutoff_date`, preserved `source` and `verified_at`, `status: unknown`, `cutoff_disposition: operator_declared_unknown`, `empty_state_reason: no_cutoff_resolved`, `no_temporal_claim: true`, and no dated comparison; `cutoff_basis: published`/`confidence: unknown` appear only under `upper_bound`.
- Invalid operator dates still fail closed with the existing config error; advertised bytes stay unchanged.

## Expected production changes

1. `src/core/knowledge_delta.rs`: add `CUTOFF_DISPOSITION_OPERATOR_DECLARED_UNKNOWN: &str = "operator_declared_unknown"`; in `resolve_cutoff_with_facts`'s operator branch, when `precision == DatePrecision::Unknown` construct `CalendarDate { year: 0, month: None, day: None, precision: Unknown }` without parsing `entry.date` and return `Some(ResolvedCutoff { date, source: entry.source.clone(), source_url: None, verified_at: entry.verified_at.clone(), origin: CutoffOrigin::Operator, reason: None, basis: CutoffBasis::Published, confidence: CutoffConfidence::Unknown, derivation: None })`. Keep validation, error messages, and all dated operator behavior unchanged.
2. `src/meta/knowledge_delta/execute/resolution.rs`: in `unknown_precision_resolution`, choose `CUTOFF_DISPOSITION_OPERATOR_DECLARED_UNKNOWN` when `cutoff.origin == CutoffOrigin::Operator` and the existing caller constant otherwise; the rest of the response keeps `source`, `verified_at`, `origin`, no `cutoff_date`, and the `upper_bound` `cutoff_basis`/`confidence` rule.
3. `src/meta/knowledge_delta/execute.rs`: make the unknown-precision arms in `cutoff_unverifiable_warning` and `empty_state_warning` origin-aware so an operator declaration says "the operator declared ..." and a caller override keeps "the caller declared ..."; all other branches stay byte-identical.
4. Tests: add `src/meta/knowledge_delta/execute/operator_cutoff_tests.rs` (declare under `#[cfg(test)]` in `execute.rs`) covering operator unknown resolution, disposition, origin, source, verified_at, `upper_bound` basis/confidence, `published_only` suppression, `empty_state_reason`, and operator vs caller warning wording; extend `tests/knowledge_delta_catalog.rs` to prove `resolve_cutoff` returns `Some` with `CutoffOrigin::Operator` and `DatePrecision::Unknown` and that a caller override still wins; extend `tests/config_validation.rs:1506` to validate and resolve an operator `precision = "unknown"` entry with empty date and preserved source/`verified_at`; keep the existing reject list unchanged.
5. Documentation: `docs/config.md:780-800`, `docs/knowledge-delta-cutoffs.md:113-160`, and `docs/tool-matrix.md:13` state that an operator entry with `precision = "unknown"` resolves an operator-declared unknown cutoff with `cutoff_disposition: operator_declared_unknown`, origin `operator`, preserved `source`/`verified_at`, no date comparison, `empty_state_reason: no_cutoff_resolved`, and operator-declared warning wording; the caller wording stays as documented. `docs/test-inventory.md` updates counts.
6. Record reconciliation: `plans/closure/mcp-tool-surface/080-status.md` and `plans/closure/mcp-tool-surface/050-status.md` only need a cross-reference if they claim all unknown-precision cutoffs are caller-only; otherwise leave them unchanged.

## Work packages

1. **WP1 — Pre-fix regressions.** Add the operator unit tests, the catalog resolution tests, and the config validation/resolution extension; run before the resolver change and retain failures.
2. **WP2 — Resolver fix.** Resolve operator unknown precision, add the constant, choose disposition by origin, and make warnings origin-aware.
3. **WP3 — Focused suites.** Run `knowledge_delta_brief`, `knowledge_delta_catalog`, `knowledge_delta_quality`, `knowledge_delta_index`, `knowledge_delta_discovery`, `config_validation`, `mcp_tool_contract`, `mcp_schema_slimming`, `static_guards`, `comment_house_style`, `cargo fmt --check`, planning consistency, and the canonical gate.
4. **WP4 — Mutation.** Revert the operator unknown branch and the disposition choice in turn, confirm the matching regression fails, restore byte-identically, and retain hashes and logs.
5. **WP5 — Docs, records, gate.** Update docs, `docs/test-inventory.md`, registry/addendum, write the closure record, commit implementation, then close and run the closing gate.
6. **WP6 — Live re-run.** Build the fixed binary and re-run `plan_kb_operator.json` under `~/eggsearch-evidence/2026-12-23/m093/` with `kb/operator.toml`; verify `op_unknown_precision_model` resolves `origin: operator`, `cutoff_disposition: operator_declared_unknown`, reports with no `cutoff_date`, preserves `source` and `verified_at`, reports `no_cutoff_resolved`, and its warning says the operator declared the unknown cutoff (with `cutoff_basis`/`confidence` only under `upper_bound`; also probe `published_only`); verify caller override still wins and the model-name matrix is unchanged; retain probe id, date, version, and egress class.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_brief
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_catalog
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_quality
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_index
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_discovery
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test config_validation
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_schema_slimming
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo fmt --check
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `docs/config.md`, `docs/knowledge-delta-cutoffs.md`, `docs/tool-matrix.md:13`, `docs/test-inventory.md`, closure record `plans/closure/mcp-tool-surface/093-status.md`, registry row/control cell, and addendum status/date/Revised paragraph/table row.
- Advertised surface stays byte-identical; no schema pins move.

## Acceptance criteria

1. An operator entry with `precision = "unknown"` validates and resolves to an operator-declared unknown cutoff: `model_resolution.status: unknown`, `cutoff_disposition: operator_declared_unknown`, `origin: operator`, preserved `source` and `verified_at`, no `cutoff_date`, `precision: unknown`, no date comparison, `empty_state_reason: no_cutoff_resolved`, `no_temporal_claim: true`, an operator-declared warning under live no-timestamp providers and on the empty state, and `cutoff_basis`/`confidence` only under `upper_bound`; caller override still wins and caller wording/disposition are unchanged.
2. Pre-fix regressions fail; post-fix focused suites and `make check` exit 0; mutations fail and restore byte-identically; live probes show operator resolution, provenance preservation, caller precedence, unchanged model-name parity, and unchanged advertised surface.
3. Docs state operator unknown behavior and both disposition values; `docs/test-inventory.md` matches measured counts; planning consistency prints `planning-consistency: ok`; closure evidence is retained under `~/eggsearch-evidence/2026-12-23/m093/`.

## Stop conditions

- If operator `unknown` resolution breaks any caller override test, empty-state priority, `published_only` suppression, or the no-temporal-claim contract, stop and reconcile.
- If validation of dated operator entries, their error messages, or the four-digit year range moves, stop.
- If the warning text needs a new code or prefix, or the advertised schema must change, stop.
- If a fresh live probe finds a new defect, register a separate corrective plan.

## Required closure evidence

- Pre-fix failing regression logs, mutation logs with restored hashes, focused suite logs, canonical gate log ending `GATE_EXIT: 0`, measured test counts, `planning-consistency: ok`, and fresh live probes under `~/eggsearch-evidence/2026-12-23/m093/` carrying probe id, date, version, and egress class.
