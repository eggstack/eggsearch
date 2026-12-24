# M034 — Request Repair Metadata, Repository Fallback Scope, and Fetch Text-Window Cost: Closure Record

Status: closed
Date: 2026-12-09
Baseline: `bf61699` on `release/v0.4.5` (trial-r11 baseline); validated working tree based on HEAD `56f5c39`
Plan: plans/implementation/mcp-tool-surface/034-request-repair-repository-fallback-and-fetch-window-cost.md
Evidence: baseline trial artifacts at ~/eggsearch-evidence/2026-12-09/trial-r11/; merged-candidate re-trial at ~/eggsearch-evidence/2026-12-09/m034/; gate log at ~/eggsearch-evidence/2026-12-09/gate-closing-m032-m034-m078-closed.log.

The M034 implementation adds actionable repair metadata to the five planned rejection paths, qualifies the no-native-code-provider text fallback to a resolved repository, names the repo-fetch locator and repo-map discovery step on 404, and removes the full block document from reduced projections of addressed fetches. The C2 security repair is request-aware at the MCP boundary: only the generic empty-query validation failure with a nonblank package and missing/blank ecosystem is attributed to ecosystem; an unrelated empty query still points to query. Existing validation acceptance behavior is unchanged.

## Delivered work

| Work package | Change | Evidence |
|---|---|---|
| WP1 — Repair metadata | C1-C5 now identify the caller-controlled field and accepted values. C2 uses the request context to offer the ten canonical package ecosystems only for package-without-ecosystem; the core validator remains generic. | src/mcp/tools/common.rs; src/mcp/tools/security_search.rs; src/mcp/tools/evidence_bundle.rs; src/mcp/tools/knowledge_brief.rs; tests/mcp_tools.rs |
| WP2 — Repository fallback scope | The no-native-code-search text fallback uses the resolved repository qualifier, and its warning explains whether qualification occurred. The rule is documented next to the shared repo/research/security workflow primitives. | src/meta/adapter/repo.rs; tests/repo_workflow.rs; architecture/research.md:176-179 |
| WP3 — Repo-fetch 404 | The failure names the forge/repository/ref/path locator and recommends repo_map for valid-path discovery. | src/mcp/tools/batch_fetch_item.rs:399 |
| WP4 — Fetch window cost | Reduced projections of addressed web-fetch responses omit full document blocks/chunks; diagnostic remains a passthrough and returned character accounting follows projected content. | src/mcp/projection.rs; tests/mcp_projection.rs:1649 |
| WP5 — Verification | Formatting, Clippy, six focused suites, and the isolated repo-fetch 404 regression passed; the canonical gate and the candidate live re-trial are recorded below. | Focused validation and Gate result below |

## Requirement-to-evidence matrix

| # | Criterion | Evidence and result |
|---|---|---|
| 1 | C1-C5 report an actionable field and a non-empty accepted set with the existing stable error code. | Met by `overlapping_domain_rejection_names_both_repair_fields` in tests/mcp_tools.rs:247; `security_package_without_ecosystem_names_the_ecosystem_repair` in tests/mcp_tools.rs:320; `empty_evidence_bundle_names_both_input_fields` in tests/mcp_tools.rs:267; `retain_without_an_enabled_index_names_its_repair` in tests/mcp_tools.rs:283; and `invalid_fetch_scheme_names_the_accepted_url_forms` in tests/mcp_tools.rs:301. |
| 2 | Validation acceptance is unchanged; an empty query without a package is not misreported as an ecosystem repair. | Met by `empty_security_query_without_package_keeps_the_query_repair` in tests/mcp_tools.rs:353. Existing positive and negative behavior in the focused suites passed. |
| 3 | The repository text fallback is qualified when a locator resolves, retains a same-repository result, and reports the qualification in the warning. | Met by `repo_search_fallback_queries_are_qualified_to_the_requested_repo` in tests/repo_workflow.rs:128. |
| 4 | A repo-fetch 404 names the locator and a discovery step. | Met by `repo_fetch_404_error_names_locator_and_repo_map_discovery` in src/mcp/tools/batch_fetch_item.rs:399. |
| 5 | Addressed fetch projections window the response while diagnostic retains full blocks. | Met by `addressed_web_fetch_keeps_addressing_keys_under_brief_and_compact` in tests/mcp_projection.rs:1649. The merged-candidate md-off3000 probe confirms the cost: `payload_chars` 28,042 on the trial-r11 baseline against 4,210 on the merged candidate, with `chars_returned` 852 and `text_chars_returned` 400 unchanged; the md-off3000 diagnostic probe keeps all 104 blocks at 28,330 payload characters. |
| 6 | The canonical gate and candidate live re-trial pass, with retained output and payload/fallback measurements. | Met: `GATE_EXIT: 0` on the merged tree, and the eight-probe re-trial is retained under `~/eggsearch-evidence/2026-12-09/m034/` beside the diagnostic probe, the calls file, and the raw output. |

## Focused validation

`
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all -> exit 0
RUSTUP_TOOLCHAIN=1.89.0 cargo clippy --locked --all-targets --all-features -- -D warnings -> exit 0
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools --test repo_workflow --test mcp_projection --test web_fetch_integration --test mcp_schema_slimming --test mcp_tool_contract -- --nocapture -> exit 0
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features repo_fetch_404_error_names_locator_and_repo_map_discovery -> exit 0 (1 passed)
git diff --check -> clean
`

## Measured surface

M034 changed no advertised property name, so the merged tree carries the surface measured for the merged candidate: full tools/list 36,299 bytes, SHA-256 a7a863518e1ffe3fc9a01488e25951d44ff64c58afd09224ba61b7c755ac0892, fingerprint b6efee129a80ac32; compact tools/list 21,734 bytes, fingerprint f32e9623e23dd93d; all tool definitions 36,289 bytes; four search schemas 14,362 bytes. The full surface is 12 bytes below the 36,311-byte ceiling. The mcp_schema_slimming suite passed (33 passed, 0 failed). The movement from the 34,050-byte M031 baseline is M033's, recorded in `033-status.md`; M034's own advertised delta is 0 bytes.

## Test inventory

Counts before the latest C2 changes (the previous successful focused run) and after the current run:

| Suite | M031 baseline | Merged tree | Delta |
|---|---:|---:|---:|
| mcp_tools | 50 passed | 58 passed | +6 C2 regressions, +2 M033 repairs |
| repo_workflow | 113 passed | 114 passed | +1 qualified-fallback regression |
| mcp_projection | 48 passed | 48 passed | 0 |
| web_fetch_integration | 170 passed, 1 ignored | 170 passed, 1 ignored | 0 |
| mcp_schema_slimming | 33 passed | 33 passed | 0 |
| mcp_tool_contract | 30 passed | 31 passed | +1 M033 envelope check |

All six suites reported 0 failures on the merged tree.

## Gate result

`GATE_EXIT: 0` — the canonical `make check` passed on the merged tree that carries this change: 103 test-binary invocations, 7,030 passed, 0 failed, 32 ignored, plus 4 feature-off parity tests; `planning-consistency: ok`; `repo-hygiene: ok`; `advisories ok, bans ok, licenses ok, sources ok`. Log: `~/eggsearch-evidence/2026-12-09/gate-closing-m032-m034-m078-closed.log`.

## Residuals

- The plan's proposed suite names repo_search_workflow, research_search_workflow, and security_search_workflow do not match the actual integration targets repo_workflow, research_workflow, and security_workflow. The plan and registry were left unchanged as instructed; only the six specified focused suites were run.
- The named candidate live probes, including sec-package, rs-understand, fetch-repo-matchtext, and md-off3000, were re-run against the merged candidate and are retained under `~/eggsearch-evidence/2026-12-09/m034/`. The fallback result set and the before/after md-off3000 payload measurements are recorded in the requirement matrix above.
- The release note for the fetch response-shape change was made: `CHANGELOG.md` records the addressed `web_fetch` projection under `### Changed`, naming the 28,042 to 4,210 payload-character movement.
- The focused validation and surface measurements are not a substitute for make check; the gate result above is. The plan, the registry row, and the corrective addendum row read closed.
