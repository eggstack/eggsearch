# M086 — Cutoff date spelling strictness

Status: closed
Date: 2026-12-18
Owner: cutoff date spelling validation in caller overrides and operator config
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `b67c590` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (corrective to M014 and closed M050/M064/M080, not reopened): M014 (`plans/implementation/mcp-tool-surface/014-aggregate-budget-floor-truth-and-field-accuracy.md`), which advertised the per-precision spelling and made the mismatch repairable, plus closed M050 (undated caller cutoff), M064 (cutoff wire and repair truth), and M080 (undated override empty-state priority).
Registered by: the 2026-12-18 agent trial r9 audit against `b67c590`; retained evidence is under `~/eggsearch-evidence/2026-12-18/agent-trial-r9/` and the audit summary is `~/eggsearch-evidence/2026-12-18/agent-trial-r9/audit-r9.txt`.

Why ready and not proposed: `docs/knowledge-delta-cutoffs.md:123-130` states the date spelling follows its precision (`YYYY-MM-DD` for `day`, `YYYY-MM` for `month`, `YYYY` for `year`) and that a date which does not match its precision is rejected with `field: cutoff_override.date` and the accepted spellings; `docs/config.md:792` states invalid cutoff precision or date fails closed at load. No policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M086.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: an agent receives the bounds it requested, and each field states its actual accepted form.
- `plans/001-terminology-and-domain-model.md` §§1, 3: cutoff, precision, and repair metadata keep their stated meanings.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0020 (model cutoff resolution).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. The caller override and operator config accept dates that do not spell their declared precision, so an invalid cutoff silently resolves.

## Current implementation evidence at `b67c590`

- Probe `kb-probes/kbm_override_trailing_iso.json` supplied `cutoff_override.date: "2025-06-01T00:00:00Z"` with `precision: "day"` and succeeded with `cutoff_date: "2025-06-01"` and `origin: caller_override`.
- Probe `kb-probes/kbm_override_trailing_junk.json` supplied `"2025-06-01xyz"` with `precision: "day"` and succeeded with the same truncated cutoff. Probe `kb-probes/kbm_override_trailing_space.json` supplied surrounding whitespace and succeeded.
- Probes `kb-probes/val_kb_bad_override_date_feb30.json` and `val_kb_bad_override_month13.json` correctly rejected impossible calendar dates; the missing-date case also rejected.
- Source cause: `src/core/knowledge_delta.rs:331-343` `parse_day` accepts any input of length at least 10 and slices the first 10 bytes, so trailing non-whitespace characters are ignored. `parse_calendar_date` (`:292-300`) does not compare the parsed `CalendarDate.normalized()` with the supplied text, unlike `parse_implied_date` (`:307-317`), and the same gap lets a year or month form such as `+123` or `+202-01` normalize to a different spelling.
- `parse_caller_override` (`:1349-1393`) calls `parse_calendar_date` directly, and `KnowledgeDeltaSection::validate` (`:444-493`) validates operator `[knowledge_delta.cutoffs.<model>]` dates through the same parser, so a trailing-junk operator date would pass config load and silently resolve to the truncated date.
- Existing coverage: `tests/knowledge_delta_brief.rs:134-185` checks the three valid spellings and one mismatch (`2025-06-01` under `month`) with repair metadata, and `:319-366` checks missing/empty day-month-year dates; no test supplies trailing non-whitespace characters or a non-canonical spelling that still parses, and no config-validation test checks the operator cutoff date.

## Non-goals

- No change to cutoff precedence, derivation, classification, date arithmetic, warning codes, response fields, advertised schema, or the bundled catalog.
- No new date format, no schema-level enum rejection, no config key, and no tool or argument.
- No change to the `cutoff_override` repair code, message, named field, or accepted spellings list.
- No change to trimming of surrounding whitespace: `parse_calendar_date` and `parse_implied_date` already trim, and `parse_caller_override` trims `source` and `reason`; surrounding whitespace stays accepted and the docs state it.

## Invariants that cannot regress

- Valid `YYYY-MM-DD` day, `YYYY-MM` month, and `YYYY` year spellings continue to resolve; `unknown` continues to accept omitted, `null`, empty, or supplied dates.
- Provider timestamps (`calendar_date_from_provider_timestamp`), catalog dates (`parse_implied_date`), and operator cutoffs with valid date spelling are unchanged.
- A mismatch remains `invalid_semantic_value` with message `cutoff_override: date does not match precision`, `repair.field: cutoff_override.date`, and the three accepted spellings; operator config failure remains a `CoreError::Config` naming the model key and precision.

## Expected production changes

1. `src/core/knowledge_delta.rs`: make `parse_day` require exactly 10 bytes; make `parse_calendar_date` require the parsed `CalendarDate.normalized()` to equal the trimmed input for every precision. This single change fixes caller overrides, operator config validation, and any internal parse that passes an unnormalized spelling.
2. `docs/knowledge-delta-cutoffs.md` and `docs/config.md`: state that surrounding whitespace is trimmed and any other deviation from the precision spelling is rejected, matching the parser.
3. Tests in `tests/knowledge_delta_brief.rs` and `tests/config_validation.rs`.

## Work packages

1. **WP1 — Strict parser.** Change `parse_day` to require `len == 10` and normalize-equality in `parse_calendar_date`; keep `unknown` behavior and trim policy; remove dead slice logic if any.
2. **WP2 — Regressions before the fix.** Add `cutoff_override_rejects_trailing_and_noncanonical_date_spellings_with_repair_metadata` in `tests/knowledge_delta_brief.rs` covering day `2025-06-01T00:00:00Z`, `2025-06-01xyz`, `2025-06-01\n`, `2025-6-01`, `2025-06-1`; month `2025-06-01`, `2025-06x`, `+2025-06`; year `2025x`, `+123`, `02025`, asserting each returns `invalid_semantic_value`, the existing message, field, and accepted list. Add `operator_cutoff_config_rejects_trailing_date_and_loads_exact_spelling` in `tests/config_validation.rs` (or the config suite's existing pattern) that parses TOML with a trailing-junk operator date and asserts `validate()` fails with `date does not match precision day`, then proves the exact spelling loads and resolves. Run both before the parser fix and retain the failures.
3. **WP3 — Focused suites.** Run `knowledge_delta_brief`, `knowledge_delta_catalog`, `knowledge_delta_quality`, `knowledge_delta_index`, `knowledge_delta_discovery`, `config_validation`, `mcp_tool_contract`, `mcp_schema_slimming`, and `static_guards`.
4. **WP4 — Mutation.** Revert the normalized-equality check in `parse_calendar_date`, confirm the matching regression fails, restore byte-identically, and retain hashes and logs. Reverting the `parse_day` exact-length guard alone leaves the regression passing because `parse_calendar_date` already rejects the non-normalized spelling and the only direct caller slices ten bytes; the guard stays as defense in depth and that observation is recorded rather than claimed as a failed mutation.
5. **WP5 — Docs, inventory, gate.** Update docs, `docs/test-inventory.md` measured counts, and the closure record; run `cargo fmt --check`, `python3 packaging/check-planning-consistency.py`, and the canonical gate; commit implementation, then close and run the closing gate on the closed tree.
6. **WP6 — Live re-run.** Build the fixed binary and re-run the r9 date probes and the `knowledge_brief` model-name matrix plus a fresh r10 agent trial exercising all nine tools, retaining probe JSONs under `~/eggsearch-evidence/2026-12-18/agent-trial-r10/` with probe id, date, version, and egress class.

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

- `docs/knowledge-delta-cutoffs.md` manual-cutoff paragraph and `docs/config.md` model-cutoff paragraph.
- `docs/test-inventory.md` suite counts; closure record, registry, addendum.
- Advertised surface and bundled catalog stay byte-identical; the date parser remains bounded and allocation-light.

## Acceptance criteria

1. `cutoff_override.date` accepts only the exact spelling for its day/month/year precision after trimming surrounding whitespace; trailing non-whitespace characters and non-canonical forms are rejected with the existing repairable error naming `cutoff_override.date` and its accepted spellings.
2. Operator `[knowledge_delta.cutoffs.<model>]` with a trailing-junk date fails closed at config load; the exact spelling still loads and resolves; valid provider timestamps, catalog dates, and all existing valid spellings keep resolving.
3. Pre-fix regressions fail, post-fix focused suites and `make check` exit 0, mutation fails its regression and restores byte-identically, and fresh r10 probes show trailing-junk rejection live with no regression in the model-name matrix.

## Stop conditions

- If strict normalization rejects a bundled catalog row, provider timestamp, or existing valid fixture, stop and inspect the row before changing docs or data.
- If the error code, message, named field, or accepted list moves beyond the documented rejection, stop and record the conflict.
- If any live r10 probe finds a new defect, register it as a separate corrective plan rather than folding it into M086.

## Required closure evidence

- Pre-fix failing regression logs, mutation logs with restored hashes, focused suite logs, canonical gate log ending `GATE_EXIT: 0`, measured test counts, closure record, registry/addendum updates, planning-consistency log, and fresh r10 probes under `~/eggsearch-evidence/2026-12-18/agent-trial-r10/` carrying probe id, date, version, and egress class.
