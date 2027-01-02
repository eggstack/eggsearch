# M077 — Security search blank package/ecosystem selector validation

Status: closed
Date: 2026-12-16
Owner: `security_search` blank package/ecosystem selector validation
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `5f26f35` on `release/v0.4.5` (`eggsearch 0.4.5`), dirty working tree carrying the pre-existing uncommitted M005 files plus the delivered M062-M076 changes
Predecessor (closed, not reopened): M076 (`plans/closure/mcp-tool-surface/076-status.md`), security search selector-only web query derivation; M034 (`plans/closure/mcp-tool-surface/034-status.md`), request repair metadata for the empty-query security request. This plan preserves M076's selector-derived web base query, non-empty query behavior, raw response query, and M034's package-without-ecosystem repair while closing the blank selector validation gap those records left.
Registered by: the 2026-12-16 post-closure review of M076 on the dirty tree at `5f26f35`; the review request `{"query":"","cve_id":"","package":"","ecosystem":""}` passed the handler precheck and `SecuritySearchRequest::validate()` because `SecurityIdentifiers::parse()` stored `package: Some("")` and `ecosystem: Some("")` and `has_strong_identifier()` checked only `is_some()`. The pre-fix probe is retained under `~/eggsearch-evidence/2026-12-16/m077/`.

Why ready and not proposed: a package/ecosystem pair is a strong identifier only when both values contain visible non-whitespace text after control-character stripping; that is one correct deterministic rule with no product policy choice open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M077.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: retrieval must carry the request's actual subject, and validation must never dispatch a selector-less request as if it had a subject.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a field keeps its stated meaning; a blank package or ecosystem is not a selector.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. `SecurityIdentifiers::has_strong_identifier()` treats any present `package` and `ecosystem` as a strong identifier regardless of content; `run_security_search()` accepts a request with an empty `query`, empty id fields, and blank `package`/`ecosystem` fields, then `selector_web_query()` returns `""` and the three web lanes dispatch blank or selector-less strings.

## Current implementation evidence at `5f26f35` plus M062-M076

### A1 — blank package/ecosystem satisfy the strong-identifier rule

- `src/core/security.rs:260-267` (`has_strong_identifier()`) checks `self.package.is_some() && self.ecosystem.is_some()`. `SecurityIdentifiers::parse()` drops empty normalized advisory ids but stores `package` and normalized `ecosystem` when the options are present, so `Some("")` values survive and satisfy the arm.
- `src/mcp/tools/security_search.rs:119-134` computes `identifier_present` from `is_some()` for the four id fields and from trimmed non-empty text only for `package`, and passes the request to `req.validate()` at `:191`. `src/core/security.rs:1645-1671` rejects an empty query only when `!ids.has_strong_identifier()`, so blank `package` and `ecosystem` pass validation when any id field is present as `Some("")`.
- `src/meta/security_search.rs:571-580` computes `selector_web_query(&resolved_ids)` for a blank query; the helper filters blank parts and returns `""`. The orchestration then dispatches the blank base, `" vendor advisory security bulletin"`, and `" mitigation workaround fix patch"` lanes — the M076 failure signature returns for a request M076's validation rejected only on its face.
- `src/core/security.rs:15` imports `TrustMarkers` from `crate::core::sanitize`; `strip_control_chars` is the existing sanitizer used by `selector_web_query()`.
- The 2026-12-16 review reported `security_search` with `{"query":"","cve_id":"","package":"","ecosystem":""}` passing the handler precheck and validation. The pre-fix probe is retained under `~/eggsearch-evidence/2026-12-16/m077/`.

### A2 — why earlier verification did not catch it

- `src/core/security_tests.rs` pins `has_strong_identifier()` for a CVE, a package+ecosystem pair, a missing ecosystem, and a CWE, and pins `validate()` for empty query without identifiers and for a valid package+ecosystem pair; it has no case with present-but-blank package/ecosystem values.
- `tests/mcp_tools.rs` pins the empty-query query repair and the package-without-ecosystem ecosystem repair; it has no case where all selector fields are present but blank.
- M076 owned the derived web base query only when validation accepted the request, and explicitly left `SecuritySearchRequest` validation out of scope; no earlier record claimed that blank package/ecosystem values are rejected.

## Objective

1. Make `SecurityIdentifiers::has_strong_identifier()` treat the package+ecosystem arm as strong only when both values contain visible non-whitespace text after control-character stripping: use `strip_control_chars(value).0.trim().is_empty()` for both fields. Keep the advisory id and CWE arms unchanged.
2. Make `SecuritySearchRequest::validate()` and every other `has_strong_identifier()` consumer inherit that rule without changing its message, fields, repair metadata, or non-empty-query acceptance: `{"query":"","cve_id":"","package":"","ecosystem":""}` and any whitespace/control-only package/ecosystem pair with an empty query fail validation with `invalid_semantic_value`, field `query`, and `repair.accepted` `["non-empty query"]`; a nonblank package with a missing or blank ecosystem with an empty query still takes the existing `ecosystem` repair path; valid selector-only requests and non-empty-query requests keep their current behavior.
3. Add unit tests for blank, whitespace, and control-only package/ecosystem values in `has_strong_identifier()` and `SecuritySearchRequest::validate()`, and a handler-level test in `tests/mcp_tools.rs` using a counting mock engine that asserts the request is rejected before any engine dispatch.
4. Keep the advertised MCP tool surface byte-identical: no tool, alias, argument, description, schema, preset, provider, config key, `WarningCode`, or fixture change. Update `architecture/security.md`'s `has_strong_identifier()` sentence, the measured counts and `mcp_tools` suite row in `docs/test-inventory.md`, and record closure in `plans/closure/mcp-tool-surface/077-status.md`, the registry row, and the addendum row.

## Non-goals

- Do not change `selector_web_query()`, `run_security_search_plan()`, the response `query`, warning text, grouping, suggested fetches, native advisory operations, KEV enrichment, applicability assessment, or provider routing.
- Do not change the validation error message, add a new `ToolErrorCode`, or change the M034 package-without-ecosystem repair.
- Do not require a package or ecosystem for non-empty queries, and do not change severity, freshness, workflow, or dependency-file validation.
- Do not change parsing of free-text selectors or storage beyond the existing `normalize_ecosystem`.
- Do not reopen M076, M039, or M034; do not change `tests/security_workflow.rs`, `tests/fixtures/m010/published-only-responses.json`, or any closed milestone record.
- Do not discard or rewrite the pre-existing uncommitted M005 and M062-M076 worktree changes; M077 commits only its own files and hunks.

## Invariants that cannot regress

- A request with an empty or whitespace-only `query`, no valid advisory/CWE identifier, and blank, whitespace-only, or control-only `package` or `ecosystem` fails validation and dispatches no web or native provider operation.
- A valid package+ecosystem pair with visible text remains a strong identifier; a valid explicit advisory or CWE identifier remains a strong identifier; a non-empty query remains accepted with any selector field values.
- A nonblank package with a missing/blank ecosystem and an empty query keeps the existing `ecosystem` repair path.
- Selector-only requests accepted by validation keep M076's derived bounded web base query and raw response `query`.
- The advertised surface stays byte-identical; focused suites and `make check` exit 0; no warning code, fixture, or config change.

## Expected production changes

- `src/core/security.rs`: import `strip_control_chars` beside `TrustMarkers`; change the package+ecosystem arm of `has_strong_identifier()` to require both values to have visible non-whitespace text after `strip_control_chars()` and `trim()`. Keep the module within its 1,750-line / 70,000-byte ratchet.
- `src/core/security_tests.rs`: add unit tests for blank/whitespace/control-only package/ecosystem values in `has_strong_identifier()` and for empty-query `validate()` rejections plus a non-empty-query control.
- `tests/mcp_tools.rs`: add a `#[cfg(feature = "mock")]` handler test with a `CountingMockEngine`, asserting `invalid_semantic_value`, field `query`, and non-empty-query repair with zero engine calls.
- `architecture/security.md`: the `has_strong_identifier()` sentence names the visible-text requirement.
- `docs/test-inventory.md`: measured counts and the `mcp_tools` suite row.
- `plans/closure/mcp-tool-surface/077-status.md`, `plans/registry.md`, and `plans/subsystems/mcp-tool-surface-corrective-addendum.md`.

## Migration and compatibility

Only requests that were previously accepted with an empty query and only blank/whitespace/control-only package/ecosystem values change from an empty/selector-less web dispatch to a validation error; no valid request changes. No config migration, provider change, warning code, tool description, schema, function/schema, or fixture change is needed.

## Ordered work packages

1. **WP1 — Regress.** Add the unit and handler tests; confirm on the pre-fix tree that the blank-selector case is accepted (the handler test receives an `Ok` result and the unit validation tests fail) and retain the log.
2. **WP2 — Helper fix.** Change the package+ecosystem arm of `has_strong_identifier()` to require visible text on both sides; keep every other arm and the parsing unchanged.
3. **WP3 — Controls and focused suites.** Run the focused unit, handler, workflow, static-guard, and advertised-surface suites; confirm valid selector-only and non-empty-query behavior is unchanged.
4. **WP4 — Mutation.** Restore the `is_some() && is_some()` arm; confirm the new unit and handler tests fail; revert byte-identically and retain hashes and the log.
5. **WP5 — Verify, document, record.** Run the canonical gate; run the pre/post MCP stdio probe for the blank-selector request and retain it; update `architecture/security.md`, measured counts in `docs/test-inventory.md`, the closure record, registry, and addendum; retain evidence under `~/eggsearch-evidence/2026-12-16/m077/`.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib core::security
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tools
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test security_workflow
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract full_preset_advertisement_is_byte_identical_to_the_pinned_surface
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

The advertised-surface tests `full_preset_advertisement_is_byte_identical_to_the_pinned_surface` and `advertised_surface_figures_have_one_source_of_truth` must pass. The post-fix `mcp stdio` probe with `{"query":"","cve_id":"","package":"","ecosystem":""}` must return the `invalid_semantic_value` query repair and no provider dispatch.

## Static guards and docs to update

- `src/core/security_tests.rs`, `tests/mcp_tools.rs`, `src/core/security.rs`; no new dependency.
- `architecture/security.md`; `docs/test-inventory.md`; closure, registry, addendum.
- Module ratchet: `src/core/security.rs` stays at or below 1,750 lines and 70,000 bytes; `tests/mcp_tools.rs` is not a hard source ceiling.

## Acceptance criteria

1. `has_strong_identifier()` returns false when either `package` or `ecosystem` is blank, whitespace-only, or control-only after stripping; returns true for a nonblank pair and for every existing valid advisory/CWE id; never mutates identifiers.
2. `SecuritySearchRequest::validate()` rejects an empty-query request with only blank/whitespace/control-only package/ecosystem values (including `{"query":"","cve_id":"","package":"","ecosystem":""}`) with the existing error message; nonblank package + missing/blank ecosystem keeps validation failure and the handler's `ecosystem` repair; valid package+ecosystem, valid explicit ids, and non-empty queries keep their existing acceptance.
3. The handler test returns `invalid_semantic_value` with field `query`, accepted `["non-empty query"]`, and zero counting-engine calls.
4. New tests fail before the production change and against the restored `is_some()` pair mutation; focused suites and `make check` exit 0; the advertised surface is byte-identical; `src/core/security.rs` stays within its ratchet; no tool, argument, description, schema, alias, preset, provider, config key, warning code, or fixture change.
5. The post-fix MCP stdio probe returns the query repair instead of a successful/blank dispatch; before/after probe JSON is retained under `~/eggsearch-evidence/2026-12-16/m077/`.
6. The plan, closure record, registry row, and addendum row read `closed` with accurate evidence; M076, M039, and M034 stay `closed` and unmodified; registry/addendum keep `active`, M005 `ready`, and M021 `proposed`.
