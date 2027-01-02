# M091 Nothing-Retained Recommended Action Truth — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/091-nothing-retained-recommended-action-truth.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M091

Implementation: M091 implementation commit `6f6c549011eb1978b387a916444fcc94c2d9a40a` on `release/v0.4.5` above `b981931` (registration `b981931`, planning baseline `53a31e3`, `eggsearch 0.4.5`).

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. M091 changes only the default `recommended_action` string for `WarningCode::NothingRetained`; no warning code, message, severity, warning shape, retain rule, response field, schema, config key, error, tool, provider, or advertised byte changed.

## Defect

`WarningCode::NothingRetained` defaulted to `Retry the retain call with refresh=live so live candidates can be written.` The 2026-12-23 agent-trial baseline probes `kb_retain_again` and `kb_seed_hn` both sent `refresh: "live"` with `retain: true`, wrote no record, and received that recommendation beside `retain: {requested:true, retained:0, skipped:0, skipped_reasons:{}}` and the unchanged message `no index record was written; no delta candidate was selected`. The retain path writes only a delta that is cacheable, live-checked, not expanded, and dated by a provider index (`src/meta/knowledge_delta/retain.rs`), so the advice contradicted both the request and the write rule. Existing tests asserted only that a recommendation was present or checked severity; none checked the recommendation against the retain outcome.

## Change

1. `src/core/warning.rs`: `WarningCode::NothingRetained` now returns `Read retain.skipped_reasons and the returned deltas; only cacheable, live-checked, non-expanded deltas dated by a provider index are written.` Every other default recommendation is unchanged.
2. `src/core/warning/tests.rs`: added `nothing_retained_recommendation_states_the_write_rule`, which asserts the neutral write rule, the `retain.skipped_reasons` pointer, and the absence of `refresh=live`.
3. `tests/knowledge_delta_brief.rs`: added `live_retain_without_a_cutoff_does_not_ask_for_refresh_live_again`, which drives a live retain with no resolved cutoff and asserts the unchanged warning message, retain counts, typed code, and corrected action; the suite count rose from 79 to 80.
4. Documentation in the same commit: `architecture/test-inventory.md` records the 2026-12-23 measured counts (all-features 7,379 / 32 ignored; mock 7,325 / 6) and updates the affected suite descriptions. `docs/tool-matrix.md` and `docs/config.md` already described the structured-warning action and `retain.skipped_reasons` contract, so M091 needed no prose change beyond the inventory.

## Mutation evidence

- Pre-fix regressions failed as retained: `m091/pre-fix-unit.log` (`nothing_retained_recommendation_states_the_write_rule`, 0 passed; 1 failed; 4,206 filtered) and `m091/pre-fix-integration.log` (`live_retain_without_a_cutoff_does_not_ask_for_refresh_live_again`, 0 passed; 1 failed; 79 filtered).
- Restoring the old recommendation made `m09x/mutation-m091-unit.log` (exit 101) and `m09x/mutation-m091-integration.log` (exit 101) fail the matching regressions; `src/core/warning.rs` was restored byte-identically to SHA-256 `2a311dcabad06ebdb1ac44b6cd86836840b48544b701422c9d02dfa2697d6aa3` (before and after hashes in `m09x/mutation-summary.txt`).

## Live post-fix probes

The fixed full-feature binary (`m09x/build.log`, `BUILD_EXIT: 0`; `target/debug/eggsearch` SHA-256 `2b456bf33756b3d404fb1393913eac2ae5b3e7aed1d5e4f3bb62c5f8bef5cf62`; `eggsearch 0.4.5`) ran fresh probes under `~/eggsearch-evidence/2026-12-23/m091/` with `m091/index.toml` (baseline index-enabled configuration and copied baseline `m091/index-db/knowledge.sqlite`, directory mode 700 and database mode 600) and `m091/plan_kb_live.json`. The 7 named probes (10 files including metadata) each carry `probe_id`, `date: 2026-12-23`, `version: 0.4.5`, and `egress_class: direct`; `m091/trial.log` ends `TRIAL_COMPLETE`.

- `kb_seed_hn` and `kb_retain_again` both return `model_resolution` unchanged from the baseline, `retain: {requested:true, retained:0, skipped:0, skipped_reasons:{}}`, the unchanged message `no index record was written; no delta candidate was selected`, and the corrected action `Read retain.skipped_reasons and the returned deltas; only cacheable, live-checked, non-expanded deltas dated by a provider index are written.`
- The other five probes (`kb_conflict_model_live`, `kb_live_no_model`, `kb_read_after_seed`, `kb_read_other_topic`, `kb_related_after_seed`) show no model-resolution regression.
- `m09x/audit.py` reports zero errors across the retained M091-M094 evidence (`m09x/audit-m09x.txt`), including baseline compact `tools/list` SHA-256 `a317cb917bdea574340445b3424711a99f882b708a03740cfe5d30083af98c83` and 48 model-matrix probes compared with zero differences.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib` | 4,216 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test knowledge_delta_brief` | 80 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test config_validation` | 112 passed, 0 failed (`m09x/focused.log`) |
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

- Migration: none. M091 changes one default prose string; no config schema, request/response schema, warning code, warning shape, retain count, skip reason, or advertised byte moves.
- Security: no new input, output, network path, trust marker, or file write; retain's cacheable/live-checked/non-expanded/provider-index rules are unchanged.
- Documentation: `architecture/test-inventory.md` carries the measured counts and affected suite descriptions; existing `docs/tool-matrix.md` and `docs/config.md` already state the structured-warning action and retain-report contract.

## Known limitations

- The live retain probes require an index-enabled configuration; `m091/index.toml` copies the baseline index-enabled configuration and database because a default index-disabled configuration rejects `retain: true`, so the live probes cannot exercise the write path on the default config.
- The new action states the shared write conditions and points at `retain.skipped_reasons`; it does not branch per skip reason, and every other warning code keeps its existing recommendation.

## Record reconciliation

M091 is corrective to M052 and M056, both `closed` and left unmodified; M085 and M087-M090 stay `closed`; M091-M094 close together on implementation commit `6f6c549`. M021 stays `proposed`, so the corrective addendum stays `active`. No closed record was reopened.

## Recommendation

Close M091. The defect is proven by pre-fix unit and integration failures, both mutations fail and restore byte-identically, the focused suites and canonical gate passed (`GATE_EXIT: 0`), and the fresh live retain probes show the corrected neutral recommendation with unchanged message, retain counts, skip reasons, model resolution, and advertised surface.
