# M077 Security Search Blank Package/Ecosystem Selector Validation — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/077-security-search-blank-package-ecosystem-selector-validation.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M077

Implementation: M077 commit on `release/v0.4.5` above `5f26f35` (planning baseline `5f26f35`, `eggsearch 0.4.5`). The working tree also carries pre-existing uncommitted M005 changes and the delivered M062-M076 changes; they are not part of M077.

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. The helper requires visible non-whitespace text after control-character stripping on both package and ecosystem; `SecuritySearchRequest::validate()` rejects the empty-query blank-selector request; the validation message, response contract, warning text, native advisory operations, KEV enrichment, applicability assessment, grouping, suggested fetches, provider routing, and the advertised surface are unchanged. No tool, argument, description, schema, alias, preset, provider, config key, `WarningCode`, or fixture is added or changed by M077.

## Defect

`SecurityIdentifiers::has_strong_identifier()` treated `package` and `ecosystem` as strong whenever both options were present (`self.package.is_some() && self.ecosystem.is_some()`). `SecurityIdentifiers::parse()` drops empty normalized advisory ids but stores package and normalized ecosystem values verbatim, so `{"query":"","cve_id":"","package":"","ecosystem":""}` produced `package: Some("")` and `ecosystem: Some("")`, passed `SecuritySearchRequest::validate()`, and entered `run_security_search_plan()`. With both fields blank, `selector_web_query()` returned `""`, so the three web lanes would receive `""`, `" vendor advisory security bulletin"`, and `" mitigation workaround fix patch"`.

- The retained pre-fix MCP stdio probe (`m077/before/ss_blank_selectors.json`, 2026-12-16, `eggsearch 0.4.5`, egress class `direct`) returned `is_error: false` after 8.69 s, queried `duckduckgo`, `brave`, `yahoo`, and `osv`, and published generic `Vendor Advisories` 2, `Defensive Guidance` 5, and `General Context` 8 with `query: ""` and `resolved_identifiers` `package: ""` and `ecosystem: ""`.
- The same request against the pre-fix source in the handler regression returned `Ok` with `providers_queried: ["mock_a"]`, `attempted_job_count: 5`, `completed_job_count: 3`, and blank resolved identifiers (`m077/mutation-mcp-tools-blank.log`).
- Earlier verification missed it because `src/core/security_tests.rs` covered advisory ids, CWE, a valid package+ecosystem pair, and a missing ecosystem but not present-and-blank values, and `tests/mcp_tools.rs` covered the empty-query query repair and the package-without-ecosystem ecosystem repair but not all-selector-fields-blank.

## Change

1. `src/core/security.rs` imports `strip_control_chars` beside `TrustMarkers`, adds private `has_visible_text(value: &str) -> bool` using `!strip_control_chars(value).0.trim().is_empty()`, and changes the package+ecosystem arm of `SecurityIdentifiers::has_strong_identifier()` to require `has_visible_text` on both `package` and `ecosystem`. The file is 1,739 lines / 65,047 bytes against the 1,750-line / 70,000-byte ratchet.
2. `src/core/security_tests.rs` grows the `core::security` module from 93 to 96 tests with `has_strong_identifier_false_for_blank_package_or_ecosystem` (empty, whitespace, and control-only pairs), `validate_rejects_empty_query_with_blank_package_ecosystem`, and `validate_accepts_non_empty_query_with_blank_package_ecosystem`.
3. `tests/mcp_tools.rs` adds `empty_security_query_with_blank_identifiers_dispatches_nothing`, which uses a `CountingMockEngine` state and asserts the blank `query`/id/`package`/`ecosystem` request returns `invalid_semantic_value` with field `query`, accepted `["non-empty query"]`, matching repair, and zero engine calls. The `mcp_tools` suite is 78 tests.
4. Mutation WP4 restored `(self.package.is_some() && self.ecosystem.is_some())`: `cargo test --locked --all-features --lib blank_package` finished 1 passed, 2 failed, exit 101 (`m077/mutation-lib-blank.log`), and the handler test failed with `Ok` publishing `providers_queried: ["mock_a"]` and `attempted_job_count: 5` (`m077/mutation-mcp-tools-blank.log`). The source was restored byte-identically to SHA-256 `f95e75347807749eec7bee15e8af6b2fefb963eff53039018ca44dd1b36dedee` (`m077/source/security.sha256.before-mutation` and `.after-mutation`).
5. Post-fix MCP stdio probes (`m077/after/ss_blank_selectors.json` and `ss_blank_selectors_spaces.json`) both returned `is_error: true`; the reported request returned `code: "invalid_semantic_value"`, field `query`, message `invalid request: query must not be empty unless at least one strong identifier is provided (cve_id, ghsa_id, osv_id, rustsec_id, or package+ecosystem)`, and `repair.accepted: ["non-empty query"]` in 0.04 s, with no provider dispatch. The pre-fix binary SHA-256 was `2a854350d8ec5cd2cd8cb3414eef1ec6269b6707b1aa67cf0c5153c9a9b505f4` and the post-fix binary SHA-256 was `2db5287d9667c46a949a27e01356384d5143b62e6166479d8dcffda4c5f99571`; before/after probe JSON and `probe-summary.json` are retained under `m077/`.

## Mutation evidence

Mutation WP4 changed the package+ecosystem arm from `self.package.as_deref().is_some_and(has_visible_text) && self.ecosystem.as_deref().is_some_and(has_visible_text)` back to `self.package.is_some() && self.ecosystem.is_some()` while leaving `has_visible_text` in place; the only compiler diagnostic was the expected unused-function warning. The focused `core::security` filter `blank_package` ran 3 tests (1 passed, 2 failed, exit 101):

- `has_strong_identifier_false_for_blank_package_or_ecosystem` failed at `src/core/security_tests.rs:551`: blank package/ecosystem `""/""` was treated as strong.
- `validate_rejects_empty_query_with_blank_package_ecosystem` failed at `src/core/security_tests.rs:568`: `validate(512)` returned `Ok` instead of the query error.
- `empty_security_query_with_blank_identifiers_dispatches_nothing` failed at `tests/mcp_tools.rs:415`: the handler returned `Ok` with `providers_queried: ["mock_a"]` and `attempted_job_count: 5`.

The source was restored byte-identically to `f95e75347807749eec7bee15e8af6b2fefb963eff53039018ca44dd1b36dedee` before the focused suites and gate.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib core::security` | 96 passed, 0 failed, 4,089 filtered (`m077/post-lib-core-security.log`) |
| `cargo test --locked --all-features --test mcp_tools` | 78 passed, 0 failed (`m077/post-mcp-tools.log`) |
| `cargo test --locked --all-features --test security_workflow` | 31 passed, 0 failed (`m077/post-security-workflow.log`) |
| `cargo test --locked --all-features --test static_guards` | 87 passed, 0 failed (`m077/post-static-guards.log`) |
| `cargo test --locked --all-features --test mcp_tool_contract` | 34 passed, 0 failed (`m077/post-mcp-tool-contract.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 104 test result lines: 7,251 passed, 0 failed, 32 ignored (`m077/gate-impl.log`; re-run on the closed tree in `m077/gate-closing.log`) |

Test list measurements on 2026-12-16 on the dirty candidate: `cargo test --locked --all-features -- --list` counted 7,279 tests and `-- --list --ignored` counted 32; `--features mock` counted 7,225 tests and 6 ignored (`m077/list-all-features*.log`, `m077/list-mock*.log`). `docs/test-inventory.md` records those working-tree totals. The M077 commit stages only its own four-test delta on the `5f26f35` baseline (7,195 all-features / 7,141 mock; `mcp_tools` 61 tests), because the pre-existing uncommitted M005 and M062-M076 count changes remain uncommitted.

## Migration, security, and documentation

- Migration: only requests accepted with an empty query and only blank/whitespace/control-only package/ecosystem values change from an empty/selector-less web dispatch to the existing query validation error; no valid request changes. No schema, tool description, repair metadata, config key, provider, alias, preset, warning code, or fixture change is needed.
- Security: the check uses the existing `strip_control_chars()` sanitizer and never reads or derives from residual text; no new input, output, network path, trust-marker change, or file write is added. Native lookups, KEV enrichment, applicability, and provider routing are unchanged.
- Documentation: `architecture/security.md` states the visible-text requirement for `has_strong_identifier()`; `docs/test-inventory.md` records the measured totals and the `mcp_tools` row. `architecture/testing.md` was audited and needed no change because the suite count did not move. No tool/provider inventory or `docs/tool-matrix.md` change was needed.

## Known limitations

- A nonblank package or ecosystem with the other side missing/blank keeps the existing `ecosystem` repair path; only visible text on both sides counts as a strong identifier.
- A control-only package with a blank ecosystem is rejected by the core validator, but the handler's `package_without_ecosystem` repair heuristic still uses `trim()` and attributes the ecosystem field rather than the query field; this was left unchanged to preserve the M034 repair contract.
- No new end-to-end fixture was added; unit, recording-handler, and MCP stdio tests pin the validation and zero-dispatch behavior.

## Record reconciliation

M077 corrects no earlier closure record. M076, M039, and M034 remain `closed` and unmodified; M076's selector-derived web base query, non-empty query handling, raw response `query`, and M034's package-without-ecosystem repair are preserved. M034's statement that validation acceptance was unchanged described its own request-aware repair change; M077 intentionally changes acceptance only for blank/whitespace/control-only package+ecosystem values with an empty query.

## Recommendation

Close M077. The blank package/ecosystem request now fails validation with the query repair before any provider dispatch; the defect is proven by the pre-fix probe and mutation, the unit and handler regressions pass, the focused suites and canonical gate exit 0, and the advertised surface stays byte-identical.
