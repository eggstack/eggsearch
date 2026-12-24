# M085 Brief Budget Warning View Parity and Search-Tool Warning Shape — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/085-agent-trial-r7-brief-warning-view-parity-and-shape.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M085

Implementation: M085 implementation commit `5a1686c` on `release/v0.4.5` above `fed6587` (registration `1245aac`, planning baseline `fed6587`, `eggsearch 0.4.5`).

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. M085 restores the documented warning-view agreement and search-tool warning shape; no schema shape, field, tool, alias, provider, warning code, config key, or advertised byte changed.

## Defect

The 2026-12-17 agent trial r7 audit of `fed6587` (`~/eggsearch-evidence/2026-12-17/agent-trial-r7/`, audit at `~/eggsearch-evidence/2026-12-17/m084/live-r7-audit.txt`) found two brief-projection defects while verifying M084:

- D1: three of five over-budget grouped-search brief probes kept the string `brief budget ...` warning in `warnings` but lacked the typed `fetch_content_truncated` entry in `structured_warnings`: `edge-brief-all-probes/security_search_brief.json` (7,799 chars, `returned_count: 0`, `omitted_count: 2`, `output_truncated: true`), `edge-brief-rs-probes/research_search_brief_claims.json` (7,944 chars, omitted 3), and `edge-brief-search-probes/repo_search_brief.json` (7,875 chars, omitted 4). In r6 the same three probes carried the typed entry; the two larger-headroom r7 grouped probes (7,495 and 7,826 chars) still carried it. `push_brief_warning` pushed the string when it fit and skipped the serialized structured entry when `brief_serialized_chars(value) + cost + 1 > max_chars`; once M084 retained top-level `claims` or `vulnerabilities` beside the emptied `groups`, the removal loop had nothing left to remove, the response sat between `max_chars - 512` and `max_chars`, and the typed entry no longer fit while the shorter string did, with large optional `next_actions`, `suggested_fetches`, and `excerpt_economy` still present.
- D2: all five r7 grouped brief probes appended the budget warning as a bare JSON string beside object warnings in `warnings`. `architecture/mcp.md:453` and `docs/tool-matrix.md:176` state that `web_search`, `repo_search`, `research_search`, `security_search`, and `repo_map` publish top-level `warnings` as `{provider_id, message}` objects with `_system` for tool-generated warnings, while the `fetch` family keeps strings. `push_brief_warning` unconditionally pushed `Value::String(message)`, breaking the documented shape and mixing strings into an object array.
- D3: earlier verification missed this class: M084 live probes and regressions asserted typed warning presence only where there was ample headroom or a removable primary array, and the r6/r7 parity script compared `is_error` and `model_resolution`, not warning-view agreement or warning shape; no test asserted the shape of a brief-budget warning on a search tool or `repo_map`.
- Reviewed observation: grouped briefs report `returned_count: 0` with `omitted_count` 2-3 while retaining two `claims` or `vulnerabilities` records, because `returned_count`/`omitted_count` count the primary collection (`results`/`groups`/`entries`). This is existing primary-collection accounting (r6 already counted only the primary collection) and was documented rather than changed.

Pre-fix regressions failed for the recorded reasons in `tests/mcp_projection.rs`: `brief_grouped_research_tight_budget_keeps_matched_warning_views`, `brief_grouped_security_tight_budget_keeps_matched_warning_views`, and `brief_repo_map_budget_warning_uses_search_warning_object_shape` all FAILED (59 passed, 3 failed; `m085/pre-fix-mcp-projection.log`, cargo exit 101).

## Change

1. `src/mcp/projection/brief_warning.rs` (new, 121 lines / 3,427 bytes, SHA-256 `2da3f3c16dfcef832d5a817022b756053d8330dd09388b152593c24b4f01da92`): owns the tool-aware warning shape (`web_search`, `repo_search`, `research_search`, `security_search`, `repo_map` append `{provider_id: "_system", message}`; `fetch`/`batch_fetch` append strings), the typed `fetch_content_truncated` conversion, the atomic `try_push_brief_warning_pair`, and the `push_brief_warning` fallback. During implementation `src/mcp/projection.rs` grew to 1,667 lines and tripped the `ordinary_module_size_ceiling_enforced` static guard (1,600-line ceiling); extracting the warning helpers into this module restored `src/mcp/projection.rs` to 1,558 lines / 56,163 bytes and the guard passed.
2. `src/mcp/projection.rs` `project_brief` omission block: tries the full notice pair (string/view warning plus typed `fetch_content_truncated` entry), then a shortened notice pair, before touching optional keys; removes optional keys in the order `excerpt_economy`, `suggested_fetches`, `next_actions`, `providers_queried`, `routing_summary`, `workflow_coverage`, `capability_enforcement`, `suggested_fetches_omitted`, `next_actions_omitted`, `query`, marking `output_truncated: true`, then falls back to the legacy string notice. Protected M084 truth markers and structured evidence arrays are never removed; counts and primary-collection accounting are unchanged.
3. Regressions in `tests/mcp_projection.rs` cover D1 and D2 (suite 59 -> 62): `brief_grouped_research_tight_budget_keeps_matched_warning_views`, `brief_grouped_security_tight_budget_keeps_matched_warning_views`, and `brief_repo_map_budget_warning_uses_search_warning_object_shape`, with helpers `m085_budget_warning_message` and `m085_typed_budget_warning`; `brief_reports_omissions_with_a_warning_and_an_exact_count` was strengthened to require the full notice wording when headroom allows.
4. Documentation in the same commit: `docs/tool-matrix.md` (warning-object shape for brief budget warnings, brief retention/priority/primary-collection counts), `architecture/mcp.md` (warning views shape/priority, brief retention/accounting/counts), and `docs/features.md` (brief fetch chars/telemetry and Brief projection fidelity section, landing the M084 docs together with M085).

## Mutation evidence

Three mutations reverted each fix category in turn and ran its regression; all failed with exit 101 and were restored byte-identically:

- Warning object shape reverted in `src/mcp/projection/brief_warning.rs`: `brief_repo_map_budget_warning_uses_search_warning_object_shape` failed (0 passed; 1 failed; 61 filtered; `m085/mutation-warning-shape.log`); original and restored SHA-256 `2da3f3c16dfcef832d5a817022b756053d8330dd09388b152593c24b4f01da92`.
- Typed-twin/optional-key priority reverted in `src/mcp/projection.rs`: both grouped research and security tests failed (0 passed; 2 failed; 60 filtered; `m085/mutation-typed-twin-priority.log`); original and restored SHA-256 `ab5c8ef54f5b45c7019647bc48cad688314175e32a219b67aac2d35417d1296e`.
- Notice message downgrade (short-notice-first) reverted in `src/mcp/projection.rs`: `brief_reports_omissions_with_a_warning_and_an_exact_count` failed (0 passed; 1 failed; 61 filtered; `m085/mutation-message-downgrade.log`); original and restored SHA-256 `ab5c8ef54f5b45c7019647bc48cad688314175e32a219b67aac2d35417d1296e`.

Every original/restored pair matches in `m085/mutation-hashes.txt`.

## Live post-fix probes

The fresh 152-probe r8 trial (`~/eggsearch-evidence/2026-12-17/agent-trial-r8/`) was built from the fixed binary at `5a1686c` with plans copied from r7: 124 base files / 121 probes, 16 / 13 operator, 9 / 6 edge, 6 / 3 edge-brief, 8 / 5 edge-brief-all, 5 / 2 edge-brief-search, and 5 / 2 edge-brief-rs. All seven logs end `TRIAL_COMPLETE`; every probe JSON carries `probe_id`, `date: 2026-12-17`, `version: 0.4.5`, and `egress_class: direct`, with 0 missing probe ids. Summary documents: `~/eggsearch-evidence/2026-12-17/m085/live-r8-audit.txt` and `live-r8-verification.txt`.

- Parity r6/r7/r8: probe sets identical in every directory; 0 `is_error` differences (base 24 expected validation errors, edge-brief-all 2); 0 `model_resolution` differences across 55 base + 13 operator `knowledge_brief` probes; equal `tools/list` result (SHA-256 `dec195700b0d8cb6c64d984b95a2468aed09fe371d35194a6b889357b9ab9af0`; no advertised bytes moved).
- D2 fixed live: search/repo_map top-level warnings are `{provider_id, message}` objects and fetch/batch_fetch top-level warnings remain strings across every r8 probe and detail: 0 shape violations.
- D1 fixed live: five brief probes emit a budget warning; every one has `typed_match: true` (matching `fetch_content_truncated` message), `output_truncated: true`, and response serialized chars at or below 8,000: `edge-brief-all-probes/security_search_brief` 7,986 chars (short message `brief budget 8000 omitted 2`; 4 warnings / 4 structured), `edge-brief-search-probes/repo_search_brief` 7,123 (full notice, omitted 1), `edge-brief-search-probes/research_search_brief` 7,603 (omitted 3), `edge-brief-rs-probes/research_search_brief_claims` 7,104 (omitted 3; `excerpt_economy` and `suggested_fetches` dropped first while `next_actions` and `providers_queried` remained), and `edge-brief-rs-probes/security_search_brief_kev` 7,892 (omitted 2).
- M084 fixes re-verified in r8: 0 fetch character-accounting violations across brief probes; 0 protected M084 markers lost versus r7; `fetch_brief_site` keeps `site_map`, `fetch_brief_links` keeps 37 links plus document metadata keys, `fetch_brief_repo` keeps full locator/span truth, `repo_map_brief` keeps 5 entries and identity, research keeps 2 claims/`research_domain`, security keeps `security_context`/`resolved_identifiers`/KEV evidence, and nested truth markers remain present.
- `knowledge_brief` model-name matrix live: exact/published, aliases/prefix/free/tilde/casefold/dotted spellings, derived cutoffs, unresolved conflicts, published-only, average/near-miss candidates, space/underscore/dash hint spellings staying unresolved with bounded candidates, caller overrides for day/month/unknown, and absent/unknown/empty model values; all matched prior resolution with 0 differences. The operator trial (`yahoo-60s.toml`) succeeded 13/13 and matched r7.
- No new live defect was found in r8.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test mcp_projection` | 62 passed, 0 failed (`m085/post-fix-mcp-projection.log`; pre-fix 59 passed, 3 failed in `m085/pre-fix-mcp-projection.log`) |
| `cargo test --locked --all-features --test batch_fetch_retrieval` | 42 passed, 0 failed (`m085/focused-batch_fetch_retrieval.log`) |
| `cargo test --locked --all-features --test mcp_tools` | 82 passed, 0 failed (`m085/focused-mcp_tools.log`) |
| `cargo test --locked --all-features --test static_guards` | 87 passed, 0 failed (`m085/focused-static_guards.log`) |
| `cargo test --locked --all-features --test mcp_tool_contract` | 34 passed, 0 failed (`m085/focused-mcp_tool_contract.log`) |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 37 passed, 0 failed (`m085/focused-mcp_schema_slimming.log`) |
| `cargo test --locked --all-features --test docs_tool_names` | 5 passed, 0 failed (`m085/focused-docs_tool_names.log`) |
| `cargo fmt --check` | Passed with no output (`m085/fmt-check.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 104 test result lines: 7,273 passed, 0 failed, 32 ignored (`m085/gate-impl.log`; closing re-run in `m085/gate-closing.log`) |

Test list measurements on 2026-12-17: `cargo test --locked --all-features -- --list` counted 7,301 tests and `-- --list --ignored` counted 32 (`m085/list-all-features.log`, `m085/list-all-features-ignored.log`); `--features mock` counted 7,247 tests and 6 ignored (`m085/list-mock.log`, `m085/list-mock-ignored.log`). `docs/test-inventory.md` records these measured totals and the updated `mcp_projection` suite count.

## Migration, security, and documentation

- Migration: no request or response schema changes and no advertised bytes change. Brief budget warnings on search tools and `repo_map` change from bare strings to the already documented `{provider_id: "_system", message}` objects; string-warning consumers of those tools already read `warnings[].message` per `docs/tool-matrix.md:176`. Tight-budget grouped briefs may drop optional `excerpt_economy`/`suggested_fetches`/`next_actions` before dropping the typed `fetch_content_truncated` entry, staying within budget and preserving both warning views. Counts and retained evidence are unchanged in value. No config migration, provider change, or new fixture is needed.
- Security: no new input, output, network path, trust marker, or file write; the warning helper only projects existing omission facts in the tool's documented warning shape.
- Documentation: `docs/tool-matrix.md` and `architecture/mcp.md` state the search-tool/`repo_map` budget-warning object shape, warning priority over optional guidance, and primary-collection count meaning for grouped briefs; `docs/features.md` and `docs/test-inventory.md` record the brief fidelity and measured counts.

## Known limitations

- A string-only omission notice remains a last-resort fallback only when no optional key remains and even the shortened typed pair cannot fit at an extremely small configured budget; the ordinary default-budget grouped searches carry both warning views.
- Grouped brief `returned_count`/`omitted_count` count the primary collection (`results`, `groups`, or `entries`); retained evidence arrays such as `claims` or `vulnerabilities` are reported separately and do not change those counts.
- Operator warning counts vary with provider timeout; deterministic tests pin the warning behavior and the r8 delta/coverage checks match the baseline.
- No new fixture, schema property, warning code, or config key was added.

## Record reconciliation

M085 is corrective to M084, whose closure record is `plans/closure/mcp-tool-surface/084-status.md` and which closes in the same pass. M079-M083 remain `closed` and unmodified. M021 stays `proposed`, so the corrective addendum stays `active`.

## Recommendation

Close M085. Both warning-projection defects are proven by pre-fix failing regressions, post-fix focused suites, three byte-identical mutations, the canonical gate exit 0, and the fresh r8 base, operator, and supplementary trials with r6/r7/r8 parity and no new live defect.
