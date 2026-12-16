# M064 — `knowledge_brief` Rejects an Honest Unknown Cutoff and Emits Unrepairable Field Errors

Status: closed
Date: 2026-12-14
Owner: `knowledge_brief` cutoff-override wire schema and validation repair
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `ec59899` on `release/v0.4.5` (`eggsearch 0.4.5`), dirty working tree with the 15 uncommitted M005 files
Predecessor (closed, not reopened): M050 (`plans/closure/mcp-tool-surface/050-status.md`) and M044 (`plans/closure/mcp-tool-surface/044-status.md`). M050 made an undated caller cutoff resolve honestly as `unknown` with `caller_declared_unknown`; this plan makes the wire schema and repair channel match that decision. M044 made advertised descriptions match request validation; this plan closes the cutoff field and near-miss repair gaps it left.
Registered by: the 2026-12-14 agent trial over `mcp stdio`; evidence `~/eggsearch-evidence/2026-12-14/agent-trial/TRIAL.md` and the `default-probes/kb_override_*`, `kb_topic_blank`, `kb_extra_unknown_field`, and `kb_matrix_near_miss_key` probes.

Why ready and not proposed: `docs/tool-matrix.md:13` and M050 already define an unknown cutoff with no date, but the wire struct still requires `date` and emits unrepairable field errors. Making `date` optional/nullable for unknown precision and completing the field-scoped repair map are mechanical corrections with no open policy choice.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M064.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: an omitted fact is not fabricated, and a rejected request names the field and the accepted repair.
- `plans/001-terminology-and-domain-model.md` §§1, 3: an unknown cutoff is a caller declaration, not a date; a near-miss key is a different field, not an accepted unknown argument.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. A documented request shape is rejected when it omits a date it does not need, while several malformed requests report a missing field and empty repair or point at `query`; the error surface claims the wrong repair.

## Current implementation evidence at `ec59899`

### A1 — the wire rejects the documented unknown shape

| Probe | Arguments | Response |
|---|---|---|
| `kb_override_unknown_omitted_date` | `cutoff_override` with `precision: "unknown"` and no `date` | `invalid_request`, field `date`, `missing field date`, `repair.accepted: []` |
| `kb_override_unknown_null_date` | same with `date: null` | `invalid_request`, field `cutoff_override`, expected string, `accepted: []` |
| `kb_override_unknown_empty_date` | same with `date: ""` | succeeds: `status: "unknown"`, `cutoff_disposition: "caller_declared_unknown"`, no `cutoff_date` |
| `kb_override_unknown_with_day_date` | same with a supplied day date | succeeds and ignores the date |
| `kb_override_day_empty_date` | `precision: "day"` with empty date | `invalid_semantic_value`, field `cutoff_override.date`, accepted three formats |
| `kb_override_day_with_year_date` | `precision: "day"` with year-only date | `invalid_semantic_value`, field `cutoff_override.date`, accepted three formats |

The documented shape at `docs/tool-matrix.md:13` says an unknown cutoff needs no date, and M050 made the resolution path produce `unknown`/`caller_declared_unknown` with no `cutoff_date`. Only an empty string currently reaches that path.

### A2 — field repairs are missing or misdirected

- `kb_override_missing_reason` → `invalid_request`, field `reason`, `repair.accepted: []`.
- `kb_override_empty_source_reason` → `invalid_semantic_value`, message `cutoff_override: reason must be non-empty`, no field, `repair.accepted: []`.
- `kb_topic_blank` → `invalid_semantic_value`, message `topic must be non-empty`, no field, `repair.accepted: []`.
- Unknown-field error on `kb_extra_unknown_field` lists `cutoff`, `cutoff_date`, `knowledge_cutoff` and `cutoff_override` among accepted arguments, even though the first three are near-miss keys rejected by the dedicated intercept.
- `kb_matrix_near_miss_key` (for `cutoff_date`) returns `invalid_semantic_value` with field `cutoff_override` and accepted values `date, precision, source, reason`, as its existing test expects.

### A3 — the code path

- `src/core/knowledge_delta.rs:1177-1189 CutoffOverrideInput` declares `pub date: String` even though its doc says an unknown cutoff needs no date; `:1277-1309 parse_caller_override` checks non-empty source and reason, rejects `provider_official`/`official`, validates precision, ignores date when precision is `unknown`, and otherwise calls `parse_calendar_date` and reports a precision mismatch.
- `src/core/knowledge_delta.rs:1230-1257 BriefInputError` defines the input error variants.
- `src/mcp/tools/knowledge_brief.rs:24 CUTOFF_FIELD_NEAR_MISS_KEYS` names the near-miss keys; §33 describes `cutoff_override`; §64-84 wires `KnowledgeBriefArgsWire`; §86-112 custom deserializes and intercepts near-miss keys; §242-248 builds the near-miss error; §311-346 `input_error` maps precision/date errors to `cutoff_override.precision` and `cutoff_override.date` but falls back to a field-less `ToolError::Validation` for several variants.
- `src/mcp/server.rs:42-51 HIDDEN_ARGUMENT_KEYS` includes the near-miss keys; §260-273 appends hidden keys to every unknown-field accepted list and sorts it; §274-299 rejects unknowns; §652-713 builds the argument envelope.
- `src/mcp/tools/common.rs:532-563 validation_repair` turns only recognized messages into field repair hints.
- `src/core/warning.rs:576 NoCutoffResolved` still tells a caller to pass all four cutoff fields.
- Tests: `tests/knowledge_delta_brief.rs:213-233` pins the near-miss accepted list; `:248-284` checks null cutoff handling; `src/meta/knowledge_delta/execute/caller_cutoff_tests.rs` constructs `CutoffOverrideInput` directly rather than through the wire.
- Docs conflict: `docs/agent-workflows.md:254`, `docs/knowledge-delta-cutoffs.md:119-121`, and `:150-153` repeat that all four cutoff subfields are required, while `docs/knowledge-delta-cutoffs.md:123-133` and `docs/tool-matrix.md:13` describe an unknown cutoff without a date.

### A4 — why M044 and M050 did not catch it

M050 tested resolution by constructing `CutoffOverrideInput` directly in `caller_cutoff_tests.rs`; it never deserialized the omitted-date wire shape. M044 checked descriptions against validation but did not exercise a documented no-date request or the field mapping for every input error. The near-miss test pinned accepted values containing hidden keys, so the accepted-list leak looked intentional.

## Objective

1. Make `cutoff_override.date` optional and nullable on the wire and in the advertised schema for unknown precision: omitted, `null`, and empty-string dates are accepted when `precision: "unknown"`; a supplied date with unknown precision is still ignored.
2. For day/month/year precision, a missing, null, empty, or mismatched date is rejected as field-scoped `invalid_semantic_value` with field `cutoff_override.date` and the three accepted formats (`YYYY-MM-DD`, `YYYY-MM`, `YYYY`).
3. Give every malformed cutoff-override field and every blank/invalid topic a field-scoped repair: missing/invalid nested `date`, `precision`, `source`, and `reason` fields; empty source or reason; `provider_official` / `official` source rejection; blank `topic`. Preserve the existing error class for each malformed argument while naming the exact field and accepted values/constraint.
4. Exclude raw near-miss keys from the unknown-field accepted list while keeping them admitted to the dedicated near-miss intercept with field `cutoff_override` and accepted `date, precision, source, reason`.
5. Update `NoCutoffResolved` action and the cutoff docs/descriptions so unknown precision consistently requires no date; re-pin the advertised surface.

## Non-goals

- Do not change M050's no-cutoff resolution semantics, catalog model resolution, or calendar date parsing rules.
- Do not permit `provider_official` or `official` as a caller source.
- Do not add new cutoff-override fields or values beyond the existing `date, precision, source, reason`.
- Do not allow an absent or empty date for day/month/year precision.
- Do not change any tool name, alias, or argument name.

## Invariants that cannot regress

- Unknown precision with omitted, null, or empty date resolves `status: "unknown"`, `cutoff_disposition: "caller_declared_unknown"`, no `cutoff_date`, and no fabricated date in warnings.
- Unknown precision with a supplied date still ignores the supplied date.
- A valid day/month/year override with a matching date resolves exactly as before.
- A valid model resolution and its cutoff are unchanged.
- `provider_official` / `official` remains rejected.
- The near-miss key intercept still rejects `cutoff`, `cutoff_date`, and `knowledge_cutoff` pointing at `cutoff_override`.
- The advertised surface is re-pinned with measured full and compact bytes and the ceilings remain truthful.

## Options considered

- **Optional and nullable `date` with explicit unknown handling (chosen).** Matches M050 and `docs/tool-matrix.md:13`, is representable in JSON schema, and keeps one accepted empty spelling already working.
- **Keep `date` required and document a sentinel (rejected).** Contradicts an honest unknown declaration and forces callers to invent data.
- **Infer unknown precision from missing date (rejected).** Removes an explicit caller declaration and makes a malformed day override ambiguous.

## Expected production changes

- `src/core/knowledge_delta.rs`: optional/nullable `date` in `CutoffOverrideInput` and parsing/validation paths; keep the three-format validation and unknown ignore rule.
- `src/mcp/tools/knowledge_brief.rs`: wire schema/deserialization for omitted/null/empty date, near-miss intercept separation, and complete `input_error` mapping for every cutoff/topic variant.
- `src/mcp/tools/common.rs`: `validation_repair` field and accepted hints used by the new errors.
- `src/mcp/server.rs`: stop appending near-miss hidden keys to unknown-field accepted lists while keeping them hidden from advertised args.
- `src/core/warning.rs`: `NoCutoffResolved` action wording.
- Tests: `tests/knowledge_delta_brief.rs` (wire omitted/null/empty unknown; day/month/year missing/null/empty/mismatch; blank topic; empty source/reason; `provider_official`; unknown-field accepted excludes near-miss; near-miss intercept preserved); `src/meta/knowledge_delta/execute/caller_cutoff_tests.rs` for parser units; `tests/support/advertised_surface.rs` and `tests/mcp_schema_slimming.rs` for the re-pin.
- Docs: `docs/agent-workflows.md:254`; `docs/knowledge-delta-cutoffs.md:119-133,150-153`; `docs/tool-matrix.md:13`; `architecture/mcp.md` surface figures.

## Migration and compatibility

Additive relaxation: previously rejected omitted/null dates for `unknown` become valid; empty string remains valid. Day/month/year failures become more specific in field and accepted values. No tool or argument is added; hidden near-miss keys leave the generic accepted list but remain intercepted with the same hint. The advertised schema/description changes require the surface pin and ceiling notes to move.

## Ordered work packages

1. **WP1 — Reproduce.** Add failing wire tests for the omitted-date unknown shape and each missing field repair listed in A2.
2. **WP2 — Wire and schema.** Make `date` optional/nullable and update schema/description while preserving day/month/year requiredness.
3. **WP3 — Repairs.** Complete `input_error`/`validation_repair` field and accepted output for all cutoff/topic/provider errors; fix `NoCutoffResolved`.
4. **WP4 — Near-miss list.** Remove near-miss keys from generic unknown-field accepted lists; keep the dedicated intercept and its test.
5. **WP5 — Tests and pins.** Cover every branch and re-pin the advertised surface with measured bytes; update ceilings only with measured headroom evidence.
6. **WP6 — Docs.** Align `docs/agent-workflows.md`, `docs/knowledge-delta-cutoffs.md`, `docs/tool-matrix.md`, and `architecture/mcp.md`.
7. **WP7 — Mutation.** Restore a field-less fallback or the required date in one path; observe the focused tests fail; revert.
8. **WP8 — Verify and record.** Focused suites, `make check`, closure and registry/addendum rows under `~/eggsearch-evidence/2026-12-14/m064/`.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_brief
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib knowledge_delta
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_schema_slimming
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `docs/agent-workflows.md:254`; `docs/knowledge-delta-cutoffs.md:119-133,150-153`; `docs/tool-matrix.md:13`; `architecture/mcp.md` surface bytes/ceilings.
- `tests/support/advertised_surface.rs`, `tests/mcp_schema_slimming.rs`, and the M045/M046 description/acceptance guards.
- `docs/test-inventory.md` when counts change.

## Acceptance criteria

1. `cutoff_override` with `precision: "unknown"` succeeds with date omitted, null, or empty; unknown with a supplied date still ignores it.
2. Day/month/year override with missing, null, empty, or mismatched date fails with field `cutoff_override.date` and accepted three date formats.
3. Blank topic, empty source, empty reason, `provider_official` source, and missing/invalid nested cutoff fields each report a specific field and accepted repair; none reports `repair.accepted: []`.
4. Generic unknown-field rejection does not list `cutoff`, `cutoff_date`, or `knowledge_cutoff` as accepted; the near-miss intercept still returns `cutoff_override` with its four fields.
5. `NoCutoffResolved` and the three docs describe unknown precision as requiring no date.
6. The advertised surface pin matches the measured output and the full ceiling is not exceeded without an explicit recorded decision.
7. `make check` exits 0.

## Stop conditions

- If the schema cannot express an optional nullable string while keeping day/month/year required without a misleading description, state the day/month/year requirement in the field description and verify against the JSON schema shape; do not weaken server validation.
- If tightening the unknown-field accepted list breaks an existing tool-contract test that asserts all hidden keys are listed, treat the test as the drift and record the correction under the M022 precedent rather than re-adding the keys.
- If the schema/description change exceeds the full advertised ceiling, tighten wording without dropping a fact; do not silently raise the ceiling.

## Required closure evidence

- Before/after probes for omitted/null/empty unknown dates, all day/month/year failures, topic blank, empty source/reason, provider_official, near-miss, and unknown-field accepted list.
- Measured advertised surface bytes/SHA/headroom, mutation failure output, focused and `make check` logs under `~/eggsearch-evidence/2026-12-14/m064/`.
- Closure record `plans/closure/mcp-tool-surface/064-status.md` plus the registry and addendum rows.