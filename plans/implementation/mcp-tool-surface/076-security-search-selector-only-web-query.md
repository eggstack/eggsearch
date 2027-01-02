# M076 — Security search selector-only web query derivation

Status: closed
Date: 2026-12-16
Owner: `security_search` selector-only generic web query derivation
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `ec59899` on `release/v0.4.5` (`eggsearch 0.4.5`), dirty working tree carrying the 15 uncommitted M005 files plus the delivered M062-M075 changes
Predecessor (closed, not reopened): M039 (`plans/closure/mcp-tool-surface/039-status.md`), security identifier resolution and KEV disclosure truth; M034 (`plans/closure/mcp-tool-surface/034-status.md`), request repair metadata for the empty-query security request. This plan preserves M039's caller-spelling and identifier-list behavior and M034's repair contract while closing the selector-only web-query gap those records did not cover.
Registered by: the 2026-12-16 live agent trial against the dirty tree at `ec59899`; findings and the retained pre-fix probes `ss_selector_only_repeat`, `ss_selector_with_query`, and `ss_package_with_query` are recorded below under `~/eggsearch-evidence/2026-12-16/agent-trial/`.

Why ready and not proposed: the request validation already accepts selector-only requests, the response contract already names the raw query, and deriving the generic web base query from the resolved identifiers has one correct deterministic shape. No product policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M076.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: retrieval must carry the request's actual subject, and optimization never hides a truth claim.
- `plans/001-terminology-and-domain-model.md` §§1, 3: an identifier names the entity it belongs to; a request field keeps its stated meaning.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. `run_security_search_plan()` parses `resolved_ids` from explicit fields and free text, but passes the caller's `req.query` alone to `security_search_subqueries()`. Selector-only requests are valid when a strong identifier is present, and for them the web lanes receive a blank base query.

## Current implementation evidence at `ec59899` plus M062-M075

### A1 — selector-only requests build blank and generic web lanes

- `src/mcp/tools/security_search.rs` accepts an empty `query` when a strong identifier is present (a package requires its ecosystem; `cve_id`, `ghsa_id`, `osv_id`, or `rustsec_id` are also accepted) and builds `SecuritySearchRequest` with the empty `query` plus the selector fields.
- `src/meta/security_search.rs:531-557` parses `resolved_ids` with `SecurityIdentifiers::parse()`, then calls `adapter.security_search_subqueries(&req.query, ...)` with the caller's empty query.
- `src/meta/adapter/security.rs:44-79` builds the three `PlannedSubquery` lanes from that base: `advisory` uses `plan.generic_query` (`""`), `vendor` uses `"{query} vendor advisory security bulletin"` (`" vendor advisory security bulletin"`), and `defensive` uses `"{query} mitigation workaround fix patch"` (`" mitigation workaround fix patch"`). `src/meta/planner.rs:56-97` makes `SearchIntent::Security`'s generic query `query.trim().to_string()`.
- The 2026-12-16 live trial probes retained at `~/eggsearch-evidence/2026-12-16/agent-trial/probes/` recorded:
  - `ss_selector_only_repeat` (`cve_id: "CVE-2021-44228"`, no query): 7.88 s; `providers_queried ["duckduckgo","brave","yahoo","osv"]`; 16 attempted / 6 completed / 7 failed jobs; Yahoo `parse_error` `[parse_error] ... result container 'div.algo-sr' missing`; groups were generic Atlassian/PaperCut/remediation/Microsoft pages independent of the CVE.
  - `ss_selector_with_query` (`cve_id: "CVE-2021-44228"`, `query: "CVE-2021-44228"`): 8.35 s; `providers_queried ["yahoo","osv"]`; 10 attempted / 7 completed / 0 failed; no parse error; groups were CVE-relevant (`authoritative_advisories` OSV and NVD, `vendor_advisories` Pure Storage, `general_context` CVE.org/Microsoft/Oracle/etc.).
  - `ss_package_with_query` (`package: "lodash"`, `ecosystem: "npm"`, `query: "lodash npm"`): 8.27 s; 12 attempted / 7 completed / 0 failed; relevant `package_advisories` and npm/lodash results.
- The live probes establish the selector-only failure signature: an empty advisory lane and leading-space vendor/defensive lanes, the Yahoo structural break, and selector-independent generic groups. The with-query probes establish the expected selector-bearing lanes and relevant grouping.

### A2 — why earlier verification did not catch it

- `tests/security_workflow.rs` exercises selector-only `security_search` only for response applicability and next-action binding (`package_only_security_search_binds_the_applicability_locator`, `package_only_security_search_carries_a_known_version`); its identifier-context tests pass a non-empty `query` (`cve_query_produces_exact_identifier_context`, `ghsa_query_produces_exact_identifier_context`, `cwe_query_produces_weakness_class_context`).
- `src/meta/adapter/tests.rs` records engine queries for `web_search` intent planning (`RecordingQueryLimitMockEngine`), not for `security_search_subqueries()` or for `run_security_search_plan()`.
- `src/meta/security_search_tests.rs` covers grouping, KEV identifiers, budget planning, and warning prefixes, but no test records the engine request for a selector-only security search.
- No prior milestone owned the base query for selector-only security web lanes, so no earlier closure record made a claim this plan corrects; M039 and M034 stay closed and unmodified.

## Objective

1. In `run_security_search_plan()`, when `req.query.trim().is_empty()`, derive a non-empty generic web base query from `resolved_ids` and pass it to `security_search_subqueries()`; when `req.query` has non-whitespace text, pass the caller's query unchanged. Keep `SecuritySearchResponse.query` equal to the raw caller `req.query` (including empty or whitespace), and keep all response fields, warning text, routing, native lookups, attempt records, and suggested fetches unchanged.
2. Derive the base query deterministically from resolved identifiers in family order: CVE, GHSA, OSV, RustSec, CWE, then `package`, then `ecosystem`. Exclude `version`, `function_or_api`, and residual text. Trim, strip control characters, collapse whitespace, and bound the result to 256 characters with the existing `strip_control_chars()` and `bound_text()` sanitizers. Never derive a query from empty selector fields.
3. Add unit tests for the derived query ordering, empty case, and sanitization bound; add behavioral tests that record the engine `EngineSearchRequest.query` for selector-only CVE and package requests and for non-empty query controls, asserting every lane is non-empty and carries the selector, and that a non-empty caller query keeps the existing three lane strings byte-for-byte. Keep the tests in `src/meta/security_search_tests.rs` so `tests/security_workflow.rs` stays within its 1,600-line ceiling.
4. Keep the advertised MCP tool list, arguments, descriptions, schemas, aliases, presets, providers, config keys, `WarningCode`s, and `docs/tool-matrix.md` unchanged. Update `architecture/security.md` orchestration step 3 to describe the selector-only base query; update measured counts in `docs/test-inventory.md`; update `architecture/testing.md` only if its coverage text moves. Record closure in `plans/closure/mcp-tool-surface/076-status.md` with retained live re-probe evidence showing selector-only CVE and package requests no longer produce blank web lanes or the observed Yahoo parse error.

## Non-goals

- Do not change the `security_search` response schema, `SecurityIdentifiers`, `SecuritySearchRequest` validation, `max_query_chars` config, advertised descriptions, repair metadata, warning codes, source grouping, suggested fetches, native advisory operations, KEV enrichment, applicability assessment, or provider routing selection.
- Do not add a config key or `AppConfig` field; the 256-character bound is internal to security orchestration.
- Do not change non-empty query behavior, `security_search_subqueries()`'s lane templates, or `build_search_plan()`'s `SearchIntent::Security` handling.
- Do not reopen M039 or M034; do not change `tests/security_workflow.rs`, `tests/fixtures/m010/published-only-responses.json`, or any closed milestone record.
- Do not discard or rewrite the pre-existing uncommitted M005 and M062-M075 worktree changes; M076 commits only its own files and hunks.

## Invariants that cannot regress

- A selector-only request accepted by `SecuritySearchRequest::validate()` (a strong identifier is present) never dispatches an empty or whitespace-only web subquery and never dispatches the selector-less `" vendor advisory security bulletin"` or `" mitigation workaround fix patch"` lanes.
- Every dispatched web query contains the selector-derived base; the three lanes are exactly `{base}`, `{base} vendor advisory security bulletin`, and `{base} mitigation workaround fix patch`.
- A non-empty `req.query` dispatches the same three exact strings it did before, including the existing trimmed `generic_query` and raw-query vendor/defensive formatting.
- `SecuritySearchResponse.query` remains the raw caller `req.query` (`""` for selector-only).
- The advertised surface bytes remain byte-identical; the surface tests pass.
- No new warnings or `WarningCode`; no change to attempt counts, ordering, or routing beyond the web query content.
- All existing helper and workflow tests keep passing; focused suites and `make check` exit 0.

## Expected production changes

- `src/meta/security_search.rs`: add private `SELECTOR_WEB_QUERY_MAX_CHARS = 256` and `fn selector_web_query(ids: &SecurityIdentifiers) -> String`; in `run_security_search_plan()`, compute `web_query` from `selector_web_query(&resolved_ids)` when `req.query.trim().is_empty()` else `req.query.clone()`, and pass `&web_query` to `adapter.security_search_subqueries()`. Keep the response `query: req.query.clone()` and every other `req.query` use unchanged.
- `src/meta/security_search_tests.rs`: add unit tests for `selector_web_query` and `#[tokio::test]` recording-engine tests for selector-only CVE and package parity plus non-empty query controls, using `MetadataSearchAdapter::from_engines()`, `KevClient::new(eggfetch_core::Client::new())`, and a local `SearchEngine` that records every `EngineSearchRequest.query`.
- `architecture/security.md`: orchestration step 3 names the selector-only derived base query and the unchanged raw response query.
- `docs/test-inventory.md`: update the measured all-features and mock counts after adding tests; no suite count change expected.
- `plans/closure/mcp-tool-surface/076-status.md`, `plans/registry.md`, and `plans/subsystems/mcp-tool-surface-corrective-addendum.md`: closure record, registry rows, addendum row, and revision.
- `architecture/testing.md` only if measured suite text or coverage descriptions move (no suite count change expected; no edit unless needed).

## Migration and compatibility

Only selector-only `security_search` requests change their internal web lane query; all other requests stay byte-identical. The response `query` stays raw, so clients see no schema or value change. No config migration, provider change, warning code, tool description, or fixture change is needed.

## Ordered work packages

1. **WP1 — Regress.** Add `selector_web_query` unit tests and a recording-engine test on `run_security_search_plan()` for selector-only CVE; confirm on the current code that the engine receives `""`, `" vendor advisory security bulletin"`, and `" mitigation workaround fix patch"` and the test fails.
2. **WP2 — Helper and wiring.** Add `selector_web_query()` and use it only when `req.query.trim().is_empty()`; keep every other path and the response query raw.
3. **WP3 — Package and non-empty controls.** Add a package+ecosystem selector-only test and non-empty query parity tests; confirm all three lanes and exact strings.
4. **WP4 — Mutation.** Restore `&req.query` at the call site; confirm the selector-only recording tests fail; revert byte-identically and retain the log.
5. **WP5 — Verify, document, record.** Run the focused suites and the canonical gate; re-run the live selector-only probes against the fixed binary; update `architecture/security.md`, measured counts in `docs/test-inventory.md`, the closure record, registry, and addendum; retain evidence under `~/eggsearch-evidence/2026-12-16/m076/`.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib meta::security_search
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib core::security
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test security_workflow
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

The advertised-surface tests `full_preset_advertisement_is_byte_identical_to_the_pinned_surface` and `advertised_surface_figures_have_one_source_of_truth` must pass. The post-fix live re-probe must repeat `ss_selector_only_repeat` and a package-only request and compare them with the retained `ss_selector_with_query` and `ss_package_with_query` probes.

## Static guards and docs to update

- `src/meta/security_search_tests.rs` unit and recording-engine tests; no new production dependency.
- Advertised-surface tests remain unchanged; no `docs/tool-matrix.md` or static tool-matrix guard change.
- `architecture/security.md` orchestration step 3; `docs/test-inventory.md` measured counts; closure, registry, and addendum.
- Module ratchet: `src/meta/security_search.rs` stays at or below 1,700 lines and 70,000 bytes; `tests/security_workflow.rs` stays untouched and under 1,600 lines.

## Acceptance criteria

1. `selector_web_query()` returns a non-empty base query in family order (CVE, GHSA, OSV, RustSec, CWE, package, ecosystem), excludes `version` and `function_or_api`, trims and strips control characters, collapses whitespace, and bounds the result to 256 characters; empty identifiers return `""`; the helper never mutates `resolved_ids`.
2. `run_security_search_plan()` passes the derived base to `security_search_subqueries()` only when `req.query.trim().is_empty()`; all three recorded engine queries are non-empty and contain the selector; the selector-only CVE request records the same three queries as the same request with `query: "CVE-2021-44228"`; the package+ecosystem selector-only request records the same three queries as `query: "lodash npm"`; a non-empty arbitrary query `"rust axum security"` keeps the exact three existing lane strings; `SecuritySearchResponse.query` still equals the raw caller query.
3. Live re-probes on the fixed build (2026-12-16, `mcp stdio`, `eggsearch 0.4.5`, egress class `direct`) show selector-only CVE and package requests no longer emit blank or selector-less web lanes or a Yahoo `parse_error`: the CVE selector-only record matches the retained pre-fix with-query probe's grouping (`Authoritative Advisories` 2, `Vendor Advisories` 1, `General Context` 12), the package selector-only record matches its same-run with-query control's grouping (`Authoritative Advisories` 1, `General Context` 14), and the only remaining provider failure in each selector-only record is a pre-existing anti-bot block (`duckduckgo` for CVE, `brave` for package) rather than a selector failure; the same-run with-query controls had no provider failure, and the same-run CVE with-query control returned 2/2/11 from live web variance; before/after probe JSON is retained under `~/eggsearch-evidence/2026-12-16/m076/`.
4. New unit and recording tests fail against the pre-fix `&req.query` call and pass after; focused suites and `make check` exit 0; the advertised surface is byte-identical; `src/meta/security_search.rs` remains within its ratchet; no tool, argument, description, schema, alias, preset, provider, config key, warning code, or fixture changes.
5. `plans/closure/mcp-tool-surface/076-status.md`, the registry row, and the addendum row read `closed` with accurate evidence; `plans/closure/mcp-tool-surface/039-status.md` and `034-status.md` stay `closed` and unmodified; `plans/registry.md` keeps the addendum `active` because M005 stays `ready` and M021 stays `proposed`.
