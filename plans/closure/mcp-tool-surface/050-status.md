# M050 An Undated Caller Cutoff Reports Itself Unknown and Compares No Date — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/050-undated-caller-cutoff-resolution-truth.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md` §4, row M050

Implementation: `56f4b75` on `release/v0.4.5`, planning baseline `8edd2d6` (`eggsearch 0.4.5`, `v0.4.5-137-g8edd2d6`). The commit was cherry-picked from `3193225`, so its parent in the delivered history is the registration commit `7431a7e`.

Decision authority: ADR-0020 (cutoff-aware knowledge brief) and ADR-0029 (cutoff evidence tiers and derived upper bounds) are untouched. No advertised description, property, argument, default, or pin constant changes; the milestone delivers one additive `cutoff_disposition` value.

## Defect

1. `src/meta/knowledge_delta/execute.rs:1452-1465` serialized `model_resolution.status: "resolved"` and `cutoff_date: cutoff.date.normalized()` whenever a cutoff was present, so a caller override declaring `precision: "unknown"` reported a resolution beside a null date. The probe `kb_override_unknown.json` recorded `status: "resolved"`, `origin: "caller_override"`, `precision: "unknown"`, `confidence: "unknown"`, `cutoff_basis: "caller_override"`, `cutoff_date: null`, and `coverage.no_temporal_claim: false`.
2. `execute.rs:1004-1021` substituted `cutoff.date.year.to_string()` where the normalized date was absent, and `src/core/knowledge_delta.rs:110-115` gives `CalendarDate` a `year` of `0` when the parser leaves it unset. The retained warning therefore read `knowledge_brief_cutoff_unverifiable_no_timestamp_providers: cutoff resolved to 0 (precision: unknown, origin: caller_override) but no selected provider advertises result_timestamps, so the dated comparison is unverified`: a fabricated year, and a claim that a comparison was unverified when none had been attempted.
3. `execute.rs:1030-1036` rendered `no_cutoff_resolved` as `no model or caller cutoff resolved; ... pass cutoff_override ...`, which told the caller to pass the argument the probe had already passed. `docs/tool-matrix.md:13` said the unverifiable warning names "the resolved date, precision, and origin"; this arm has no resolved date, and `architecture/research.md:302` said a resolved cutoff never has `no_temporal_claim` without naming the arm that carries neither.

## Change

1. `execute.rs`: the unknown-precision caller arm reports `status: "unknown"`, `origin: "caller_override"`, `confidence: "unknown"`, `cutoff_basis: "caller_override"`, `cutoff_disposition: "caller_declared_unknown"`, no `cutoff_date`, and the caller's `reason` and `source`; `coverage.no_temporal_claim` is `true` and the before/after date counters stay zero.
2. `cutoff_unverifiable_warning` renders the caller's declaration and "no date was compared" instead of a year, and `cutoff_derived_warning` returns `None` for a cutoff with no date, so no arm can render a fabricated year.
3. The `no_cutoff_resolved` arm names the caller's undated declaration instead of telling the caller to pass `cutoff_override` again. An `index` refresh on a disabled index still reports `index_disabled`.
4. `src/core/knowledge_delta.rs` gains the additive `CUTOFF_DISPOSITION_CALLER_DECLARED_UNKNOWN` value; `document_dating.rs` and `seeding_advice_tests.rs` follow the new arm.
5. New `src/meta/knowledge_delta/execute/caller_cutoff_tests.rs` (156 lines) covers the undated arm, the known-override regression, the empty-state ladder, and the coverage accounting; `cutoff_warning_tests.rs` gains the no-fabricated-year assertions.
   The rendering these items change lived in `src/meta/knowledge_delta/execute.rs` when this milestone delivered it; M052 later moved the cutoff and model-resolution rendering into `src/meta/knowledge_delta/execute/resolution.rs` with its module path unchanged, so the pointers above name the file as it stood at `56f4b75` and `resolution.rs` carries them now.
6. `docs/tool-matrix.md:13` and `architecture/research.md` state the unknown arm, the disposition, and the disclosure that `no_temporal_claim` is true because no cutoff resolved.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | An unknown-precision override reports `status: "unknown"`, `cutoff_disposition: "caller_declared_unknown"`, no `cutoff_date`, and `no_temporal_claim: true` | Met by `an_undated_caller_override_reports_no_resolved_date` and `coverage_makes_no_temporal_claim_without_a_dated_cutoff` in `src/meta/knowledge_delta/execute/caller_cutoff_tests.rs`, and by the probe diff below. |
| 2 | No warning in the probe matches `resolved to 0`, and the unverifiable warning names the caller's unknown declaration | Met by `an_unknown_precision_cutoff_warns_without_a_year` and `a_cutoff_without_a_date_renders_no_derived_warning` in `cutoff_warning_tests.rs`; the diff below carries the replacement text. |
| 3 | A day override still reports `resolved` with its date, and the published, derived, conflict, and `published_only` arms are unchanged | Met by `a_known_caller_override_still_resolves_its_date`, `an_undated_caller_override_keeps_published_only_suppression`, and `a_caller_without_a_cutoff_keeps_the_existing_warning`. |
| 4 | The advertised surface is byte-identical | The milestone changes no description, property, argument, or pin constant; `tests/mcp_schema_slimming.rs`, `tests/support/advertised_surface.rs`, `tests/static_guards.rs`, and `tests/tool_surface_live.rs` pass unchanged. |
| 5 | `make check` exits 0 | The closing gate log cited below carries `GATE_EXIT: 0`. |

## Probe before and after

`~/eggsearch-evidence/2026-12-11/m050/probe-diff.txt` compares `trial/kb_override_unknown.json` with `m050/after.json`:

| Field | Before | After |
|---|---|---|
| `coverage.no_temporal_claim` | `false` | `true` |
| `model_resolution.cutoff_date` | `null` | absent |
| `model_resolution.cutoff_disposition` | absent | `caller_declared_unknown` |
| `model_resolution.status` | `resolved` | `unknown` |
| unverifiable warning | `cutoff resolved to 0 (precision: unknown, origin: caller_override) but ...` | `the caller declared an unknown cutoff (origin: caller_override) and ... so no date was compared` |

Every other key of the probe is unchanged.

## Mutation evidence

Two-arm mutation on the delivered tree, performed, observed, and reverted. `status: "resolved"` and the `unwrap_or_else` year fallback were restored; the lib suite failed with three named tests:

```
meta::knowledge_delta::execute::caller_cutoff_tests::an_undated_caller_override_keeps_published_only_suppression
meta::knowledge_delta::execute::caller_cutoff_tests::an_undated_caller_override_reports_no_resolved_date
meta::knowledge_delta::execute::cutoff_warning_tests::an_unknown_precision_cutoff_warns_without_a_year
test result: FAILED. 41 passed; 3 failed
```

The arm was restored and the suite reported `44 passed; 0 failed`. The raw output is retained at `~/eggsearch-evidence/2026-12-11/m050/mutation.log`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib knowledge_delta` | 44 passed, 0 failed |
| `cargo test --locked --all-features --test knowledge_delta_brief` | 64 passed, 0 failed |
| `cargo fmt --all -- --check` | clean |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | `GATE_EXIT: 0` |

The brief suite reported `61 passed; 3 failed` in the worker worktree, because that tree carried M055's unretargeted catalog pins; the three failures are M055's and were retargeted in `9979327` before this record was written. `~/eggsearch-evidence/2026-12-11/m050/focused.log` retains both runs.

## Migration, security, and documentation

- Migration: additive. `cutoff_disposition` gains one value; no field is removed and no argument changes. A caller that read `status: "resolved"` for an undated override now reads `unknown`, which is the correction.
- Security: no change to the trust model, sanitization tiers, credential handling, or outbound-request policy. The probe and the new tests read local values only.
- Documentation: `docs/tool-matrix.md:13` states the unknown arm and the disposition, and `architecture/research.md` states that a caller override declaring no date reports no resolved cutoff, so `no_temporal_claim` stays true for that arm.

## Known limitations

- The disclosed status is a new value of an existing field rather than a new field, so a host that switches exhaustively over `status` must add the `unknown` arm. That is the intended cost of not claiming a resolution.
- `CalendarDate` still carries a `year` of `0` for an unset date on the parser path. No renderer reads it for an undated cutoff now, and changing the type is out of this plan's scope.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the addendum's §4 row and this record are the only places that name `caller_declared_unknown` beside `docs/tool-matrix.md:13`; a second consumer of the disposition needs its own sentence.

## Recommendation

Close M050. An undated caller declaration reports itself unknown, no warning renders a fabricated year, and the empty-state warning no longer asks the caller to pass what they passed.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all -- --check
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```
