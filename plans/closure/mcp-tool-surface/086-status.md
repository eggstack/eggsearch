# M086 Cutoff Date Spelling Strictness — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/086-cutoff-date-spelling-strictness.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M086

Implementation: M086 implementation commit `b817bbf` on `release/v0.4.5` above `c1ba0a8` (registration `c1ba0a8`, planning baseline `b67c590`, `eggsearch 0.4.5`).

Decision authority: ADR-0006 (deterministic identity and ordering), ADR-0020 (model cutoff resolution), and ADR-0022 (the MCP tool surface and its response contract) are untouched. M086 changes only cutoff date spelling validation after surrounding-whitespace trimming; no schema, response field, warning code, config key, tool, provider, catalog row, or advertised byte changed.

## Defect

The 2026-12-18 agent trial r9 audit of `b67c590` (`~/eggsearch-evidence/2026-12-18/agent-trial-r9/`, audit summary `~/eggsearch-evidence/2026-12-18/agent-trial-r9/audit-r9.txt`) found two linked defects in the shared cutoff date parser:

- D1: `parse_day` accepted any input of length at least 10 by slicing the first ten bytes, and `parse_calendar_date` never compared the parsed normalized spelling with the supplied trimmed input. Probe `kb-probes/kbm_override_trailing_iso.json` supplied `cutoff_override.date: "2025-06-01T00:00:00Z"` with day precision and succeeded as `2025-06-01`; `kbm_override_trailing_junk.json` supplied `"2025-06-01xyz"` and succeeded the same way; non-canonical day/month/year spellings such as `+123`, `+2025-06`, and `2025-6-01` normalized to a different spelling; and operator `[knowledge_delta.cutoffs.<model>]` trailing-junk dates passed config load through the same parser.
- D2: tests covered the three valid spellings, missing dates, one mismatch, and impossible dates, but no test supplied trailing non-whitespace characters or a spelling that parsed to a different normalized string at either the caller-override or operator-config level.

Pre-fix regressions failed as recorded: `cutoff_override_rejects_trailing_and_noncanonical_date_spellings_with_repair_metadata` failed (0 passed, 1 failed, 78 filtered; `~/eggsearch-evidence/2026-12-18/m086/pre-fix-knowledge_delta_brief.log`) and `operator_cutoff_config_requires_exact_date_spelling` failed (0 passed, 1 failed, 111 filtered; `~/eggsearch-evidence/2026-12-18/m086/pre-fix-config_validation.log`).

## Change

1. `src/core/knowledge_delta.rs` (1,556 lines / 50,112 bytes, SHA-256 `6b91adb0732d6bfeb8128147f2ea2e6857bf6b351b6244d979fdeb8f8b3e403d`): `parse_calendar_date` now requires `date.normalized().as_deref() == Some(trimmed)` and returns `then_some(date)`; `parse_day` now requires `raw.len() == 10` and parses the whole raw input. Surrounding whitespace is still trimmed and accepted consistently with `parse_implied_date`; every other trailing or non-canonical spelling is rejected with the existing `invalid_semantic_value` error, field `cutoff_override.date`, message `cutoff_override: date does not match precision`, accepted list, and `unknown` precision behavior.
2. Regressions in `tests/knowledge_delta_brief.rs` (suite 78 -> 79) and `tests/config_validation.rs` (suite 111 -> 112): the caller-override test covers day `2025-06-01T00:00:00Z`, `2025-06-01xyz`, `2025-6-01`, `2025-06-1`; month `2025-06-01`, `2025-06x`, `+2025-06`; year `2025x`, `+123`, `02025`, asserting each returns `invalid_semantic_value`, the existing message/field/accepted list; whitespace-padded valid spellings were added to `cutoff_override_accepts_date_spelling_for_each_precision`; the operator-config test (`operator_cutoff_config_requires_exact_date_spelling`) rejects trailing-junk operator dates at `validate()` and proves exact and trimmed spellings validate; it did not call the resolution path, and M090 later renamed it to `operator_cutoff_config_rejects_trailing_date_and_loads_exact_spelling` and added resolution coverage (see Correction note (M090)).
3. Documentation in the same commit: `docs/knowledge-delta-cutoffs.md` states surrounding whitespace is trimmed and any other spelling deviation is rejected; `docs/config.md` states the operator date is trimmed and must spell its precision exactly. Plan WP4 was updated to record the `parse_day` length-guard mutation observation truthfully.

## Correction note (M090)

Corrected 2026-12-18 by M090 (`plans/implementation/mcp-tool-surface/090-cutoff-date-year-range-strictness-and-record-reconciliation.md`; closure `plans/closure/mcp-tool-surface/090-status.md`, evidence `~/eggsearch-evidence/2026-12-18/m090/`). The M086 plan WP2 cites `operator_cutoff_config_rejects_trailing_date_and_loads_exact_spelling`, but the test delivered at M086 was named `operator_cutoff_config_requires_exact_date_spelling`; it called only `cfg.validate()` and did not prove resolution, so the original Change item's "load and resolve" claim overstated coverage. M090 renames the test to the plan-named `operator_cutoff_config_rejects_trailing_date_and_loads_exact_spelling` and extends it to validate and resolve exact and trimmed operator cutoffs through `resolve_cutoff` with operator-origin, precision, and normalized-date assertions, alongside signed/zero-year rejection and boundary/whitespace cases.

The M086 plan WP2 reject list also included `2025-06-01\n`, contradicting the M086 non-goal that surrounding whitespace stays accepted and the parser's trim rule. The delivered M086 test omitted that newline rejection and accepted surrounding spaces; this closure did not repeat the newline rejection claim. M090 records the deviation and extends caller and operator whitespace acceptance to surrounding spaces, newline, and tab. M090 also enforces the four-digit `0001..=9999` year range at day and month precision, so signed and zero-year month/day spellings are rejected with the existing caller and operator errors. M086 remains `closed` as the historical milestone; the corrective is M090.

## Mutation evidence

- Reverting the normalized-equality check in `parse_calendar_date` made `cutoff_override_rejects_trailing_and_noncanonical_date_spellings_with_repair_metadata` fail (0 passed, 1 failed, 78 filtered, cargo exit 101; `~/eggsearch-evidence/2026-12-18/m086/mutation-normalize-equality.log`); restored byte-identically to SHA-256 `6b91adb0732d6bfeb8128147f2ea2e6857bf6b351b6244d979fdeb8f8b3e403d` (`m086/fix-hashes.txt`, `m086/restored-hash.txt`).
- Reverting the `parse_day` exact-length guard alone left the regression passing (1 passed, cargo exit 0; `~/eggsearch-evidence/2026-12-18/m086/mutation-day-length.log`) because normalized spelling equality already rejects the non-canonical spelling and the only direct caller slices ten bytes; the guard stays as defense in depth and this observation is recorded rather than claimed as a failed mutation.

## Live post-fix probes

The fresh 190-probe r10 trial (`~/eggsearch-evidence/2026-12-18/agent-trial-r10/`, audit `audit-r10.txt`, verification `live-r10-verification.txt`) ran the fixed binary at `b817bbf`/`aad035c`/`66adf68`:

- `kb-probes kbm_override_trailing_iso` and `kbm_override_trailing_junk` now return `is_error: true`, code `invalid_semantic_value`, field `cutoff_override.date`, message `cutoff_override: date does not match precision`, and the existing accepted list; `kbm_override_trailing_space` still resolves day `2025-06-01` as `caller_override`; `kbm_override_beats_catalog` still resolves `2024-01-01`; `val_kb_bad_override_date_feb30` and `val_kb_bad_override_month13` still reject.
- Startup with `r10-operator-bad-junk.toml` and `r10-operator-bad-iso.toml` exits 1 with `Error: config error: [knowledge_delta.cutoffs.operator-model-alpha] date does not match precision day`; the valid `r10-operator.toml` starts and serves the operator probes.
- Model-name resolution parity: matrix_diff_count 0 across kb-probes (48 non-error of 64 probes), operator-probes (12 non-error of 13), ts-probes, ts2-probes, index-probes, index2-probes, scenario-base, scenario-ts, brief32-probes, and compact-probes; only the two now-rejected trailing-spelling probes differ by design.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test knowledge_delta_brief` | 79 passed, 0 failed (`m086/post-fix-knowledge_delta_brief.log`; pre-fix 78 filtered + 1 failed) |
| `cargo test --locked --all-features --test config_validation` | 112 passed, 0 failed (`m086/post-fix-config_validation.log`; pre-fix 111 filtered + 1 failed) |
| `cargo test --locked --all-features --test knowledge_delta_catalog` | 40 passed, 0 failed (`m086/focused-knowledge_delta_catalog.log`) |
| `cargo test --locked --all-features --test knowledge_delta_quality` | 6 passed, 0 failed (`m086/focused-knowledge_delta_quality.log`) |
| `cargo test --locked --all-features --test knowledge_delta_index` | 17 passed, 0 failed (`m086/focused-knowledge_delta_index.log`) |
| `cargo test --locked --all-features --test knowledge_delta_discovery` | 10 passed, 0 failed (`m086/focused-knowledge_delta_discovery.log`) |
| shared focused suites `mcp_tool_contract` / `static_guards` / `mcp_schema_slimming` | 34 / 87 / 38 passed (final shared logs `m088/focused-*.log`; at M086 implementation stage `mcp_schema_slimming` was 37 in `m086/focused-mcp_schema_slimming.log`) |
| `cargo fmt --check` | passed with no output (`m088/fmt-check.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 104 test result lines: 7,278 passed, 0 failed, 32 ignored (`~/eggsearch-evidence/2026-12-18/m086-m088/gate-impl.log`; closing re-run in `m086-m088/gate-closing.log`) |

Test-list measurements on 2026-12-18: `cargo test --locked --all-features -- --list` counted 7,306 tests and `-- --list --ignored` counted 32 (`~/eggsearch-evidence/2026-12-18/m088/list-all-features.log`, `list-all-features-ignored.log`); `--features mock` counted 7,252 tests and 6 ignored (`list-mock.log`, `list-mock-ignored.log`). `docs/test-inventory.md` records these measured totals and the updated suite counts.

## Migration, security, and documentation

- Migration: no response schema or config schema changed. Spellings previously accepted only by truncation or normalization are now rejected with the existing repairable error; surrounding whitespace remains accepted; valid exact day/month/year spellings, provider timestamps, catalog dates, and unknown precision keep resolving. No config migration, fixture change, or catalog data change is needed.
- Security: no new input, network path, trust marker, or file write; the parser remains bounded and allocation-light.
- Documentation: `docs/knowledge-delta-cutoffs.md` and `docs/config.md` state the exact-spelling-only rule after trimming and the fail-closed config behavior; `docs/test-inventory.md` records the measured counts.

## Known limitations

- Reverting only the `parse_day` exact-length guard leaves the regression passing because `parse_calendar_date` normalized equality is the load-bearing check; the guard stays as defense in depth.
- Surrounding whitespace is deliberately trimmed and accepted; only non-whitespace spelling deviations are rejected.

## Record reconciliation

M086 is corrective to M014 and closed M050/M064/M080 without reopening them. M079-M085 remain `closed` and unmodified. M021 stays `proposed`, so the corrective addendum stays `active`.

## Recommendation

Close M086. The date-spelling defect is proven by pre-fix failing regressions, post-fix focused suites, a byte-identical mutation restore (with the `parse_day` observation recorded truthfully), the canonical gate exit 0, and the fresh r10 live probes with zero model-name-matrix differences.
