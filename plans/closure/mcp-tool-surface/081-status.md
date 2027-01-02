# M081 Web-Search Query Subfield Validation Repair Fields — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/081-web-search-query-subfield-validation-repair-fields.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M081

Implementation: M079-M081 commit on `release/v0.4.5` above `481be1f` (planning baseline `0112b7c`, `eggsearch 0.4.5`).

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. Validation messages, `code`, and every existing repair arm stay unchanged; the change adds `repair.field` and `repair.accepted` metadata for the query subfield error families. `validation_repair` in `src/mcp/tools/common.rs` maps `invalid include_domains entry:` and `invalid exclude_domains entry:` to the named list with `["lowercase hostnames"]`, `include_domains must contain <=` and `exclude_domains must contain <=` to the named list with `["at most 32 entries"]`, `invalid language:` to `language` with `["a 2-32 character language tag (for example en or en-US)"]`, `invalid region:` to `region` with `["a 2-32 character region code (for example US or GB)"]`, `invalid date '` plus `expected yyyy-mm-dd` to `date_range` with `["YYYY-MM-DD"]`, and `date_range start must be <= end` to `date_range` with `["a start date at or before the end date"]`.

## Defect

Every `WebSearchRequest::validate()` error was wrapped as `invalid query: ...` by `run_web_search`, and `validation_repair` ended with a catch-all mapping any `invalid query:` message to `field: query` with `accepted: ["non-empty query"]`. A caller whose `include_domains`, `exclude_domains`, `language`, `region`, or `date_range` value was rejected was told to change `query`, which was already valid, and the offered repair could not clear the error.

- The retained 2026-12-17 pre-fix MCP stdio probes on the baseline `0112b7c` binary (`m081/before/val_ws_bad_include_domains.json`, `val_ws_bad_exclude_domains.json`, `val_ws_overlong_include_domains.json`) each returned `code: invalid_semantic_value`, `field: query`, `repair.field: query`, and `repair.accepted: ["non-empty query"]`, with the messages `invalid query: invalid include_domains entry: domain 'https://github.com' must not contain a scheme`, `invalid query: invalid exclude_domains entry: domain 'https://github.com' must not contain a scheme`, and `invalid query: include_domains must contain <= 32 entries`.
- The retained pre-fix `mcp_tools` run (`m081/pre-fix-mcp-tools.log`) failed all four new tests at `tests/mcp_tools.rs:284`, each observing `field: query` and `accepted: ["non-empty query"]`: `invalid_domain_filter_entries_name_the_offending_list`, `overlong_domain_filter_lists_name_the_list_limit`, `invalid_language_and_region_repairs_name_their_field`, and `malformed_date_range_names_date_range`.

## Change

1. `src/mcp/tools/common.rs`: added the eight query-subfield branches in `validation_repair` after the overlapping-domain branch and before the URL-scheme branch, with the field and accepted shapes listed above. The generic `invalid query:` fallback remains for the empty-query case; messages, codes, and existing repairs are unchanged. The file is 1,281 lines / 45,856 bytes against the 1,600-line / 80,000-byte ceiling.
2. `tests/mcp_tools.rs`: added `web_search_repair` and `assert_repair` helpers plus four tests: `invalid_domain_filter_entries_name_the_offending_list` (invalid include and exclude entries, with empty-query, zero-`max_results`, and overlapping-domain controls), `overlong_domain_filter_lists_name_the_list_limit` (33-entry include and exclude lists), `invalid_language_and_region_repairs_name_their_field`, and `malformed_date_range_names_date_range` (malformed `YYYY-MM-DD` and reversed start/end). The `mcp_tools` suite is 82 tests.
3. `docs/tool-matrix.md`: the repair paragraph now names the invalid domain entry, list-limit, language, region, and `date_range` repairs and their accepted shapes.

## Mutation evidence

Mutation WP1 removed the `invalid include_domains entry:` branch and left the generic query repair. `cargo test --locked --all-features --test mcp_tools invalid_domain_filter_entries_name_the_offending_list` failed (`0 passed; 1 failed; 81 filtered out`, exit 101) at `tests/mcp_tools.rs:284` with `field: query` and `accepted: ["non-empty query"]` (`m081/mutation.log`). The source was restored byte-identically to SHA-256 `a4a978799f5f0332e25130b473aff2885d26e793ab9a7e4864c60474c4123782` (the current file hash matches).

## Live post-fix probes

- `m081/after/val_ws_bad_include_domains.json`: `is_error: true`, `code: invalid_semantic_value`, `field: include_domains`, `repair.field: include_domains`, `repair.accepted: ["lowercase hostnames"]`, same message.
- `m081/after/val_ws_bad_exclude_domains.json`: `field: exclude_domains`, `repair.field: exclude_domains`, `repair.accepted: ["lowercase hostnames"]`, same message.
- `m081/after/val_ws_overlong_include_domains.json`: `field: include_domains`, `repair.field: include_domains`, `repair.accepted: ["at most 32 entries"]`, same message.
- `m081/before/_tools_list.json` and `m081/after/_tools_list.json` are byte-identical (61,361 bytes, SHA-256 `eca686137a1ffc46974e565d2d16195af740f0e2b8cecebc94f8427899a50a4f`).

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test mcp_tools` | 82 passed, 0 failed (`final/focused-tests.log`) |
| `cargo test --locked --all-features --test web_search_integration` | 92 passed, 0 failed (`final/focused-tests.log`) |
| `cargo test --locked --all-features --test mcp_tool_contract full_preset_advertisement_is_byte_identical_to_the_pinned_surface` | 1 passed, 0 failed (`final/focused-tests.log`) |
| `cargo test --locked --all-features --test static_guards` | 87 passed, 0 failed (`final/focused-tests.log`) |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 37 passed, 0 failed (`final/focused-tests.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 104 test result lines: 7,259 passed, 0 failed, 32 ignored (`final/gate-impl.log`; closing re-run in `final/gate-closing.log`) |

Test list measurements on 2026-12-17: `cargo test --locked --all-features -- --list` counted 7,287 tests and `-- --list --ignored` counted 32; `--features mock` counted 7,233 tests and 6 ignored (`final/list-*.log`). `docs/test-inventory.md` records those totals and the measured suite counts (`mcp_tools` 82, `mcp_tool_contract` 34, `mcp_schema_slimming` 37, `knowledge_delta_brief` 78).

## Migration, security, and documentation

- Migration: only the repair field and accepted metadata for rejected web-search query subfields change; validation messages, codes, and accepted valid requests are unchanged. No tool, argument, description, schema, alias, preset, provider, config key, warning code, or fixture changes.
- Security: no new input, output, network path, trust marker, or file write; the branches reuse the existing validation messages and `RepairHint` type.
- Documentation: `docs/tool-matrix.md` records the subfield repairs; `docs/test-inventory.md` records the measured totals and re-measured suite rows.

## Known limitations

- The generic `invalid query:` fallback remains for the empty-query repair; only the query subfield families named above have dedicated repairs.
- The live probes cover invalid include and exclude domain entries and an overlong include list; language, region, and `date_range` repairs are pinned by the deterministic handler tests.
- No new fixture or warning code was added.

## Record reconciliation

M081 corrects no earlier closure record. M013 and M034 remain `closed`; the overlapping-domain repair, empty-query repair, messages, and codes are preserved.

## Recommendation

Close M081. The wrong repair field is proven by the pre-fix probes and mutation, the four handler regressions pass, the focused suites and canonical gate exit 0, and the advertised surface stays byte-identical.
