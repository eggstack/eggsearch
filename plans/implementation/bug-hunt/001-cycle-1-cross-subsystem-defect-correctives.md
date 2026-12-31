# M001 — Cycle 1 cross-subsystem defect correctives

Status: active
Date: 2026-12-24
Owner: repository bug-hunt maintainers
Subsystem: repository bug hunt
Planning baseline: `4fa2d35476823217938798a65b463040eb997a5d` on `release/v0.4.5` (`eggsearch 0.4.5`)

Why active and not proposed: cycle-1 interrogation confirmed 30 concrete defects
(F1–F30) against the baseline source, and canonical-gate verification on
2026-12-31 confirmed one further date-bound defect (F31). All have deterministic expected behavior,
reproducible code paths, and no policy choice or external dependency blocking
the fix. The temporary interrogation file `bugs.md` is deleted once this plan
absorbs the inventory below.

## Source roadmap and milestone

`plans/subsystems/repository-bug-hunt-roadmap.md` (active). This is M001. The
corrective work spans existing closed subsystem areas without reopening their
plans or roadmaps.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 (stable MCP contract), §4 (trust and
  safety bounds), §6 (distribution and operations), and §9 (verification gates).
- `plans/001-terminology-and-domain-model.md` §§1 and 3 (typed evidence
  semantics, availability, and applicability distinctions).
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, and 9.

## Applicable ADRs

- ADR-0002 (eggfetch transport ownership; no transport changes here).
- ADR-0004 (typed dependency evidence semantics).
- ADR-0006 (deterministic retrieval/identity and ordering).
- ADR-0014 (browser artifact/render bounds).
- ADR-0022 (nine-tool MCP surface and response contract).
- ADR-0030 (browser backend/resource posture).

## Primary class

Invariant. The fixes correct parser/comparison/validation/diagnostic truth so
untrusted or edge-case inputs cannot be silently misclassified, dropped, or
accepted outside documented bounds.

## Current implementation evidence at `4fa2d35`

Cycle-1 interrogation inspected the owning modules and their tests; F25–F30
were additionally reproduced with a read-only compiled probe against the
baseline library. The defect inventory below records each exact source location,
observed behavior, and required outcome. Existing tests miss these cases
because they cover only canonical forms (unprefixed URLs, unspaced pins, bare
Maven qualifiers, unpeered importer versions, non-nested duplicate packages,
default browser settings, running systemd, present crontab) and because bounds
constants in `src/fetch/browser/types.rs` have no production caller.

## Defect inventory and required corrections

| ID | Location | Defect and required correction |
|---|---|---|
| F1 | `src/meta/package_resolver.rs:352` | `normalize_npm_repo_url` discards the `git+` strip when `.git` is absent because both `strip_prefix`/`strip_suffix` fall back to the original argument. Strip sequentially so `git+https://github.com/o/r` normalizes both parts. |
| F2 | `src/meta/engines/npm_registry.rs:38` | Scoped npm query branch returns before `version:`/`v:` suffix handling. Tokenize and parse name plus version keyword for both scoped and unscoped queries while retaining `name@version` and bare forms. |
| F3 | `src/meta/engines/maven_central.rs:38` | Three-part `group:artifact:version` recognizes a version only when it starts with a digit, misparsing `org.example:lib:RELEASE` and `:v1.0`. Treat every three-part coordinate's final segment as version; keep the digit heuristic only for two-part `artifact:version`. |
| F4 | `src/meta/dependency_parse/npm.rs:288` | npm v1 `report_v1_dependencies` hard-codes `Transitive` for depth-0 dependencies. Report depth 0 as `Direct`, nested entries as `Transitive`. |
| F5 | `src/meta/dependency_parse/npm.rs:291` | npm v1 depth cap silently drops nested dependencies while report stays `Complete`. When depth exceeds the cap and nested deps exist, emit a `dependency_parse_partial` diagnostic and return `Partial`. |
| F6 | `src/meta/dependency_parse/npm.rs:108` | Nested duplicate copies (`node_modules/a/node_modules/b`) are marked `Direct` when `b` is a root dependency. Mark direct only when the key is a top-level `node_modules/<name>` entry or a workspace path, not a nested copy. |
| F7 | `src/meta/dependency_parse/npm.rs:82` | Non-`node_modules/` workspace keys use the filesystem path as package identity. Prefer a non-empty `entry["name"]`, falling back to the path only when absent. |
| F8 | `src/meta/dependency_parse/dotnet.rs:99` | `version_text` is not cleared after a `PackageReference` consumes a child `<Version>`, so a later non-self-closing reference without `<Version>` inherits it. Clear on reference start and after consumption. |
| F9 | `src/meta/dependency_parse/containers.rs:54` | `FROM builder AS final` skips alias registration when `builder` is a known stage, so a later `FROM final` is emitted as external. Register aliases even when the image is a known stage; only skip the finding. |
| F10 | `src/meta/dependency_parse/yarn_berry.rs:233` | `split_resolution` uses `rfind('@')`, breaking patch selectors and SSH git refs containing `@`. Split at the separator after the package name (first `@` after optional leading scope `@`). |
| F11 | `src/meta/dependency_parse/yarn_berry.rs:207` | `berry_identity` only matches exact `git`/`http`/`https`/`exec`, so `git+https`/`git+ssh` resolutions become unknown. Classify `git+*` protocols as git/URL references with preserved provenance and confidence. |
| F12 | `src/meta/dependency_parse/pnpm.rs:288` and `pnpm_v9.rs:67` | Inline `resolution: {integrity: sha512-x, tarball: ...}` stores trailing fields in `integrity_hash`. Extract only the `integrity` field value, supporting field order and extra fields. |
| F13 | `src/meta/dependency_parse/pnpm.rs:252,322` | v6 passes `match_version = false`, marking every version sharing an importer name direct, and importer versions with peer suffixes fail exact matching in v6/v9. Mark direct only when the stripped importer version equals the parsed package version and preserve the specifier only for that match. |
| F14 | `src/meta/local_symbols.rs:566` | Rust generic/where impls yield mangled targets (`<T> Store<T>`, trailing `where` tokens). Strip leading balanced generics and trailing `where` clauses before deriving target/relationship/short name. |
| F15 | `src/meta/local_symbols.rs:605` | `const fn`, `const unsafe fn`, and `extern "C" fn` are misparsed as constants or omitted. Recognize function qualifier combinations and optional ABI string as `Function` with the real name; keep `const NAME` constants intact. |
| F16 | `src/meta/local_symbols.rs:432` | `pending_cfg_test` is never reset after an attributed item, marking later modules/functions as tests. Consume/reset the flag after the attributed item and clear pending attributes on non-attribute lines. |
| F17 | `src/meta/local_symbols.rs:988` | `related_test_hints` computes `source_stem` with `rsplit('.').nth(1)`, wrong for multi-dot filenames. Remove only the final extension via `rsplit_once('.')` with filename fallback. |
| F18 | `src/core/security_applicability.rs:526` | `truncate_report` can return `max_diagnostics + 1` entries because the budget note is appended after truncation. Reserve a slot for the note so count never exceeds `max_diagnostics` (and zero truncates to empty). |
| F19 | `src/platform.rs:96` | `current_target()` passes Rust `"arm"` for 32-bit ARM while aliases only cover `armv7l`/`armv7`, so the shipped `armv7-unknown-linux-gnueabihf` build resolves no target. Add the `arm` alias and update the alias test. |
| F20 | `src/core/config.rs:1804` | Live-mode validation excludes SearXNG from enabled scrape-provider counting, rejecting a valid SearXNG-only deployment. Count SearXNG when the same availability conditions as `provider_is_available("searxng")` are met. |
| F21 | `src/startup.rs:909,1213` | `systemd_is_active()` accepts `degraded`, but `capture_command()` drops stdout on non-zero exit; `systemctl is-system-running` exits 1 for degraded hosts. Evaluate the state output for the known degraded/running states even on non-zero exit while real failures stay false. |
| F22 | `src/commands/browser_profiles.rs:27` and `browser_login.rs:12` | Disabled-profile hints name nonexistent `[fetch.browser].persistent_profiles_enabled`. Point both messages at `[fetch.browser.persistent_profiles]` with `enabled = true`. |
| F23 | `src/startup.rs:993` | `read_crontab()` treats Vixie's exit-1 `no crontab for <user>` diagnostic as an error. Recognize missing-crontab stderr with empty stdout as `Ok("")`; keep permission, missing-binary, and timeout failures. |
| F24 | `src/core/config.rs:1665` | `AppConfig::validate()` lacks upper bounds for browser timeouts, `max_requests`, `max_dom_bytes`, `global_concurrency`, and `per_origin_concurrency`; `BrowserConfig::validate()`/`with_clamped_values()` have no production caller. Enforce the documented maxima in `AppConfig::validate()` (mirroring constants in core config to keep dependency direction) with boundary tests. |
| F25 | `src/meta/advisory_range.rs:151` | `last_affected_versions` list miss short-circuits to `NotAffected` without evaluating a present `affected_range`. An exact list match or satisfied range yields `Affected`; a list miss with an unevaluable range yields `Unknown`, not `NotAffected`. |
| F26 | `src/meta/dependency_parse/python.rs:177` | `extract_exact_pin` loses the version when whitespace follows `==` (`flask == 2.3.2`). Trim leading whitespace after stripping `==` before tokenizing. |
| F27 | `src/meta/version_compare.rs:56` | `parse_version_parts` drops non-numeric segments, collapsing PEP 440 forms (`2.0.0rc1`, `1.0.post1`) to equality with the release. Parse inline/hyphenated pre-release, dev, and post-release suffixes into correct ordering. |
| F28 | `src/meta/version_compare.rs:183` | Ranges without operator characters are treated as exact equality; unsupported `^1.0.0`/`~1.0.0` syntax drops the leading token and returns `Some(false)` instead of `None`. Fail parsing of non-numeric core segments so unsupported syntax yields `None`/`Unknown`. |
| F29 | `src/meta/version_compare.rs:111` | Maven qualifier ranking only matches bare qualifiers, so `1.0-rc1` and `1.0-alpha-1` rank as release and compare greater than `1.0`. Parse known qualifier prefixes with optional numeric suffixes, compare numeric suffix within a qualifier, retain lexical tie-breaking for unknown qualifiers, and align the doc comment with the `None` contract for unparseable versions. |
| F30 | `src/meta/engines/osv.rs:660,666` | OSV `last_affected` adds no upper bound to the affected window and `limit` is pushed inclusive (`<=`) despite exclusive semantics. Push `<=last_affected` for `last_affected` and `<limit` for `limit` (with matching patched range). |
| F31 | `src/meta/knowledge_delta/document_dating.rs:125` | `declared_date_in_bounds` compares the first day of the declared month against `today + 1 day`, so a day-precision future date later in the month passes the sanity check and the existing regression test is month-end dependent. Compare the actual declared day for day precision while keeping month/year period-start comparison, reject unknown precision, and add a direct fixed-date unit regression test. |

## Non-goals

- No change to MCP tool names, descriptions, schemas, response shapes, provider
  inventory, routing, ranking, or fetch safety policy.
- No new dependencies, no production `reqwest`, no live-network requirement.
- No change to deterministic content-derived ID semantics.
- No reopening or amendment of closed subsystem plans/roadmaps; closure is a
  new record under `plans/closure/bug-hunt/`.

## Invariants that cannot regress

- Every corrected parser returns precise evidence rather than silently
  dropping, inheriting, or mislabelling fields; explicit partial outcomes
  remain surfaced as diagnostics.
- Security applicability never converts an unevaluable or unparseable range into
  a firm `NotAffected`; fixed-version equality and exact affected-list matches
  keep their existing precedence.
- `AppConfig::validate()` rejects values above documented browser maxima with
  errors naming the field; values at the bounds remain accepted.
- Existing tool surface pins, warning/provider inventories, docs guards, and
  keyless tests stay green; canonical `make check` and
  `packaging/check-planning-consistency.py` pass on the closing tree.

## Work packages

1. **WP1 — Package metadata engines and resolver (F1–F3).** In
   `src/meta/package_resolver.rs` normalize `git+` and `.git` sequentially. In
   `npm_registry.rs` parse scoped/unscoped name plus `@version`, `version:`, and
   `v:` tokens. In `maven_central.rs` treat three-part coordinates' final
   segment as version. Add inline unit tests for each edge case (no-`.git`
   git+ URL, scoped keyword version, non-numeric Maven versions/classifiers).
2. **WP2 — Dependency-file parsers (F4–F13, F26).** Fix npm v1 relations and
   depth truncation diagnostic, npm package-entry identity/directness, dotnet
   version reset, Dockerfile alias registration, Yarn Berry resolution splitting
   and `git+*` classification, pnpm integrity extraction and peer-suffix direct
   matching in v6/v9, and Python `==` whitespace trimming. Add or extend inline
   unit tests in each parser module plus the existing dependency-evidence
   integration fixture/suite covering the new cases.
3. **WP3 — Rust local symbol extraction (F14–F17).** Fix impl generic/where
   target extraction, function qualifiers (`const`/`unsafe`/`extern "ABI"`),
   `cfg(test)` state reset, and multi-dot source stem derivation. Extend the
   existing `src/meta/local_symbols.rs` unit tests (and any local-workspace
   integration suite) with generic/where impls, const/ABI functions, a
   cfg(test) module followed by normal items, and `foo.test.ts`/`api.client.ts`
   hint-stem cases.
4. **WP4 — Security applicability, version comparison, and dated-evidence bounds (F18, F25, F27–F31).**
   Fix diagnostic budget reservation, last-affected/range evaluation order,
   semver-like parsing of inline pre/post suffixes, unsupported range syntax
   returning `None`, Maven qualifier suffix ranking, OSV event bounds, and
   document-declared date sanity bounds at declared precision. Add regression
   tests in `advisory_range.rs`, `version_compare.rs`,
   `security_applicability.rs`, `osv.rs`, `document_dating.rs`, and the
   existing `tests/security_applicability_contract.rs` suite. Update
   `architecture/security.md` so applicability rules, OSV window mapping, and
   version comparison text match the corrected behavior.
5. **WP5 — Platform, config, startup, and CLI diagnostics (F19–F24).** Add the
   `arm` host alias and update the platform alias test; count available SearXNG
   in live-mode validation; honor degraded systemd state output and Vixie
   missing-crontab diagnostics with pure helper tests; correct both browser
   profile CLI hints; enforce browser config maxima in `AppConfig::validate()`
   with boundary/over-max validation tests and docs consistency. Keep pure
   helpers testable without host commands.
6. **WP6 — Integration, docs, inventory, gate, and closure.** Run focused unit
   and integration suites, `cargo fmt`, clippy, test-list measurements, update
   `architecture/test-inventory.md` (and `CHANGELOG.md` where the release
   convention applies), run canonical `make check` with retained evidence,
   write `plans/closure/bug-hunt/001-status.md` mapping every F1–F31 to its
   change and test, update plan/roadmap/registry to closed together, run
   `python3 packaging/check-planning-consistency.py` and the final gate on the
   closing tree, then commit and push to `origin/release/v0.4.5`.

## Verification commands

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test security_applicability_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test dependency_fixtures
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test config_validation
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo fmt --check
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check
```

## Acceptance criteria

1. All 31 findings F1–F31 are fixed with regression tests that fail on the
   baseline behavior and pass after the change; no finding is silently dropped.
2. No advertised tool/schema/provider change, no new dependency, and no test
   requires network or credentials.
3. Updated architecture/docs and test inventory agree with the code; closure
   record maps each finding to its change and test.
4. Canonical `make check` passes on the exact closing tree (`GATE_EXIT: 0`) and
   `python3 packaging/check-planning-consistency.py` reports ok.
5. Plan, roadmap, registry, and closure records are updated consistently and the
   closing commit is pushed to `release/v0.4.5`.

## Required closure evidence

- Implementation commit SHA and closing tree SHA.
- Retained focused-suite and canonical-gate logs under
  `~/eggsearch-evidence/2026-12-24/m001-bughunt/` with `GATE_EXIT: 0`.
- Test-list totals measured after the added tests and reflected in
  `architecture/test-inventory.md`.
- Per-finding change/test mapping and any deviations from the planned fix
  directions recorded in `plans/closure/bug-hunt/001-status.md`.
