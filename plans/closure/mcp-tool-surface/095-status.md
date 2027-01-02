# M095 Security Search Package Ecosystem Normalization and Version-Mismatch Truth — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/095-security-search-ecosystem-normalization-and-version-mismatch-truth.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M095

Implementation: M095 implementation commit `60b2b48952612c3b6495abe6afd7f99f500e772a` on `release/v0.4.5` above `f10d0c7` (registration `f10d0c7`, planning baseline `dd660e0`, `eggsearch 0.4.5`), plus clippy follow-up `96cc17eb92869a66caa052695f0bdfe61b07946e` naming the `RecordedPackageQueries` recorder type in `tests/security_workflow.rs`. The closing tree is `fa95fac`.

Decision authority: ADR-0006 (keyless deterministic retrieval) and ADR-0022 (the MCP tool surface and its response contract) are untouched. The change normalizes the existing advertised `PackageEcosystem` vocabulary, validates it before dispatch, maps it to OSV's canonical spelling, and corrects when `version_mismatch` is emitted; no new tool, argument, provider, or `WarningCode` is added and the advertised surface stays at 37,570 bytes (SHA-256 `46343ca5ff9d339c012cd1d2e3cc37ea49859c4ac53da1c6d497a21310ab2716`).

## Defect

`normalize_ecosystem` lowercased the caller's value and returned a display-style string that was passed unchanged to OSV (`src/meta/security_search.rs` -> `src/meta/engines/osv.rs`). OSV requires canonical ecosystem spellings (`crates.io`, `PyPI`, `Go`, `Maven`, `NuGet`, `RubyGems`, `Packagist`, `npm`), so the advertised values `crates_io`, `pypi`, `go`, `maven`, `nuget`, `rubygems`, and `packagist` returned zero advisories or HTTP 400; the same failed lookup emitted `version_mismatch`, and unrecognized ecosystems were accepted silently. Retained 2026-12-24 probes showed the advertised `crates_io` ecosystem returning 0 advisories with a misleading `version_mismatch` while every non-npm ecosystem failed and direct OSV ground truth returned advisories for each.

## Change

1. `src/core/security/identifiers.rs`: `normalize_ecosystem` now accepts the ten advertised `PackageEcosystem` values and their aliases case-insensitively (`crates_io`/`cargo`/`rust`, `javascript`/`node`, `go_modules`, `jvm`, `dotnet`, `packagist`/`composer`/`php`, `oci`/`docker`/`container`, `github_actions`/`gh_actions`/`actions`) and keeps the established display spellings.
2. `src/core/security.rs` and `src/mcp/tools/security_search.rs`: request validation rejects an unrecognized non-blank ecosystem before dispatch, and the tool wrapper maps it to `invalid_semantic_value` with field `ecosystem` and the ten-value accepted vocabulary.
3. `src/meta/security_search.rs`: the package query resolves the ecosystem through `PackageEcosystem::parse(...).osv_ecosystem()` for the operation identity, provider query, and applicability identity. `oci` and `github_actions` have no OSV mapping, skip the package query, and emit `package_security_skipped: ecosystem '<value>' has no OSV advisory mapping`. `version_mismatch` is emitted only after at least one package advisory provider completed successfully, including a zero-result completion; a failed or interrupted lookup emits `package_security_lookup_failed` with no `version_mismatch`.
4. Tests: `tests/security_workflow.rs` adds `package_ecosystem_aliases_reach_osv_under_canonical_spellings`, `unknown_package_ecosystem_rejects_with_field_scoped_repair`, `package_ecosystems_without_osv_mapping_skip_the_lookup`, `failed_package_lookup_does_not_claim_version_mismatch`, `successful_zero_result_package_lookup_keeps_version_mismatch`, and `crates_io_alias_returns_advisories`; `src/core/security_tests.rs` extends `normalize_ecosystem_variants` with canonical, alias, and uppercase assertions.
5. Documentation: `architecture/security.md` documents the alias table, canonical OSV dispatch, skip warning, and `version_mismatch` completion rule; `docs/tool-matrix.md`, `architecture/test-inventory.md`, and `CHANGELOG.md` were updated in the implementation commit.

## Live post-fix probes

Evidence root `~/eggsearch-evidence/2026-12-24/m095/` with `manifest.json`, `plan_security_extra.json`, and 21 full response files carrying `probe_id`, `date: 2026-12-24`, `version: 0.4.5`, and `egress_class: direct`. Direct OSV ground truth recorded in `manifest.json`: crates.io `time@0.1.44` 1 advisory, PyPI `requests@2.31.0` 6, npm `lodash@4.17.20` 3, Go `golang.org/x/net@0.17.0` 2, Maven `log4j-core@2.14.1` 27, NuGet `Newtonsoft.Json@12.0.1` 1, RubyGems `rails@7.0.0` 1, Packagist `symfony/http-foundation@5.4.0` 3.

- Each mapped ecosystem now returns advisories under its canonical OSV spelling: `sec_pkg_crates_time` 1 (`resolved_ecosystem: crates.io`), `sec_pkg_pypi_requests` 2 and `sec_pkg_pypi_upper` 2 (probe cap 2), `sec_pkg_npm_lodash` 3, `sec_pkg_go_xnet` 2, `sec_pkg_maven_full` 3 and `sec_pkg_maven_full_upper` 2 (probe cap 2/3), `sec_pkg_nuget_newtonsoft` 1, `sec_pkg_rubygems_rails` 1, `sec_pkg_packagist_symfony` 2 (probe cap 2).
- Alias probes resolve to display spellings: `sec_pkg_cargo_alias` and `sec_pkg_crates_dotted` resolve `crates.io` with 1 advisory; uppercase `MAVEN`, `PYPI`, and `npm` probes resolve and return advisories.
- Unknown ecosystems reject before dispatch: `sec_pkg_bad_eco_maven_bad` and `sec_pkg_bad_eco_short` return `is_error: true` with `invalid_semantic_value`, top-level `field: "ecosystem"`, `accepted` listing all ten values, and matching `repair.field`/`repair.accepted`.
- Unmapped ecosystems skip the OSV query: `sec_pkg_oci_skip` and `sec_pkg_github_actions_skip` return `package_security_skipped: true`, `version_mismatch: false`, and zero vulnerabilities.
- Failed-lookup and zero-result truth: the failed-lookup probe emits `package_security_lookup_failed` with `version_mismatch: false`; the successful zero-result `sec_pkg_maven_short` keeps `version_mismatch: true` with zero vulnerabilities as required.
- Valid controls (`sec_pkg_npm_assess`, `sec_pkg_npm_brief`, `sec_pkg_npm_lodash_noversion`, `sec_pkg_npm_upper`) succeed unchanged.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test security_workflow` | 38 passed, 0 failed (`~/eggsearch-evidence/2026-12-24/m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test security_applicability_contract` | 68 passed, 0 failed (`m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 38 passed, 0 failed (`m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test mcp_tool_contract` | 34 passed, 0 failed (`m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test static_guards` | 92 passed, 0 failed (`m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --lib security` | passes in the canonical gate (7,374 total passed, `m098/gate-impl-fix.log`) |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | Passed (`m098/gate-impl-fix.log`); the earlier `gate-m098.log` failed only `clippy::type_complexity` in the new test recorder, fixed by `96cc17e` |
| `cargo fmt --check` | Passed (`m098/gate-impl-fix.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` (run inside `make check`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 107 test result lines: 7,374 passed, 0 failed, 32 ignored (`m098/gate-impl-fix.log`) |

Test-list measurements on 2026-12-30: `--all-features` 7,402 tests / 32 ignored; `--features mock` 7,348 tests / 6 ignored (`~/eggsearch-evidence/2026-12-24/closing/list-*.log`). `architecture/test-inventory.md` records these totals and the updated `security_workflow` description.

## Migration, security, and documentation

- Migration: none; no persisted data, configuration key, tool, alias, or argument change.
- Security: the change bounds and validates the ecosystem input before dispatch and makes failed lookups explicit instead of claiming non-affectedness; no new outbound path, provider, or untrusted input class is added.
- Documentation: `architecture/security.md`, `docs/tool-matrix.md`, `architecture/test-inventory.md`, and `CHANGELOG.md`; the plan's WP6 named `docs/test-inventory.md`, and the actual inventory file is `architecture/test-inventory.md`.

## Known limitations

- The live probes cap results with `max_results`, so probe counts (for example Maven 2/3 or PyPI 2) are below the direct OSV ground-truth totals recorded in `manifest.json`; the acceptance is that canonical dispatch returns advisories rather than zero, and the cap explains the numeric difference.
- `oci` and `github_actions` are accepted without an OSV mapping and intentionally emit `package_security_skipped` with zero vulnerabilities.

## Record reconciliation

M095 is corrective to closed M023, M072, and M076 without reopening them; their identifier, package-field, and selector fixes remain in force. The clippy follow-up `96cc17e` is part of the closing tree. M021 and M095-M098 close together, and the addendum closes once every registered milestone is closed.

## Recommendation

Close M095. The focused and canonical suites pass, the clippy follow-up is included, live probes match direct OSV ground truth for all eight mapped ecosystems, unknown and unmapped ecosystems are handled explicitly, failed lookups no longer claim `version_mismatch`, and the advertised surface is unchanged.
