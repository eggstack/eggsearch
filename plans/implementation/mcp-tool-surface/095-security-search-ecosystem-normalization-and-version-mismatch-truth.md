# M095 — Security search package ecosystem normalization and version-mismatch truth

Status: closed
Date: 2026-12-24
Owner: security_search package ecosystem normalization, validation, and advisory truth
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `dd660e0` on `release/v0.4.5` (`eggsearch 0.4.5`)
Predecessor (corrective to M023, M072, and M076, not reopened): their identifier, package-field, and selector fixes remain unchanged.

Why ready and not proposed: the live 2026-12-24 agent-trial security package matrix showed the advertised canonical ecosystem `crates_io` returning zero advisories with a misleading `version_mismatch`, every non-npm ecosystem failing, unknown ecosystems accepted without validation, and direct OSV ground truth requiring canonical ecosystem spellings. No policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M095.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: a truthful bounded result names what it looked up and does not claim package non-affectedness when lookup failed.
- `plans/001-terminology-and-domain-model.md` §§1 and 3: the caller's ecosystem vocabulary and an upstream API's spelling are distinct representations of the same domain value.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, and 9.

## Applicable ADRs

- ADR-0006 (keyless deterministic retrieval).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. `SecuritySearchRequest` advertises `PackageEcosystem::accepted_vocabulary()` for `ecosystem` (`src/mcp/tools/security_search.rs:19-25`), but `normalize_ecosystem` (`src/core/security/identifiers.rs:46-57`) lowercases and returns a display-style string that is passed unchanged into the OSV adapter (`src/meta/security_search.rs:785-792`, `src/meta/engines/osv.rs:336-353`). OSV requires canonical ecosystem spellings (`crates.io`, `PyPI`, `Go`, `Maven`, `NuGet`, `RubyGems`, `Packagist`, `npm`) as confirmed by direct OSV API queries; lowercased or underscore spellings receive HTTP 400. The warning at `src/meta/security_search.rs:936-955` emits `version_mismatch` whenever a requested version is supplied and no vulnerability has ranges, including when the advisory lookup failed, was interrupted, or was skipped.

## Current implementation evidence at `dd660e0`

- `src/core/security/identifiers.rs:46-57`: `normalize_ecosystem` maps `crates.io` to `crates.io`, `pypi` to `pypi`, `go` to `go`, `maven` to `maven`, `rubygems` to `rubygems`, `nuget` to `nuget`, and leaves unknown strings unchanged; it does not recognize `crates_io`, `composer`, `dotnet`, `docker`, `gh_actions`, and others accepted by `PackageEcosystem::parse` (`src/core/package.rs:71-86`).
- `src/core/package.rs:104-118` already provides the canonical OSV mapping `PackageEcosystem::osv_ecosystem()` (`crates.io`, `PyPI`, `Go`, `Maven`, `NuGet`, `RubyGems`, `Packagist`, `npm`; empty for `oci` and `github_actions`), and `src/core/package.rs:317-326` provides `user_ecosystem_to_osv`; dispatch does not use either.
- `src/meta/security_search.rs:709-802`: package advisory lookup passes `resolved_ids.ecosystem` directly to `query_advisories_by_package_scoped_with_timeout`; `:936-956` emits `version_mismatch` unconditionally when a version is supplied without applicability assessment. `record_package_outcomes` (`:408-506`) already receives `ProviderAdvisoryStatus::Completed(Err(..))` and `InterruptedByDeadline`, but the warning block does not inspect whether any lookup succeeded.
- `src/core/security.rs:1421-1446` `SecuritySearchRequest::validate` never verifies that `ecosystem` is in the advertised vocabulary; the live trial accepted `bogus_eco` and returned `query_kind: package` with zero advisories.
- Live evidence retained at `~/eggsearch-evidence/2026-12-24/agent-trial/security-pkg-probes/`: with `providers:["osv"]`, `npm` + `lodash@4.17.20` returned 3 advisories; `crates_io` + `time@0.1.44` returned 0 with `version_mismatch`; `crates.io` worked by dotted spelling; `pypi` + `requests@2.31.0`, `go` + `golang.org/x/net@0.17.0`, `maven` + `org.apache.logging.log4j:log4j-core@2.14.1`, `nuget` + `Newtonsoft.Json@12.0.1`, `rubygems` + `rails@7.0.0`, and `packagist` + `symfony/http-foundation@5.4.0` all returned 0 with `version_mismatch`. Direct OSV queries returned 8, 6, 2, 27, 1, 1, and 3 advisories respectively with the canonical spellings; lowercase `maven` and `pypi` returned HTTP 400 and `crates_io` returned HTTP 400.
- `src/mcp/tools/security_search.rs:289-298` parses identifiers for routing before validation of the ecosystem value; the tool wrapper does not return a field-scoped repair for an unrecognized ecosystem.

## Why original verification did not catch it

- The M023/M072/M076 tests assert identifier/package/selector behavior with mock engines that accept any ecosystem string; no test asserts the string passed to the OSV adapter or exercises an OSV HTTP-400 lookup failure.
- The existing `version_mismatch` tests only check that a known prefix can map to a warning code; none combines a version with a failed or skipped advisory lookup.

## Non-goals

- No change to the advertised `ecosystem` accepted vocabulary or schema bytes; `PackageEcosystem::accepted_values()` remains the contract.
- No change to web, KEV, identifier-lookup, applicability, or dependency-file semantics beyond the package ecosystem value and the failed-lookup warning condition.
- No new MCP tool, argument, warning code, or provider; reuse existing `package_security_skipped` and `package_security_lookup_failed` warning prefixes.
- No reopening of M023, M072, or M076.

## Invariants that cannot regress

- Every accepted canonical `PackageEcosystem` value and its documented aliases (`crates.io`, `cargo`, `rust`, `python`, `node`, `go_modules`, `gradle`, `jvm`, `dotnet`, `.net`, `ruby`, `gem`, `composer`, `php`, `docker`, `container`, `gh_actions`, `actions`) is accepted case-insensitively.
- The OSV package query receives the canonical OSV spelling from `PackageEcosystem::osv_ecosystem()` for the eight mapped ecosystems; `npm` behavior is unchanged.
- `oci` and `github_actions` remain accepted request values but produce an explicit `package_security_skipped` warning and no OSV query and no `version_mismatch` claim.
- `version_mismatch` is emitted only when at least one package advisory provider completed successfully (including an explicit zero-result completion) and no returned vulnerability has affected ranges or vulnerable versions. When every package provider failed or was interrupted, emit `package_security_lookup_failed` instead and do not claim package non-affectedness.
- Unknown explicit or `ecosystem:`-parsed values are rejected before dispatch with `code: invalid_semantic_value`, `field: ecosystem`, `accepted` containing `PackageEcosystem::accepted_values()`, and a repair hint naming `ecosystem`.
- `resolved_identifiers.ecosystem` keeps its established lower/display spellings for existing values (`crates.io`, `pypi`, `npm`, `go`, `maven`, `nuget`, `rubygems`, `packagist`, `oci`, `github_actions`), while extending alias coverage to all accepted aliases.
- `make check` and `planning-consistency` stay green; advertised surface bytes stay 37,570 with SHA-256 `46343ca5ff9d339c012cd1d2e3cc37ea49859c4ac53da1c6d497a21310ab2716`.

## Work packages

1. **WP1 — Validation and alias normalization.** Extend `normalize_ecosystem` with all `PackageEcosystem` aliases, preserving existing canonical display outputs. Add ecosystem validation in `SecuritySearchRequest::validate` for explicit and parsed non-blank values (reject unknown with a stable message naming the field and accepted vocabulary), and map that rejection in `run_security_search` to `ToolError::execution_with_repair(InvalidSemanticValue, ..., RepairHint::new(Some("ecosystem"), PackageEcosystem::accepted_values(), None))`. Blank ecosystems keep their existing M077 empty-query behavior.
2. **WP2 — Canonical OSV dispatch.** In `src/meta/security_search.rs`, map the resolved ecosystem through `PackageEcosystem::parse(...).map(PackageEcosystem::osv_ecosystem)` before constructing `RetrievalOperationIdentity::from_package`, the package provider query, and applicability identity. If the parsed ecosystem has no OSV spelling (`oci`/`github_actions`), skip the native OSV package query and emit `package_security_skipped: ecosystem '<value>' has no OSV advisory mapping` (no `version_mismatch`).
3. **WP3 — Lookup truth for version mismatch.** Track package lookup completion (completion with OK, including zero results vs failed/interrupted/skipped) from `record_package_outcomes`. Emit `version_mismatch` only after at least one successful completion; when no provider completed, emit `package_security_lookup_failed: package advisory lookup did not complete; version-specific advisory status is unknown` and suppress `version_mismatch`. Keep `version_match_unavailable` behavior unchanged when applicability assessment is not requested.
4. **WP4 — Tests.** Add `tests/security_workflow.rs` (or the existing security contract suite) coverage using the mock advisory engine to assert: every mapped ecosystem and alias reaches the engine as canonical OSV spelling; `crates_io` works; unknown ecosystem returns `invalid_semantic_value` with `field: ecosystem` and all ten accepted values; `oci`/`github_actions` skip with `package_security_skipped`; a failed package provider emits `package_security_lookup_failed` and no `version_mismatch`; a successful zero-result completion still emits `version_mismatch`; and existing npm/package identifier/applicability tests remain unchanged. Add unit tests for the expanded `normalize_ecosystem` aliases.
5. **WP5 — Live re-probe.** Rebuild `target/debug/eggsearch` (all features) and re-run the retained `plan_security_pkg.json` probes plus direct consumption checks for `crates_io`, `pypi`, `go`, `maven`, `nuget`, `rubygems`, `packagist`, unknown ecosystem, and `oci` under `~/eggsearch-evidence/2026-12-24/m095/` with `manifest.json`, retaining `probe_id`, `date`, `version`, and `egress_class`. Verify advisories are returned for mapped ecosystems and `version_mismatch` no longer appears on failed lookups.
6. **WP6 — Docs and records.** Update `docs/tool-matrix.md` / `architecture/security.md` (ecosystem aliases and failed-lookup warning truth), `docs/test-inventory.md` and `architecture/test-inventory.md`, `CHANGELOG.md`, registry/addendum entries, and write `plans/closure/mcp-tool-surface/095-status.md`.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test security_workflow
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test security_applicability_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test tool_surface_live
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check
python3 packaging/check-planning-consistency.py
```

## Acceptance criteria

1. All eight mapped ecosystems and aliases reach OSV with canonical case/spelling; live probes return the advisory counts confirmed by direct OSV ground truth instead of 0.
2. Unknown ecosystem values are rejected with `invalid_semantic_value` and field-scoped repair metadata naming `ecosystem` and the ten accepted values.
3. `oci` and `github_actions` are accepted, skip the OSV query, and emit `package_security_skipped` without `version_mismatch`.
4. A failed or interrupted package advisory lookup emits `package_security_lookup_failed` and no `version_mismatch`; a successful zero-result lookup still emits `version_mismatch`.
5. Existing identifier, applicability, and package workflow tests pass unchanged, advertised surface bytes are unchanged, `make check` is green, and `planning-consistency` passes.
