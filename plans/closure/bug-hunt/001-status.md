# M001 Cycle 1 Cross-Subsystem Defect Correctives — Closure Evidence

Status: closed

Source plan: `plans/implementation/bug-hunt/001-cycle-1-cross-subsystem-defect-correctives.md`

Roadmap: `plans/subsystems/repository-bug-hunt-roadmap.md`, row M001

Implementation: M001 commits `38fb0ab01ce88e59df74ef58ad0638039488b474` (F1–F30 and documentation sync), `f6c6d20e9dda20c4d31c3ad8292845cf2526735d` (F31 and traceability), and `3ddb8690dff0babb6c8c6ea9856e528928304c8a` (test-inventory count sync and dependency waiver renewal) on `release/v0.4.5` above `4fa2d35476823217938798a65b463040eb997a5d` (planning baseline `4fa2d35476823217938798a65b463040eb997a5d`, `eggsearch 0.4.5`). The closing tree is `3ddb8690dff0babb6c8c6ea9856e528928304c8a`.

Decision authority: ADR-0002 (eggfetch transport ownership), ADR-0004 (typed dependency evidence semantics), ADR-0006 (deterministic retrieval/identity and ordering), ADR-0014 (browser artifact/render bounds), ADR-0022 (nine-tool MCP surface and response contract), and ADR-0030 (browser backend/resource posture) are untouched. No advertised tool name, tool description, response schema, provider routing/ranking policy, fetch safety bound, or deterministic ID semantics changed.

## Defect inventory and corrections

Cycle-1 interrogation confirmed 30 defects (F1–F30); canonical-gate verification on 2026-12-31 confirmed one further defect (F31). Every finding has a fix and a regression test.

| Finding | Change | Regression coverage |
|---|---|---|
| F1 | `src/meta/package_resolver.rs`: normalize `git+` and `.git` sequentially so a `git+https://github.com/o/r` URL drops both without a `.git` suffix. | `normalize_npm_repo_url_strips_git_prefix_without_suffix` in `src/meta/package_resolver.rs` |
| F2 | `src/meta/engines/npm_registry.rs`: parse scoped and unscoped `name@version`, `version:`, and `v:` query tokens through one splitter. | `parse_npm_query_scoped_version_keyword`, `parse_npm_query_scoped_v_keyword`, `parse_npm_query_unscoped_v_keyword` in `src/meta/engines/npm_registry.rs` |
| F3 | `src/meta/engines/maven_central.rs`: three-part `group:artifact:version` coordinates always treat the final segment as the version; the digit heuristic applies only to two-part `artifact:version`. | `parse_maven_query_three_part_release_version`, `parse_maven_query_three_part_v_prefixed_version` in `src/meta/engines/maven_central.rs` |
| F4 | `src/meta/dependency_parse/npm.rs`: npm v1 depth-0 dependencies report `Direct`; nested entries report `Transitive`. | `v1_relations_mark_only_root_direct` in `src/meta/dependency_parse/npm/tests.rs` |
| F5 | `src/meta/dependency_parse/npm.rs`: npm v1 depth truncation emits a `dependency_parse_partial` diagnostic and returns `Partial` when nested dependencies remain; the cap is `V1_MAX_NESTING_DEPTH = 60`. | `v1_depth_truncation_emits_partial_diagnostic` in `src/meta/dependency_parse/npm/tests.rs` |
| F6 | `src/meta/dependency_parse/npm.rs`: only top-level `node_modules/<name>` entries and workspace paths count as direct; nested duplicate copies are transitive. | `nested_duplicate_copy_is_transitive` in `src/meta/dependency_parse/npm/tests.rs` |
| F7 | `src/meta/dependency_parse/npm.rs`: path-keyed workspace entries use a non-empty declared `entry["name"]` as identity, falling back to the path only when absent. | `workspace_path_entry_uses_declared_name` in `src/meta/dependency_parse/npm/tests.rs` |
| F8 | `src/meta/dependency_parse/dotnet.rs`: clear `version_text` at reference start and after child `<Version>` consumption so a later reference cannot inherit it. | `child_version_does_not_leak_to_next_reference` in `src/meta/dependency_parse/dotnet.rs` |
| F9 | `src/meta/dependency_parse/containers.rs`: register a stage alias even when its base image is a known stage, so later `FROM <alias>` chains stay internal. | `stage_alias_chain_stays_internal` in `src/meta/dependency_parse/containers.rs` |
| F10 | `src/meta/dependency_parse/yarn_berry.rs`: split a resolution at the separator after the optional scope, preserving patch selectors and SSH references containing `@`. | `split_resolution_handles_patch_and_ssh_references` in `src/meta/dependency_parse/yarn_berry.rs` |
| F11 | `src/meta/dependency_parse/yarn_berry.rs`: classify `git+*` resolutions as git/URL references with preserved provenance and confidence. | `git_prefixed_protocol_is_classified_as_url_reference` in `src/meta/dependency_parse/yarn_berry.rs` |
| F12 | `src/meta/dependency_parse/pnpm.rs` and `pnpm_v9.rs`: extract only the `integrity` field value from inline resolutions, independent of field order and extra fields. | `v6_direct_matching_requires_exact_version_and_extracts_integrity` in `src/meta/dependency_parse/pnpm/tests.rs` |
| F13 | `src/meta/dependency_parse/pnpm.rs` and `pnpm_v9.rs`: mark direct only when the stripped importer version equals the parsed package version and keep the requirement only for that match. | `v6_direct_matching_requires_exact_version_and_extracts_integrity` in `src/meta/dependency_parse/pnpm/tests.rs`; `v9_peer_suffixed_importer_matches_stripped_version` in `src/meta/dependency_parse/pnpm_v9.rs` |
| F14 | `src/meta/local_symbols.rs`: strip leading generics and `where` clauses from Rust impl targets. | `rust_generic_and_where_impl_targets_are_clean` in `src/meta/local_symbols.rs` |
| F15 | `src/meta/local_symbols.rs`: parse `const`, `async`, `unsafe`, and `extern "ABI"` Rust function qualifiers. | `rust_function_qualifiers_are_parsed` in `src/meta/local_symbols.rs` |
| F16 | `src/meta/local_symbols.rs`: reset `cfg(test)` attribute state after the attributed module ends. | `cfg_test_state_resets_after_attributed_module` in `src/meta/local_symbols.rs` |
| F17 | `src/meta/local_symbols.rs`: derive related-test hints from the full filename stem via `rsplit_once('.')`. | `related_hints_use_full_stem_for_multi_dot_files` in `src/meta/local_symbols.rs` |
| F18 | `src/core/security_applicability.rs`: reserve the budget-note slot so diagnostics never exceed `max_diagnostics`, and clear diagnostics when the budget is zero. | `zero_diagnostic_budget_drops_all_diagnostics` in `tests/security_applicability_contract.rs`; contract suite coverage |
| F19 | `src/platform.rs`: add the `arm` host alias mapping to `armv7` and update the alias contract test. | `host_aliases_cover_supported_targets` in `src/platform.rs` |
| F20 | `src/core/config.rs`: live-mode validation counts SearXNG when `provider_is_available("searxng")` is satisfied. | `validate_accepts_searxng_only_live_configuration`, `validate_rejects_searxng_in_providers_without_instance_in_live_mode` in `src/core/config/tests.rs` |
| F21 | `src/startup.rs`: evaluate `systemd is-system-running` stdout on non-zero exits and recognize `running`/`degraded` as active. | `systemd_running_and_degraded_states_are_active` in `src/startup/tests.rs` |
| F22 | `src/commands/browser_profiles.rs` and `browser_login.rs`: share `PERSISTENT_PROFILES_DISABLED_HINT` naming `[fetch.browser.persistent_profiles]` and `enabled = true`. | `disabled_login_hint_names_persistent_profiles_table` in `src/commands/browser_login.rs` |
| F23 | `src/startup.rs`: treat a Vixie missing-crontab diagnostic (empty stdout, `no crontab for <user>` stderr) as `Ok("")` while preserving real failures. | `missing_crontab_diagnostic_is_an_empty_crontab` in `src/startup/tests.rs` |
| F24 | `src/core/config.rs`: enforce documented browser startup, navigation, post-load, verification, request, DOM, global-concurrency, and per-origin-concurrency maxima in `AppConfig::validate()`; `src/fetch/browser/types.rs` aliases the same constants; `docs/config.md` records the bounds. | `validate_enforces_browser_setting_maximums` in `src/core/config/tests.rs` |
| F25 | `src/meta/advisory_range.rs`: an exact last-affected match wins, otherwise a last-affected list miss falls through to the affected range; an unparseable range stays `Unknown`, a list-only miss stays `NotAffected`. | `last_affected_list_miss_falls_through_to_affected_range`, `last_affected_list_miss_with_unparseable_range_is_unknown` in `src/meta/advisory_range.rs` |
| F26 | `src/meta/dependency_parse/python.rs`: trim whitespace after `==` before tokenizing exact pins. | `exact_pin_allows_whitespace_after_operator` in `src/meta/dependency_parse/python.rs` |
| F27 | `src/meta/version_compare.rs`: parse inline and hyphenated pre-release, development, and post-release suffixes into correct ordering below/above release. | `inline_prerelease_and_post_release_order` in `src/meta/version_compare.rs` |
| F28 | `src/meta/version_compare.rs`: require all-numeric core segments and return `None` for unsupported `^`/`~` range syntax so applicability stays `Unknown`. | `unsupported_range_syntax_returns_none` in `src/meta/version_compare.rs` |
| F29 | `src/meta/version_compare.rs`: parse Maven qualifier prefixes with optional numeric suffixes, rank numeric suffixes within a qualifier below release, and keep lexical tie-breaking for unknown qualifiers. | `maven_qualifier_numeric_suffixes_order_below_release` in `src/meta/version_compare.rs` |
| F30 | `src/meta/engines/osv.rs`: map `last_affected` to inclusive `<=` and `limit` to exclusive `<` (with matching patched range). | `test_last_affected_and_limit_bound_the_window` in `src/meta/engines/osv.rs` |
| F31 | `src/meta/knowledge_delta/document_dating.rs`: day-precision declared dates compare the actual day against the `today + 1 day` ceiling; month/year precision keeps period-start comparison; unknown precision is rejected. | `declared_dates_are_bounded_at_day_precision` in `src/meta/knowledge_delta/document_dating.rs`; existing `declared_dates_outside_the_sanity_bound_are_not_used` in `tests/knowledge_delta_brief.rs` now deterministic |

## Deviations from planned fix directions

- F5: The npm v1 depth cap is explicitly `V1_MAX_NESTING_DEPTH = 60` because `serde_json`'s default 128-container recursion limit raises `Malformed` before a depth-64 check can classify truncation; the regression test uses a 62-level tree that exercises the production path.
- F19: The existing `host_aliases_cover_supported_targets` test was extended rather than duplicating it in a second test.
- F22: The hint moved to the shared `PERSISTENT_PROFILES_DISABLED_HINT` constant in `browser_profiles.rs`, consumed by `browser_login.rs`, with the error-path test in `browser_login.rs`.
- F24: Maxima constants are `pub(crate)` in `src/core/config.rs` with public aliases retained in `src/fetch/browser/types.rs`, avoiding public-surface documentation churn.
- F31: This defect was discovered by the canonical gate on 2026-12-31 (the day-precision bound previously allowed a late-month future date, and the existing test depended on month-end alignment). It was added to the active M001 plan and roadmap/registry traceability before closure rather than reopening or amending closed work.
- The plan's verification commands cited a nonexistent `dependency_evidence_contract` suite; the implementation commit corrected the citation to the existing `dependency_fixtures` suite.
- The `RUSTSEC-2026-0543` chrono waiver review date in `deny.toml` and `docs/dependency-security.md` was renewed from 2026-12-31 to 2027-02-28 because the policy requires a future review date within 60 days of today; chrono v0.4.45 remains in the lockfile through `eggsearch`, `calamine`, `rmcp`, and `schemars`, and the waiver rationale is unchanged.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib` | 4,252 passed, 0 failed (after F31 regression test; F1–F30 run 4,251 passed, 0 failed) |
| `cargo test --locked --all-features --bin eggsearch` | 25 passed, 0 failed |
| Focused behavioral suites (`config_validation`, `dependency_fixtures`, `property_dependency_parse`, `engine_api_conformance`, `engine_parse_conformance`, `security_workflow`, `structured_local_code_intelligence`, `local_workspace_integration`, `mcp_tools`, `security_applicability_contract`, `security_applicability_corpus`, `security_applicability_regression`, `docs_tool_names`, `docs_provider_inventory`, `provider_request_contract`, `static_guards`, `comment_house_style`) | Passed (logs `focused-suites*.log`) |
| `cargo test --locked --all-features --lib declared_dates_are_bounded_at_day_precision` | 1 passed, 0 failed |
| `cargo test --locked --all-features --test knowledge_delta_brief declared_dates_outside_the_sanity_bound_are_not_used` | 1 passed, 0 failed |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | Passed |
| `cargo fmt --check` | Passed |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 107 test result lines: 7,409 passed, 0 failed, 32 ignored; `planning-consistency: ok` (`~/eggsearch-evidence/2026-12-24/m001-bughunt/gate-impl-fix.log`) |

Test-list measurements on 2026-12-31: `--all-features` 7,437 tests / 32 ignored; `--features mock` 7,383 tests / 6 ignored (`~/eggsearch-evidence/2026-12-24/m001-bughunt/list-*.log`). `architecture/test-inventory.md` records these totals.

Two earlier gate attempts are retained as `gate-impl-fix-attempt1.log` (F31's month-end-dependent date-bound failure) and `gate-impl-fix-attempt2.log` (expired waiver review date); both defects were corrected before the retained passing `gate-impl-fix.log`.

## Migration, security, and documentation

- Migration: none; no persisted data, CLI argument, response schema, or provider change.
- Security: corrected OSV window boundaries, applicability fall-through/uncertainty, version comparison, browser config maximum enforcement, and declared-date sanity bounds remove false-safe/panic-adjacent behavior; no new input or outbound path was introduced.
- Documentation: `architecture/security.md`, `docs/config.md`, `docs/dependency-security.md`, `architecture/test-inventory.md`, `CHANGELOG.md`, `deny.toml`, the roadmap, plan, and registry were updated in the implementation, follow-up, and closure commits.

## Known limitations

- F5: npm v1 trees deeper than `V1_MAX_NESTING_DEPTH = 60` report a partial diagnostic rather than enumerating all nested dependencies; this is the explicit parser cap.
- F27–F29: unsupported `^`/`~` range syntax is intentionally `Unknown` rather than approximated.
- No live-network qualification was required for M001; all tests run keyless and offline.

## Record reconciliation

M001 is corrective to closed subsystem workstreams without reopening them. The repository bug-hunt workstream remains active for further cycles; only M001 is closed here. Plan, roadmap, registry, and this closure record flip together in the closure change set, and the registry follow-up records the closure commit SHA. `bugs.md` is deleted and absent from the tree.

## Recommendation

Close M001. All F1–F31 defects have fixes and regression coverage, the focused suites and canonical gate pass, the test inventory matches the re-measured totals, and the closing commit is ready to push to `release/v0.4.5`.
