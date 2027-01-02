# M093 Operator Unknown-Precision Cutoff Resolution and Provenance — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/093-operator-unknown-precision-cutoff-resolution-and-provenance.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M093

Implementation: M093 implementation commit `6f6c549011eb1978b387a916444fcc94c2d9a40a` on `release/v0.4.5` above `b981931` (registration `b981931`, planning baseline `53a31e3`, `eggsearch 0.4.5`).

Decision authority: ADR-0006 (deterministic identity and ordering), ADR-0020 (model cutoff resolution), and ADR-0022 (the MCP tool surface and its response contract) are untouched. M093 resolves operator `precision = "unknown"` cutoffs, adds the `operator_declared_unknown` disposition value to the existing disposition field, and makes the two unknown-cutoff warnings origin-aware; no date spelling, precision enum, year range, trim policy, operator validation error, caller-override behavior, config schema, catalog row, derived-cutoff rule, tool, provider, or advertised byte changed.

## Defect

`KnowledgeDeltaSection::validate` accepted an operator cutoff entry with `precision = "unknown"` and an empty or supplied date, but `resolve_cutoff_with_facts` called `parse_calendar_date(&entry.date, precision)?`, which returns `None` for `DatePrecision::Unknown`, so the operator declaration resolved nothing. Baseline probe `kb/operator-probes/op_unknown_precision_model.json` reported `model_resolution.status: unknown`, `origin: unknown`, no `cutoff_disposition`, no `source`, no `verified_at`, and the caller-worded `no_cutoff_resolved` warning telling the caller to pass `cutoff_override`. `unknown_precision_resolution` also hardcoded `cutoff_disposition: caller_declared_unknown`, and both unknown-cutoff warning arms said `the caller declared`. Existing tests covered only caller-override unknown cutoffs and dated operator entries.

## Change

1. `src/core/knowledge_delta.rs`: added `CUTOFF_DISPOSITION_OPERATOR_DECLARED_UNKNOWN` with value `operator_declared_unknown`; in the operator branch of `resolve_cutoff_with_facts`, `precision == DatePrecision::Unknown` now constructs `CalendarDate { year: 0, month: None, day: None, precision: DatePrecision::Unknown }` without parsing `entry.date` and returns `ResolvedCutoff` with `origin: Operator`, `source` and `verified_at` preserved, `basis: Published`, `confidence: Unknown`, and no derivation. Validation, dated operator behavior, and caller parsing are unchanged.
2. `src/meta/knowledge_delta/execute/resolution.rs`: `unknown_precision_resolution` selects `CUTOFF_DISPOSITION_OPERATOR_DECLARED_UNKNOWN` when `cutoff.origin == CutoffOrigin::Operator` and `CUTOFF_DISPOSITION_CALLER_DECLARED_UNKNOWN` otherwise; `source`, `verified_at`, `origin`, absent `cutoff_date`, `upper_bound` basis/confidence, and `published_only` suppression stay unchanged.
3. `src/meta/knowledge_delta/execute.rs`: the unknown-precision arms in `cutoff_unverifiable_warning` and `empty_state_warning` now say `the operator declared ...` for an operator origin; caller-override wording stays byte-identical.
4. Tests: added `src/meta/knowledge_delta/execute/operator_cutoff_tests.rs` with 5 tests (`an_operator_unknown_precision_cutoff_resolves_with_operator_provenance`, `an_operator_unknown_cutoff_reports_operator_disposition_and_provenance`, `an_operator_unknown_cutoff_keeps_published_only_suppression`, `operator_unknown_cutoff_warning_says_the_operator_declared_it`, `caller_unknown_cutoff_warning_keeps_caller_wording`); added `operator_unknown_precision_cutoff_resolves_before_the_bundled_snapshot` to `tests/knowledge_delta_catalog.rs`; extended `operator_cutoff_config_rejects_trailing_date_and_loads_exact_spelling` in `tests/config_validation.rs` to validate and resolve an operator unknown entry with empty date, origin `operator`, precision `unknown`, year 0, no normalized date, and preserved source/`verified_at`, keeping the reject list unchanged.
5. Documentation in the same commit: `docs/knowledge-delta-cutoffs.md` adds the operator `precision = "unknown"` paragraph; `docs/config.md` states the operator-row behavior and validation rule; `docs/tool-matrix.md` documents operator/caller unknown resolution, disposition values, preserved provenance, `no_cutoff_resolved`, and `published_only` suppression; `architecture/test-inventory.md` records measured counts and suite descriptions.

## Mutation evidence

- Pre-fix regressions failed as retained: `m093/pre-fix-unit.log` (the four operator regressions failed while `caller_unknown_cutoff_warning_keeps_caller_wording` passed), `m093/pre-fix-catalog.log` (`operator_unknown_precision_cutoff_resolves_before_the_bundled_snapshot`, 0 passed; 1 failed; 40 filtered), and `m093/pre-fix-config.log` (`operator_cutoff_config_rejects_trailing_date_and_loads_exact_spelling`, 0 passed; 1 failed; 111 filtered).
- Reverting the operator unknown resolver made `an_operator_unknown_precision_cutoff_resolves_with_operator_provenance` fail (exit 101; `m09x/mutation-m093-resolution-operator-resolution.log`); `src/core/knowledge_delta.rs` restored byte-identically to SHA-256 `5f45620977c0baecb48dfb858fcfc3f5894119fd8530e8fff3801920e3a3bd8c`.
- Reverting the origin-aware disposition made `an_operator_unknown_cutoff_reports_operator_disposition_and_provenance` fail (exit 101; `m09x/mutation-m093-disposition-operator-disposition.log`); `src/meta/knowledge_delta/execute/resolution.rs` restored byte-identically to SHA-256 `6286f6fc35d80d48614fe97204690dc58ffdaea4fce6693652253a5eb7299545`. Before/after hashes are in `m09x/mutation-summary.txt`.

## Live post-fix probes

The fixed full-feature binary (`m09x/build.log`, `BUILD_EXIT: 0`; `target/debug/eggsearch` SHA-256 `2b456bf33756b3d404fb1393913eac2ae5b3e7aed1d5e4f3bb62c5f8bef5cf62`; `eggsearch 0.4.5`) ran fresh probes under `~/eggsearch-evidence/2026-12-23/m093/`. `m093/operator-probes/` holds 15 named probes and metadata; `m093/operator-trial.log`, `m093/operator-extra-trial.log`, `m093/operator-live-trial.log`, and `m093/operator-index-trial.log` all end `TRIAL_COMPLETE`; every probe carries `probe_id`, `date: 2026-12-23`, `version: 0.4.5`, and `egress_class: direct`.

- With `agent-trial/kb/operator.toml` (operator entry `unknown-precision-model`, `date = ""`, `precision = "unknown"`, `source = "trial operator unknown"`, `verified_at = "2026-12-16"`), `op_unknown_precision_model` resolves `origin: operator`, `cutoff_disposition: operator_declared_unknown`, `precision: unknown`, no `cutoff_date`, `source: "trial operator unknown"`, `verified_at: "2026-12-16"`, `cutoff_basis: published`, and `confidence: unknown`; because this configuration disables the index and the plan requests `refresh: index`, `empty_state_reason` is `index_disabled` under the unchanged M080 priority.
- `op_unknown_precision_published_only` suppresses `cutoff_basis` and `confidence` while keeping origin, disposition, and provenance; `op_caller_beats_unknown` keeps the caller override with `cutoff_date: 2024-12-01`.
- `op_unknown_precision_live_no_timestamp` (config `m093/operator-live.toml`, plan `m093/plan_kb_operator_live.json`) reports `empty_state_reason: no_cutoff_resolved`, `no_temporal_claim: true`, the warning `knowledge_brief_cutoff_unverifiable_no_timestamp_providers: the operator declared an unknown cutoff (origin: operator) and no selected provider advertises result_timestamps, so no date was compared`, and the operator-worded empty-state warning.
- `op_unknown_precision_index_empty` (config `m093/operator-index.toml` with an enabled index over a fresh empty database, plan `m093/plan_kb_operator_index.json`) reports `empty_state_reason: no_cutoff_resolved`, structured `no_cutoff_resolved` message `the operator declared a cutoff with precision: unknown, so the declaration carried no date and no date was compared; the absence of a delta is not evidence of no developments`, and the same operator wording in the string warning.
- `m093/index-probes/` holds 48 named model-matrix probes plus metadata; the 48 probes match baseline with 0 diffs, and `m09x/audit.py` reports zero errors (`m09x/audit-m09x.txt`) with compact `tools/list` SHA-256 `a317cb917bdea574340445b3424711a99f882b708a03740cfe5d30083af98c83` unchanged.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib` | 4,216 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test config_validation` | 112 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test knowledge_delta_brief` | 80 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test knowledge_delta_catalog` | 41 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test knowledge_delta_quality` | 6 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test knowledge_delta_index` | 18 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test knowledge_delta_discovery` | 10 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test mcp_projection` | 66 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test mcp_tool_contract` | 34 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 38 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test static_guards` | 92 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test comment_house_style` | 5 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test tool_surface_live` | 1 passed, 0 failed, 1 ignored (`m09x/focused.log`) |
| `cargo fmt --check` | Passed with no output (`m09x/fmt-check.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` (`m09x/planning-consistency.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 107 test result lines: 7,351 passed, 0 failed, 32 ignored (`m09x/gate-impl.log`; closing re-run `m09x/gate-closing.log`) |

Test-list measurements on 2026-12-23: `cargo test --locked --all-features -- --list` counted 7,379 tests and `-- --list --ignored` counted 32 (`m09x/list-all-features.log`, `m09x/list-all-features-ignored.log`); `--features mock` counted 7,325 tests and 6 ignored (`m09x/list-mock.log`, `m09x/list-mock-ignored.log`). `architecture/test-inventory.md` records these totals and the updated suite descriptions.

## Migration, security, and documentation

- Migration: additive. The existing `cutoff_disposition` field gains the value `operator_declared_unknown`; no response field is added or removed, no config key or date format moves, and operator unknown entries that previously resolved nothing now resolve with preserved provenance. Caller overrides, dated operator entries, and invalid-date errors are unchanged.
- Security: no new input, output, network path, trust marker, or file write; the operator declaration still validates fail-closed for invalid dated cutoffs and is only resolved as an undated operator origin.
- Documentation: `docs/knowledge-delta-cutoffs.md`, `docs/config.md`, `docs/tool-matrix.md`, and `architecture/test-inventory.md` state the operator unknown resolution, `operator_declared_unknown` disposition, preserved provenance, `no_cutoff_resolved` empty state, origin-aware warning wording, and `published_only` suppression.

## Known limitations

- With the baseline `agent-trial/kb/operator.toml`, `op_unknown_precision_model` requests an index refresh on a disabled index, so the unchanged M080 priority reports `empty_state_reason: index_disabled`; the added `op_unknown_precision_live_no_timestamp` and `op_unknown_precision_index_empty` probes record `no_cutoff_resolved` and the operator-declared warning wording.
- `cutoff_basis` and `confidence` remain `upper_bound`-only and are suppressed under `published_only`; both paths are pinned by unit tests and the `op_unknown_precision_published_only` probe.
- The 48-probe model-name matrix uses the index-refresh configuration under `agent-trial/kb/index.toml` for deterministic offline comparison and shows 0 diffs.

## Record reconciliation

M093 is corrective to M050, M064, M080, and M090, all `closed` and left unmodified; their records do not claim operator unknown cutoffs are caller-only and no cross-reference was required. M091, M092, and M094 close with it on implementation commit `6f6c549`. M021 stays `proposed`, so the corrective addendum stays `active`. No closed record was reopened.

## Recommendation

Close M093. The defect is proven by retained pre-fix unit, catalog, and config failures, both mutations fail and restore byte-identically, the focused suites and canonical gate passed (`GATE_EXIT: 0`), and fresh live probes show operator unknown resolution with preserved provenance, `operator_declared_unknown` disposition, operator-worded warnings, caller-override precedence, unchanged model-name parity, and unchanged advertised surface.
