# M090 — Cutoff date precision year-range strictness and M086 record reconciliation

Status: closed
Date: 2026-12-18
Owner: cutoff date precision spelling validation and M086 record accuracy
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `14f7aacbf0ecc03ca935818272e42d0881c9ac3d` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (corrective to M086, not reopened): M086 (`plans/implementation/mcp-tool-surface/086-cutoff-date-spelling-strictness.md`; closure `plans/closure/mcp-tool-surface/086-status.md`), which is itself corrective to closed M014, M050, M064, and M080.
Registered by: the 2026-12-18 post-closure audit of M086, M087, and M088 against `14f7aac`; retained audit evidence is under `~/eggsearch-evidence/2026-12-18/audit-m086-m088/`.

Why ready and not proposed: `docs/knowledge-delta-cutoffs.md:124` requires `YYYY-MM-DD` for `day`, `YYYY-MM` for `month`, and `YYYY` for `year` after surrounding-whitespace trimming, and `parse_year` already restricts the year to `1..=9999`. Accepting signed or zero years at month/day precision contradicts the documented `YYYY` spelling and cross-precision consistency. No policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M090.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: an agent receives the bounds it requested, and each field states its actual accepted form.
- `plans/001-terminology-and-domain-model.md` §§1, 3: cutoff, precision, and repair metadata keep their stated meanings.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0020 (model cutoff resolution).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. Month and day precision accept signed and year-zero spellings that do not match the four-digit `YYYY` contract and resolve as caller cutoffs, while year precision rejects the same year value.

## Current implementation evidence at `14f7aac`

- `src/core/knowledge_delta.rs:292-301` `parse_calendar_date` requires the parsed `CalendarDate.normalized()` to equal the trimmed input, but `normalized()` at `:124-134` formats the year with `{:04}`: for year `-1`, `format!("{:04}", -1)` yields `-001`, which compares equal to the supplied `-001-01` month or `-001-01-01` day. `parse_day` (`:332-343`) parses via `NaiveDate::parse_from_str` and `parse_month` (`:345-360`) parses a four-byte year with no `1..=9999` range check; only `parse_year` (`:362-374`) enforces the range.
- Fresh audit probes under `~/eggsearch-evidence/2026-12-18/audit-m086-m088/edge-date-probes/` against the r10 binary: `edge_month_neg001` (`cutoff_override.date: "-001-01"`, month) returns `is_error: false`, `model_resolution.status: "resolved"`, `cutoff_basis: "caller_override"`, `cutoff_date: "-001-01"`, `precision: "month"`; `edge_month_0000` resolves `"0000-01"`; `edge_day_neg001` resolves `"-001-01-01"`; `edge_day_0000` resolves `"0000-01-01"`; `edge_year_0000` rejects with `invalid_semantic_value`, field `cutoff_override.date`, message `cutoff_override: date does not match precision`; `control_month_2025_06` resolves `2025-06`.
- Operator config `~/eggsearch-evidence/2026-12-18/audit-m086-m088/operator-edge.toml` with `[knowledge_delta.cutoffs.example-model] date = "-001-01"` and `precision = "month"` passed config validation: the server logged startup over stdio and failed only on the empty initialize request, with no config error.
- Record discrepancies in M086: `plans/implementation/mcp-tool-surface/086-cutoff-date-spelling-strictness.md:64` cites `operator_cutoff_config_rejects_trailing_date_and_loads_exact_spelling`, which exists in no file; the delivered test is `operator_cutoff_config_requires_exact_date_spelling` (`tests/config_validation.rs:1505`), and it calls only `cfg.validate()` without proving resolution, while `plans/closure/mcp-tool-surface/086-status.md:31` claims the test proves exact and trimmed spellings "load and resolve". The plan's WP2 reject list also includes `2025-06-01\n`, contradicting its non-goal that surrounding whitespace stays accepted and the parser's trim rule; the delivered test omits the newline case and accepts spaces, and the closure does not repeat the newline claim.

## Why original verification did not catch it

M086 regressions covered trailing non-whitespace characters, non-canonical shorter forms, and impossible dates, but not four-byte signed year spellings or year zero; `parse_year`'s range check was not applied to `parse_month` and `parse_day`; and the operator config test was treated as proving resolution even though it only called `validate()`.

## Non-goals

- No change to the date formats, precision enum, `unknown` precision behavior, trim policy, cutoff precedence, derivation, classification, warning codes, response fields, schema, accepted-spellings list, error code/message/field, or advertised bytes.
- No change to provider timestamp parsing (`calendar_date_from_provider_timestamp`), catalog dates (`parse_implied_date`), or valid exact day/month/year spellings; no config key, tool, or provider change.
- No reopening M086; corrective records are corrected in place only where this plan records a discrepancy.

## Invariants that cannot regress

- Exact `YYYY-MM-DD`, `YYYY-MM`, and `YYYY` spellings with four-digit years `0001..=9999` resolve; surrounding whitespace (spaces, newline, tab) is trimmed and accepted; trailing junk and non-canonical spellings remain rejected with the existing `invalid_semantic_value` error naming `cutoff_override.date`, the existing message, and the accepted spellings.
- Operator `[knowledge_delta.cutoffs.<model>]` exact and trimmed dates load and resolve; invalid signed/zero-year dates fail closed with the existing `[knowledge_delta.cutoffs.<model>] date does not match precision <precision>` config error.
- Provider timestamps, catalog dates, model resolution, catalog-as-of, unknown precision, source/reason validation, and bounded allocation-light parsing stay unchanged.

## Expected production changes

1. `src/core/knowledge_delta.rs`: enforce `1..=9999` on the parsed year in `parse_day` and `parse_month` (shared helper with `parse_year`); keep the normalized-equality check in `parse_calendar_date`; no error surface change.
2. Tests in `tests/knowledge_delta_brief.rs` and `tests/config_validation.rs`: reject month `-001-01` / `0000-01`, day `-001-01-01` / `0000-01-01`, and year `0000` with the existing error and field; accept valid boundary spellings `0001-01`, `0001-01-01`, `9999-12`, and `9999-12-31`; accept surrounding spaces, newline, and tab in the whitespace-trimming test.
3. Operator config coverage: rename the operator test to `operator_cutoff_config_rejects_trailing_date_and_loads_exact_spelling` (matching the M086 plan WP2) and extend it to prove that exact and trimmed operator cutoffs both validate and resolve through `resolve_cutoff` (or the existing operator resolution helper), while trailing and signed/zero-year dates fail closed.
4. Documentation: `docs/knowledge-delta-cutoffs.md:124` and `docs/config.md:793` state that `YYYY` is a four-digit year from `0001` to `9999` after trimming; the accepted spellings list and repair metadata stay unchanged.
5. Record reconciliation: correct `plans/closure/mcp-tool-surface/086-status.md` in place (M022 precedent) to name the actual renamed test, distinguish validation from resolution, record the newline deviation against the plan's reject list and its non-goal, and reference M090's evidence.

## Work packages

1. **WP1 — Pre-fix regressions.** Add the signed/zero-year rejection cases and valid boundary/whitespace cases to `tests/knowledge_delta_brief.rs`, and extend the operator config test for the same forms; run before the parser fix and retain failures.
2. **WP2 — Strict year range.** Apply the `1..=9999` year check to `parse_day` and `parse_month`; verify caller override and operator config reject signed/zero years while exact boundary dates and valid provider/catalog timestamps still resolve.
3. **WP3 — Focused suites.** Run `knowledge_delta_brief`, `knowledge_delta_catalog`, `knowledge_delta_quality`, `knowledge_delta_index`, `knowledge_delta_discovery`, `config_validation`, `mcp_tool_contract`, `mcp_schema_slimming`, `static_guards`, `cargo fmt --check`, planning consistency, and the canonical gate.
4. **WP4 — Mutation.** Revert the year-range check in `parse_month` and `parse_day` in turn, confirm the matching regression fails, restore byte-identically, and retain hashes and logs.
5. **WP5 — Docs, records, inventory, gate.** Update docs, `docs/test-inventory.md`, the M086 closure record correction, and registry/addendum; commit implementation, then close and run the closing gate on the closed tree.
6. **WP6 — Live re-run.** Build the fixed binary and re-run `audit-m086-m088/plan_edge_dates.json` (and a bad-operator startup config) under `~/eggsearch-evidence/2026-12-18/m090/` or the retained r11 trial; verify signed/zero-year month/day overrides and operator config are rejected with the existing errors, valid boundary/trimmed spellings resolve, and the model-name matrix is unchanged. Retain probe id, date, version, and egress class in each file.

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

- `docs/knowledge-delta-cutoffs.md:124`, `docs/config.md:793`, and `docs/test-inventory.md`.
- Closure record `plans/closure/mcp-tool-surface/090-status.md`, the M086 closure correction, registry/addendum rows and statuses.
- Advertised surface, bundled catalog, and schema stay byte-identical; the parser stays bounded and allocation-light.

## Acceptance criteria

1. Caller overrides and operator config accept only exact day/month/year spellings with four-digit years `0001..=9999` after trimming surrounding whitespace; month `-001-01`/`0000-01`, day `-001-01-01`/`0000-01-01`, and year `0000` are rejected with the existing error/field/message/accepted list and fail-closed config error; valid boundary and whitespace-padded spellings resolve.
2. The plan-named operator test exists and proves exact and trimmed operator cutoffs validate and resolve; M086 closure record is corrected; docs state the four-digit year range and trim rule; schemas and advertised bytes stay unchanged.
3. Pre-fix regressions fail, post-fix focused suites and `make check` exit 0, mutations fail and restore byte-identically, and fresh live probes show signed/zero-year rejection and valid spelling resolution with unchanged model-name parity.

## Stop conditions

- If any bundled catalog row, provider timestamp, or existing valid fixture uses year `0000` or a negative year, stop and inspect the row before changing the parser.
- If the year-range check rejects a valid documented date or changes provider timestamp/catalog/unknown-precision behavior beyond invalid rows, stop and reconcile.
- If the error code, message, named field, or accepted spellings list has to move, stop and record the conflict.
- If a fresh live probe finds a new defect, register a separate corrective plan.

## Required closure evidence

- Pre-fix failing regression logs, mutation logs with restored hashes, focused suite logs, canonical gate log ending `GATE_EXIT: 0`, measured test counts, docs and record reconciliation, planning-consistency log, and fresh live probes under `~/eggsearch-evidence/2026-12-18/` carrying probe id, date, version, and egress class.
