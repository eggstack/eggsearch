# M081 — Web-search query subfield validation repairs name the offending field

Status: closed
Date: 2026-12-17
Owner: `web_search` query subfield validation repair hints
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `0112b7c` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (closed, not reopened): M013 (`plans/closure/mcp-tool-surface/013-status.md`), repair metadata and warning shape; M034 (`plans/closure/mcp-tool-surface/034-status.md`), the overlapping domain-filter repair. This plan closes the remaining `invalid query:` fallback that maps every query subfield rejection to `field: query` and `accepted: [non-empty query]`.
Registered by: the 2026-12-17 live agent trial over `mcp stdio` against `0112b7c`; probe `val_ws_bad_include_domains` retained under `~/eggsearch-evidence/2026-12-17/agent-trial/probes/val_ws_bad_include_domains.json` and copied to `~/eggsearch-evidence/2026-12-17/m081/before/`. It returned `code: invalid_semantic_value`, `field: query`, `repair.field: query`, `accepted: [non-empty query]`, and message `invalid query: invalid include_domains entry: domain 'https://github.com' must not contain a scheme`.

Why ready and not proposed: `docs/tool-matrix.md:167` already requires `repair.field` to name a field the caller must change, never one already set correctly; the offending field and accepted value shape are fixed by `src/core/query.rs` validation. No product policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M081.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: a rejection tells the caller which request field to change and what value it accepts.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a field keeps its stated meaning; a domain filter is a list of lowercase hostnames.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class
Invariant. `validation_repair` in `src/mcp/tools/common.rs` ends with a catch-all that maps any message starting `invalid query:` to `field: query` with `accepted: [non-empty query]`. `run_web_search` wraps every `WebSearchRequest::validate()` error as `invalid query: ...`, so include/exclude domain entries and limits, language, region, and date_range errors name the one field the caller already set correctly and offer a repair that cannot clear the error.

## Current implementation evidence at `0112b7c`

### A1 — every query subfield rejection falls through to the query repair

- `src/mcp/tools/common.rs:532-580` (`validation_repair`) has specific branches for items emptiness, the empty security query, mutually exclusive date_range/freshness, overlapping include/exclude domains, URL scheme, unknown host, providers, owner, repo, numeric range messages (`range_rejection`), and then `lower.contains("query must not be empty") || lower.starts_with("invalid query:")` -> `RepairHint::new(Some("query"), &["non-empty query"], None)`.
- `src/mcp/tools/web_search.rs:98-106` wraps any `WebSearchRequest::validate()` error without an `invalid query:` prefix as `invalid query: {message}` before returning `ToolError::Validation`.
- `src/core/query.rs:445-525` produces these wrapped messages: `invalid date '{value}'; expected YYYY-MM-DD`, `date_range start must be <= end`, `include_domains must contain <= 32 entries`, `exclude_domains must contain <= 32 entries`, `invalid include_domains entry: {reason}`, `invalid exclude_domains entry: {reason}`, `invalid language: {reason}`, and `invalid region: {reason}`. `range_rejection` handles `max_results must be > 0`, `timeout_ms must be > 0`, `query must be <= N characters`, and `excerpt_count must be <= 3`; the remaining messages reach the catch-all.
- The retained 2026-12-17 live probe `val_ws_bad_include_domains` (`include_domains: [https://github.com]`) returns `field: query`, `accepted: [non-empty query]`, `repair.field: query`, and `repair.accepted: [non-empty query]`; following that repair cannot clear the invalid domain entry.
- `docs/tool-matrix.md:167` states: `repair.field` names a field the caller must change, never one already set correctly; where known, `repair.accepted` lists the accepted values; overlapping domain filters identify `include_domains` and accept either `include_domains` or `exclude_domains`. `docs/tool-matrix.md:7` states `include_domains`/`exclude_domains` are lowercase hostnames, max 32.

### A2 — why earlier verification did not catch it

- M013 WP2 named `date_range`/`freshness`, `intent`, `cutoff_override.precision`, and the legacy `urls` alias; M034 added the overlapping domain pair. Neither added a branch for an invalid domain entry, an overlong list, language, region, or date_range parsing/comparison errors.
- `tests/mcp_tools.rs` covers `max_results`, mutually exclusive date_range/freshness, overlapping domain filters, empty bundle, retain without index, and non-HTTP fetch scheme; it has no test for an invalid include/exclude domain entry, an overlong domain list, an invalid language or region, or a malformed date_range.
- `tests/web_search_integration.rs` has the zero `max_results` field-and-interval test; no test calls `run_web_search` with an invalid domain filter entry.

## Objective

1. Add field-specific branches in `validation_repair` before the generic `invalid query:` arm; keep the error message, `ToolErrorCode::InvalidSemanticValue`, and `repair.field`/top-level `field` agreement unchanged.
2. Map each query subfield message to the field the caller must change and its accepted value shape:
   - `invalid include_domains entry:` -> field `include_domains`, accepted `["lowercase hostnames"]`.
   - `invalid exclude_domains entry:` -> field `exclude_domains`, accepted `["lowercase hostnames"]`.
   - `include_domains must contain <=` -> field `include_domains`, accepted `["at most 32 entries"]`.
   - `exclude_domains must contain <=` -> field `exclude_domains`, accepted `["at most 32 entries"]`.
   - `invalid language:` -> field `language`, accepted `["a 2-32 character language tag (for example en or en-US)"]`.
   - `invalid region:` -> field `region`, accepted `["a 2-32 character region code (for example US or GB)"]`.
   - `invalid date '` with `expected YYYY-MM-DD` -> field `date_range`, accepted `["YYYY-MM-DD"]`.
   - `date_range start must be <= end` -> field `date_range`, accepted `["a start date at or before the end date"]`.
3. Keep `query must not be empty` mapping to field `query` with `accepted: [non-empty query]`; keep `range_rejection` for numeric caps and the existing overlapping-domain, date_range/freshness, intent, cutoff_override, and fetch-url branches.
4. Add handler-level tests in `tests/mcp_tools.rs` that assert code, message, top-level field/accepted, and `repair.field`/`repair.accepted` for each new mapping, plus controls that empty query, zero `max_results`, and overlapping domains keep their current repairs.
5. Update `docs/tool-matrix.md:167` with the domain-entry, domain-limit, language, region, and date_range examples, and leave the advertised surface byte-identical.

## Non-goals

- Do not change any validation message in `src/core/query.rs` or `src/core/validation.rs`, the `invalid query:` wrapper, or the `ToolErrorCode`.
- Do not change the acceptance rules, domain normalization, list cap, language/region syntax, or date parsing.
- Do not change `include_domains`/`exclude_domains` native or local enforcement, `capability_enforcement` telemetry, or routing.
- Do not change `security_search`, `repo_search`, `research_search`, `fetch`, or any other tool's repair mapping; do not edit M013, M017, or M034 plans or closure records.
- Do not add a tool, alias, argument, schema property, provider, config key, `WarningCode`, fixture, or new dependency.

## Invariants that cannot regress

- An empty query still returns `invalid_semantic_value` with field `query` and accepted `[non-empty query]`.
- A zero `max_results`, zero `max_chars`, zero `max_items`, zero `max_total_chars`, zero `timeout_ms`, or an over-cap `excerpt_count` keeps its field and accepted interval through `range_rejection`.
- Mutually exclusive `date_range`/`freshness` still names `date_range` and accepts either `date_range` or `freshness`; overlapping domain filters still name `include_domains` and accept either list name.
- The error `message` and `code` stay byte-identical; only `field`, `accepted`, and `repair.field`/`repair.accepted` change for the newly named subfields.
- The advertised surface is byte-identical; focused suites and `make check` exit 0; no fixture, warning code, provider, or config change.

## Expected production changes

- `src/mcp/tools/common.rs`: add the new branches in `validation_repair` before the generic query arm; no new helper type or allocation beyond the existing `RepairHint`.
- `tests/mcp_tools.rs`: add `invalid_domain_filter_entries_name_the_offending_list`, `overlong_domain_filter_lists_name_the_list_limit`, `invalid_language_and_region_repairs_name_their_field`, and `malformed_date_range_names_date_range`; each asserts `code: invalid_semantic_value`, the unchanged message, top-level `field`/`accepted`, and `repair.field`/`repair.accepted`.
- `tests/web_search_integration.rs`: add one handler-level invalid include-domain control if the `mcp_tools` helper reuses the tool entry point; no new fixture.
- `docs/tool-matrix.md:167`: add the domain-entry, domain-limit, language, region, and date_range examples beside the existing repair-field rule.
- `docs/test-inventory.md`: update measured totals and the `mcp_tools` and `web_search_integration` suite rows.
- `plans/closure/mcp-tool-surface/081-status.md`, `plans/registry.md`, and `plans/subsystems/mcp-tool-surface-corrective-addendum.md`.

## Migration and compatibility
Additive error metadata: the same error `code` and `message` carry a truthful `field` and `accepted` set. A client that previously ignored `repair.field` sees no behavior change; a client that follows `repair.field` now changes the offending field instead of `query`. No config migration, provider change, argument change, schema change, warning code, or fixture change is needed.

## Ordered work packages

1. **WP1 — Regress.** Add the new handler tests; on the pre-fix tree confirm each fails with `field: query` and `accepted: [non-empty query]`, and retain the log.
2. **WP2 — Repair branches.** Add the field-specific branches in `validation_repair` before the generic query arm; keep the messages and codes unchanged.
3. **WP3 — Focused suites.** Run `mcp_tools`, `web_search_integration`, the `mcp_tool_contract` surface pin, `mcp_schema_slimming`, and `static_guards`; confirm the existing repair controls pass unchanged.
4. **WP4 — Mutation.** Remove one new branch (for example `invalid include_domains entry:`) and confirm the new test fails; restore it byte-identically and retain hashes plus the log.
5. **WP5 — Live probe.** Re-run `val_ws_bad_include_domains` and a new exclude-domain and overlong-list probe over `mcp stdio` with the same client and retain the after JSON under `~/eggsearch-evidence/2026-12-17/m081/after/`; assert the reported field, accepted set, and unchanged message.
6. **WP6 — Verify, document, record.** Run the canonical gate, update measured counts and docs, write the closure record, and update the registry and addendum.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tools
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test web_search_integration
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract full_preset_advertisement_is_byte_identical_to_the_pinned_surface
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `src/mcp/tools/common.rs`, `tests/mcp_tools.rs`, `tests/web_search_integration.rs`; no new dependency.
- `docs/tool-matrix.md:167`, `docs/test-inventory.md` measured counts and suite rows; closure, registry, addendum.
- Module ratchet: `src/mcp/tools/common.rs` stays at or below 1,600 lines and 80 KB; the test suites are not source ceilings.

## Acceptance criteria

1. An invalid `include_domains` entry (scheme, credentials, port, path, wildcard, whitespace, empty, or over-length) returns `code: invalid_semantic_value`, unchanged message, `field: include_domains`, `accepted: [lowercase hostnames]`, `repair.field: include_domains`, and `repair.accepted: [lowercase hostnames]`; an invalid `exclude_domains` entry does the same for `exclude_domains`.
2. An overlong `include_domains` or `exclude_domains` list returns `field` and `repair.field` naming that list and `accepted: [at most 32 entries]` while the message keeps `must contain <= 32 entries`.
3. An invalid `language` or `region` returns its own field with the 2-32 character accepted shape; a malformed `date_range` date or reversed range returns field `date_range` with `YYYY-MM-DD` or the start-at-or-before-end accepted shape; empty query keeps `field: query` and `accepted: [non-empty query]`; zero `max_results` and overlapping domains keep their current fields and accepted sets.
4. The post-fix retained live probe `val_ws_bad_include_domains` reports `field: include_domains` and `accepted: [lowercase hostnames]` with the same message and code; the exclude-domain and overlong-list probes report their own fields.
5. New tests fail on the pre-fix tree and against the restored branch mutation; focused suites and `make check` exit 0; the advertised surface is byte-identical; `src/mcp/tools/common.rs` stays within its ratchet; no tool, argument, schema, warning code, provider, config key, or fixture changes.
6. The closure record, registry row, and addendum row read `closed` with accurate evidence; M013, M017, and M034 stay `closed` and unmodified; registry and addendum keep `active`, M005 `closed`, and M021 `proposed`.

## Stop conditions

- If naming a subfield requires changing a validation message or acceptance rule, stop and record the conflict rather than widening the change.
- If a new `ToolErrorCode`, `WarningCode`, field, or fixture is needed, stop: the existing error envelope covers this repair metadata.
- If a requested `accepted` shape cannot be stated without guessing a value the validator does not accept, stop and record the gap instead of inventing a vocabulary.

## Required closure evidence

- Pre-fix and post-fix probe JSON for `val_ws_bad_include_domains`, an exclude-domain entry probe, and an overlong domain-list probe under `~/eggsearch-evidence/2026-12-17/m081/{before,after}/`, with probe id, date, version, and egress class.
- Focused test logs, mutation log with reverted file hashes, canonical gate log with `GATE_EXIT`, measured test counts, closure record, and registry/addendum updates.
