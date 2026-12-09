# M034 — Request Repair Metadata, Repository Fallback Scope, and Fetch Text-Window Cost: Closure Record

Status: closed
Date: 2026-12-09
Baseline: `bf61699` on `release/v0.4.5` (trial-r11 baseline); validated working tree based on HEAD `56f5c39`
Plan: plans/implementation/mcp-tool-surface/034-request-repair-repository-fallback-and-fetch-window-cost.md
Evidence: baseline trial artifacts at ~/eggsearch-evidence/2026-12-09/trial-r11/. Candidate focused command output was observed in-session; it has not been retained as an external evidence bundle.

The M034 implementation adds actionable repair metadata to the five planned rejection paths, qualifies the no-native-code-provider text fallback to a resolved repository, names the repo-fetch locator and repo-map discovery step on 404, and removes the full block document from reduced projections of addressed fetches. The C2 security repair is request-aware at the MCP boundary: only the generic empty-query validation failure with a nonblank package and missing/blank ecosystem is attributed to ecosystem; an unrelated empty query still points to query. Existing validation acceptance behavior is unchanged.

## Delivered work

| Work package | Change | Evidence |
|---|---|---|
| WP1 — Repair metadata | C1-C5 now identify the caller-controlled field and accepted values. C2 uses the request context to offer the ten canonical package ecosystems only for package-without-ecosystem; the core validator remains generic. | src/mcp/tools/common.rs; src/mcp/tools/security_search.rs; src/mcp/tools/evidence_bundle.rs; src/mcp/tools/knowledge_brief.rs; tests/mcp_tools.rs |
| WP2 — Repository fallback scope | The no-native-code-search text fallback uses the resolved repository qualifier, and its warning explains whether qualification occurred. The rule is documented next to the shared repo/research/security workflow primitives. | src/meta/adapter/repo.rs; tests/repo_workflow.rs; architecture/research.md:176-179 |
| WP3 — Repo-fetch 404 | The failure names the forge/repository/ref/path locator and recommends repo_map for valid-path discovery. | src/mcp/tools/batch_fetch_item.rs:399 |
| WP4 — Fetch window cost | Reduced projections of addressed web-fetch responses omit full document blocks/chunks; diagnostic remains a passthrough and returned character accounting follows projected content. | src/mcp/projection.rs; tests/mcp_projection.rs:1649 |
| WP5 — Verification | Formatting, Clippy, six focused suites, and the isolated repo-fetch 404 regression passed. Canonical gate and live re-trial remain pending. | Focused validation and Gate result below |

## Requirement-to-evidence matrix

| # | Criterion | Evidence and result |
|---|---|---|
| 1 | C1-C5 report an actionable field and a non-empty accepted set with the existing stable error code. | Met by `overlapping_domain_rejection_names_both_repair_fields` in tests/mcp_tools.rs:247; `security_package_without_ecosystem_names_the_ecosystem_repair` in tests/mcp_tools.rs:320; `empty_evidence_bundle_names_both_input_fields` in tests/mcp_tools.rs:267; `retain_without_an_enabled_index_names_its_repair` in tests/mcp_tools.rs:283; and `invalid_fetch_scheme_names_the_accepted_url_forms` in tests/mcp_tools.rs:301. |
| 2 | Validation acceptance is unchanged; an empty query without a package is not misreported as an ecosystem repair. | Met by `empty_security_query_without_package_keeps_the_query_repair` in tests/mcp_tools.rs:353. Existing positive and negative behavior in the focused suites passed. |
| 3 | The repository text fallback is qualified when a locator resolves, retains a same-repository result, and reports the qualification in the warning. | Met by `repo_search_fallback_queries_are_qualified_to_the_requested_repo` in tests/repo_workflow.rs:128. |
| 4 | A repo-fetch 404 names the locator and a discovery step. | Met by `repo_fetch_404_error_names_locator_and_repo_map_discovery` in src/mcp/tools/batch_fetch_item.rs:399. |
| 5 | Addressed fetch projections window the response while diagnostic retains full blocks. | Met by `addressed_web_fetch_keeps_addressing_keys_under_brief_and_compact` in tests/mcp_projection.rs:1649. The live md-off3000 before/after payload measurement remains unverified. |
| 6 | The canonical gate and candidate live re-trial pass, with retained output and payload/fallback measurements. | Pending. GATE_EXIT: pending; neither make check nor the candidate live re-trial was run in this session. |

## Focused validation

`
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all -> exit 0
RUSTUP_TOOLCHAIN=1.89.0 cargo clippy --locked --all-targets --all-features -- -D warnings -> exit 0
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools --test repo_workflow --test mcp_projection --test web_fetch_integration --test mcp_schema_slimming --test mcp_tool_contract -- --nocapture -> exit 0
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features repo_fetch_404_error_names_locator_and_repo_map_discovery -> exit 0 (1 passed)
git diff --check -> clean
`

## Measured surface

The current mcp_schema_slimming --nocapture run reports full tools/list 34,050 bytes, SHA-256 b564b005b660499db98893b3070e921f0dc2ddc421615120588cd60d7786e3ab, compact tools/list 21,734 bytes, and all tool definitions 34,040 bytes. These equal the supplied M031 baseline: deltas are 0 bytes, 0 bytes, and 0 bytes respectively; the full surface remains 12 bytes below the 34,062-byte ceiling. The schema suite passed (33 passed, 0 failed). Its output also reports delta_from_32862=1188.

## Test inventory

Counts before the latest C2 changes (the previous successful focused run) and after the current run:

| Suite | Before | After | Delta |
|---|---:|---:|---:|
| mcp_tools | 54 passed | 56 passed | +2 C2 regressions |
| repo_workflow | 114 passed | 114 passed | 0 |
| mcp_projection | 48 passed | 48 passed | 0 |
| web_fetch_integration | 170 passed, 1 ignored | 170 passed, 1 ignored | 0 |
| mcp_schema_slimming | 33 passed | 33 passed | 0 |
| mcp_tool_contract | 30 passed | 30 passed | 0 |

All six suites reported 0 failures. Against the pre-M034 counts supplied for mcp_tools, repo_workflow, mcp_projection, and web_fetch_integration, totals are respectively 50->56, 113->114, 48->48, and 170 passed/1 ignored->170 passed/1 ignored. A pre-M034 count for the schema and tool-contract suites was not supplied.

## Gate result

GATE_EXIT: pending

The requested canonical make check was not run (integrating-session-owned and explicitly excluded). No live re-trial was performed and no candidate gate log was retained. This record therefore remains ready, not closed.

## Residuals

- The plan's proposed suite names repo_search_workflow, research_search_workflow, and security_search_workflow do not match the actual integration targets repo_workflow, research_workflow, and security_workflow. The plan and registry were left unchanged as instructed; only the six specified focused suites were run.
- The named candidate live probes, including sec-package, rs-understand, fetch-repo-matchtext, and md-off3000, have not been re-run. Live fallback result sets and before/after md-off3000 payload measurements remain outstanding.
- No release-note update was made; the plan's migration note calls for one for the fetch response-shape change.
- The focused validation and surface measurements are not a substitute for make check. The plan and roadmap status remain ready, as does this record.
