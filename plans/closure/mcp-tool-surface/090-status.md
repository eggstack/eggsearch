# M090 Cutoff Date Precision Year-Range Strictness and M086 Record Reconciliation — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/090-cutoff-date-year-range-strictness-and-record-reconciliation.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M090

Implementation: M090 implementation commit `64bef82` on `release/v0.4.5` above `50c2886` (registration `cf881a8`, planning baseline `14f7aac`, `eggsearch 0.4.5`).

Decision authority: ADR-0006 (deterministic identity and ordering), ADR-0020 (model cutoff resolution), and ADR-0022 (the MCP tool surface and its response contract) are untouched. M090 changes only cutoff date year-range validation at day and month precision, its regressions, documentation, and the M086 closure record correction; no date format, precision enum, trim policy, precedence, derivation, warning code, response field, schema, config key, accepted-spellings list, error code/message/field, provider timestamp parser, catalog parser, tool, provider, or advertised byte changed.

## Defect

The 2026-12-18 post-closure audit of M086-M088 (`~/eggsearch-evidence/2026-12-18/audit-m086-m088/`) found that `parse_calendar_date` normalized-equality allowed signed and year-zero spellings at month and day precision while `parse_year` already rejected them:

- `parse_day` parsed via `NaiveDate::parse_from_str` and `parse_month` parsed a four-byte year with no `1..=9999` range check; `CalendarDate::normalized` formats the year with `{:04}`, so `-001` and `0000` compare equal to the supplied `-001-01`, `0000-01`, `-001-01-01`, and `0000-01-01`.
- Audit probes `edge_month_neg001`, `edge_month_0000`, `edge_day_neg001`, and `edge_day_0000` resolved as caller cutoffs while `edge_year_0000` was rejected; operator config `operator-edge.toml` with `date = "-001-01"` and `precision = "month"` passed config validation and started the server.
- M086 record discrepancies: the M086 plan WP2 cites `operator_cutoff_config_rejects_trailing_date_and_loads_exact_spelling`, which existed in no file; the delivered test was `operator_cutoff_config_requires_exact_date_spelling` and called only `cfg.validate()` without proving resolution, while the M086 closure claimed exact and trimmed operator spellings "load and resolve". The M086 plan reject list also included `2025-06-01\n`, contradicting its non-goal that surrounding whitespace stays accepted and the parser's trim rule; the delivered test omitted the newline rejection and accepted spaces, which the closure did not repeat.

Pre-fix regressions failed as recorded: `cutoff_override_rejects_trailing_and_noncanonical_date_spellings_with_repair_metadata` failed with `accepted day date "-001-01-01"` (0 passed, 1 failed, 78 filtered; `~/eggsearch-evidence/2026-12-18/m090/pre-fix-knowledge_delta_brief.log`) and `operator_cutoff_config_rejects_trailing_date_and_loads_exact_spelling` failed on `cfg.validate().unwrap_err()` because signed/zero-year day was accepted (0 passed, 1 failed, 111 filtered; `m090/pre-fix-config_validation.log`).

## Change

1. `src/core/knowledge_delta.rs` (1,558 lines / 50,196 bytes, SHA-256 `aed2118c42f19f75e422cd05cbd75ef602ce153933362d2a592b46c230dd6648`): added the shared `year_in_range` helper enforcing `1..=9999`; `parse_day` checks the chrono-parsed year, `parse_month` checks the parsed four-byte year, and `parse_year` uses the same helper. `parse_calendar_date` normalized equality, trim policy, `unknown` precision, and every error surface remain unchanged; the parser stays bounded and allocation-light.
2. `tests/knowledge_delta_brief.rs` (79 tests / 4,041 lines / 146,841 bytes, SHA-256 `1dca92425abf03fb8b423471221424481fb9ee0767eaf1cecb51643004067a1c`): `cutoff_override_accepts_date_spelling_for_each_precision` now also covers boundary spellings `0001-01-01`, `9999-12-31`, `0001-01`, `9999-12`, `0001`, `9999`, and surrounding newline/tab, asserting the resolved `cutoff_date`, precision, and `caller_override` basis; `cutoff_override_rejects_trailing_and_noncanonical_date_spellings_with_repair_metadata` now rejects day `-001-01-01`/`0000-01-01`, month `-001-01`/`0000-01`, and year `-001`/`0000` with the existing error/field/message/repair accepted list.
3. `tests/config_validation.rs` (112 tests / 1,671 lines / 52,956 bytes, SHA-256 `dfeb741dae46ef43e6fc67e295fdf86ac950a07c8ed36083c5c1d53d0d3d9790`): renamed `operator_cutoff_config_requires_exact_date_spelling` to the plan-named `operator_cutoff_config_rejects_trailing_date_and_loads_exact_spelling`; rejects trailing/non-canonical plus signed/zero-year month/day/year operator dates with the existing fail-closed config error; accepts exact and trimmed (spaces, newline, tab) boundary and ordinary spellings, proves each loads, and resolves through `resolve_cutoff` with operator origin, precision, and normalized-date assertions.
4. Documentation in the same commit: `docs/knowledge-delta-cutoffs.md:124` and `docs/config.md:793` state that the four-digit `YYYY` year runs from `0001` to `9999` after trimming; the accepted spellings list and repair metadata are unchanged. `docs/test-inventory.md` updates the `knowledge_delta_brief` and `config_validation` descriptions.
5. Record reconciliation in the same commit: `plans/closure/mcp-tool-surface/086-status.md` corrected in place (M022 precedent) to name the actual test at M086, distinguish validation from resolution, record the newline reject-list deviation against the plan's non-goal and trim rule, and reference M090 evidence.

## Mutation evidence

- Pre-fix regression failures: `m090/pre-fix-knowledge_delta_brief.log` (`accepted day date "-001-01-01"`, 0 passed, 1 failed, 78 filtered, exit 101) and `m090/pre-fix-config_validation.log` (0 passed, 1 failed, 111 filtered, exit 101).
- Reverting the year-range check in `parse_month` made `cutoff_override_rejects_trailing_and_noncanonical_date_spellings_with_repair_metadata` fail with `accepted month date "-001-01"` (0 passed, 1 failed, 78 filtered, cargo exit 101; `m090/mutation-month-range.log`); restored byte-identically to SHA-256 `aed2118c42f19f75e422cd05cbd75ef602ce153933362d2a592b46c230dd6648`.
- Reverting the year-range check in `parse_day` made the same regression fail with `accepted day date "-001-01-01"` (0 passed, 1 failed, 78 filtered, cargo exit 101; `m090/mutation-day-range.log`); restored byte-identically to the same hash.
- Original and restored hashes are recorded in `m090/fix-hashes.txt` and `m090/restored-hashes.txt`; the restored source was compared byte-for-byte with the pre-mutation copy.

## Live post-fix probes

The fixed binary built from implementation commit `64bef82` (`m090/build.log`, `BUILD_EXIT: 0`; `eggsearch 0.4.5`; SHA-256 `3ec9a6e92dd49cdced7064824b535e34b621d18f8406f24bc5e7bcf7a64d017c`) ran fresh probes under `~/eggsearch-evidence/2026-12-18/m090/`. Every probe JSON carries `probe_id`, `date: 2026-12-18`, `version: 0.4.5`, and `egress_class: direct`; all four trial logs end `TRIAL_COMPLETE` with exit 0; `m090/audit_m090.py` reports `violations 0` (`m090/audit-m090.txt`, `m090/audit-m090-run.log`).

- Caller edge probes (`m090/plan_edge_dates.json`, 16 probes): `edge_month_neg001` (`-001-01`), `edge_month_0000` (`0000-01`), `edge_day_neg001` (`-001-01-01`), `edge_day_0000` (`0000-01-01`), `edge_year_neg001` (`-001`), and `edge_year_0000` (`0000`) all return `is_error: true`, code `invalid_semantic_value`, field `cutoff_override.date`, message `cutoff_override: date does not match precision`, and the unchanged accepted spellings list in both `repair.accepted` and `accepted`.
- Valid caller spellings resolve: `control_month_2025_06` (`2025-06`); boundary day `0001-01-01` and `9999-12-31`; boundary month `0001-01` and `9999-12`; boundary year `0001` and `9999`; trimmed day `\n2025-06-01\t` -> `2025-06-01`, trimmed month ` 2025-06 ` -> `2025-06`, trimmed year `\t2025\n` -> `2025`; each reports `status: resolved`, `cutoff_basis: caller_override`, `origin: caller_override`, and matching precision.
- Valid operator cutoffs (`m090/operator-valid-boundary-trim.toml`, 3 probes): `op_boundary_day_low_trim` (trimmed `0001-01-01` day), `op_boundary_month_high` (`9999-12` month), and `op_boundary_year_low_trim` (trimmed `0001` year) all resolve with `origin: operator`, `cutoff_basis: published`, and matching normalized date and precision.
- Bad operator startup configs: six configurations with signed/zero-year month, day, and year dates plus the audit `operator-edge.toml` all exit 1 before serving with `Error: config error: [knowledge_delta.cutoffs.example-model] date does not match precision <month|day|year>` (`m090/startup-checks.log` and `m090/startup-*.json` records with probe/dates/version/egress metadata).
- Model-name matrix parity: `kb-probes` (64 probes) and `operator-probes` (13 probes) have `diff_count 0` against the retained r10 probes for error signature and `model_resolution`; `tools/list` has 9 tools and SHA-256 `d012af8d9e012df110ef3e3240c5cf57097f6441632ce941ff41b144ca927ee5`, matching r10, so schemas and advertised bytes are unchanged.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test knowledge_delta_brief` | 79 passed, 0 failed (`m090/post-fix-knowledge_delta_brief.log`; pre-fix 78 filtered + 1 failed) |
| `cargo test --locked --all-features --test config_validation` | 112 passed, 0 failed (`m090/post-fix-config_validation.log`; pre-fix 111 filtered + 1 failed) |
| `cargo test --locked --all-features --test knowledge_delta_catalog` | 40 passed, 0 failed (`m090/focused-knowledge_delta_catalog.log`) |
| `cargo test --locked --all-features --test knowledge_delta_quality` | 6 passed, 0 failed (`m090/focused-knowledge_delta_quality.log`) |
| `cargo test --locked --all-features --test knowledge_delta_index` | 17 passed, 0 failed (`m090/focused-knowledge_delta_index.log`) |
| `cargo test --locked --all-features --test knowledge_delta_discovery` | 10 passed, 0 failed (`m090/focused-knowledge_delta_discovery.log`) |
| `cargo test --locked --all-features --test mcp_tool_contract` | 34 passed, 0 failed (`m090/focused-mcp_tool_contract.log`) |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 38 passed, 0 failed (`m090/focused-mcp_schema_slimming.log`) |
| `cargo test --locked --all-features --test static_guards` | 87 passed, 0 failed (`m090/focused-static_guards.log`) |
| `cargo fmt --check` | passed with no output (`m090/fmt-check.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` (`m090/planning-consistency.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 104 test result lines: 7,280 passed, 0 failed, 32 ignored (`m090/gate-impl.log`; closing re-run `m090/gate-closing.log`) |

Test-list measurements on 2026-12-18: `cargo test --locked --all-features -- --list` counted 7,308 tests and `-- --list --ignored` counted 32 (`m090/list-all-features.log`, `m090/list-all-features-ignored.log`); `--features mock` counted 7,254 tests and 6 ignored (`m090/list-mock.log`, `m090/list-mock-ignored.log`). `docs/test-inventory.md` records these measured totals and the updated suite descriptions; the counts are unchanged from M089 because M090 extends and renames existing tests only.

## Migration, security, and documentation

- Migration: no request or response schema, config schema, date format, precision enum, warning code, config key, tool, provider, or advertised byte changed. Month and day dates with years outside `0001..=9999` were previously accepted only through unnormalized signed/zero spellings and are now rejected with the existing caller repair envelope and operator fail-closed config error; valid boundary and whitespace-padded spellings keep resolving. No config migration, fixture change, catalog edit, or provider change is needed.
- Security: no new input, output, network path, trust marker, or file write; the parser rejects additional invalid dates and remains bounded and allocation-light.
- Documentation: `docs/knowledge-delta-cutoffs.md`, `docs/config.md`, and `docs/test-inventory.md` state the four-digit `0001` to `9999` year range and the updated coverage; `plans/closure/mcp-tool-surface/086-status.md` carries the in-place M090 correction note.

## Known limitations

- The rejected spellings are signed and year-zero month/day spellings (plus year spellings that `parse_year` already rejected); valid four-digit spellings, provider timestamps, catalog dates, and `unknown` precision behavior are unchanged.
- Caller and operator live probes use `refresh: index` so resolution is deterministic and offline; provider-timestamp and catalog-date behavior is verified by the focused `knowledge_delta_catalog`, `knowledge_delta_quality`, `knowledge_delta_index`, and `knowledge_delta_discovery` suites rather than by network probes.
- M090 corrects the M086 closure record in place and does not reopen M086; the historical M086 mutation logs and test names in its record remain historical.

## Record reconciliation

M090 is corrective to M086, which stays `closed` and is corrected in place with a dated M090 correction note (M022 precedent); M087 and M088 stay `closed` and unmodified by M090, M089 stays `closed`, M079-M085 stay `closed`, and M021 stays `proposed`, so the corrective addendum stays `active`.

## Recommendation

Close M090. The signed/zero-year cutoff defect is proven by pre-fix failing regressions at both caller and operator levels, post-fix focused suites and formatter/planning checks, two per-parser mutations each failing and restoring byte-identically, the canonical gate exit 0, and fresh live probes showing rejected signed/zero-year month/day spellings, resolved boundary/trimmed caller and operator spellings, fail-closed bad operator startup, unchanged model-name matrix parity, and unchanged advertised surface.
