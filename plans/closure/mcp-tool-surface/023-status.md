# M023 — Security Search KEV Enrichment Identifier Truth: Closure Record

Status: closed
Date: 2026-12-08
Baseline: 4ec0d48 (release/v0.4.5; M022 closed)
Plan: plans/implementation/mcp-tool-surface/023-security-search-kev-enrichment-identifier-truth.md
Evidence: ~/eggsearch-evidence/2026-12-08/m023/ (plus the original r10 report at ~/eggsearch-evidence/2026-12-08/agent-trial-r10/)
Reviewed 2026-12-08: ~/eggsearch-evidence/2026-12-08/review/findings.md; gate re-run ~/eggsearch-evidence/2026-12-08/review/gate-review.log (GATE_EXIT: 0; 7,004 passed, 0 failed, 32 ignored).

The identifier union, truthful KEV summary, single reachable skip warning, and security architecture text are implemented. Both live diagnostic re-probes now expose a completed CISA KEV attempt and a KEV match. The integrated tree carries this milestone beside M024-M026, and the canonical gate passed on it (`GATE_EXIT:0`; 105 test-binary invocations, 7,004 passed, 0 failed, 32 ignored; log `~/eggsearch-evidence/2026-12-08/integrated/gate-5.log`). The mid-integration schema drift this record saw was M024's registered `model_id` description edit, re-pinned in that milestone.

## Delivered work

| Work package | Change | Evidence |
|---|---|---|
| WP1 — Identifier set | KEV lookup IDs are the sorted, deduplicated union of resolved CVEs, advisory cve_ids, and CVE-prefixed advisory osv_ids; matching KEV metadata is applied to CVE-valued osv_ids. | src/meta/security_search.rs:32-45, :797-845; unit test at :1630 |
| WP2 — Summary truth | VulnerabilitySummary.kev is Option<bool>: true for a KEV record, false only for a completed lookup miss, null when lookup did not run or failed. | src/core/security.rs:1380-1393; src/meta/security_search.rs:56-78, :1240; unit test at :1649 |
| WP3 — Skip warning | One message names both absence causes because the identifier union always looks up a supplied CVE; it says no CVE identifier was supplied or found in selected advisories. | src/meta/security_search.rs:48-50, :1748 |
| WP4 — Documentation | Documents the identifier union and true / false / null meanings in the owning security architecture page. | architecture/security.md:168-172 |
| WP5 — Live verification | Two MCP stdio re-probes return cisa_kev / kev_by_cve with success_with_results and one result, plus kev: true and kev_match. | Diagnostic payload paths listed below |

## Requirement-to-evidence matrix

| # | Criterion | Evidence and result |
|---|---|---|
| 1 | A caller CVE is looked up when OSV carries it only in osv_ids; live response has a cisa_kev attempt with a non-NotApplicable outcome. | Met in both diagnostic re-probes: provider_id=cisa_kev, subquery_id=kev_by_cve, attempt_outcome=success_with_results, state=satisfied, result_count=1. The matching vulnerability has osv_ids=[CVE-2021-44228], summary kev=true, and warning kev_match. |
| 2 | kev is null when lookup did not run, false only after a completed miss. | Unit test src/meta/security_search.rs:1649 covers unrun, completed miss, and failed outcomes; type is Option<bool> at src/core/security.rs:1393. |
| 3 | Skip warning does not ask for an identifier the caller supplied. | Unit test src/meta/security_search.rs:1748 asserts the stable prefix and exact reachable sentence; code at :48-50. |
| 4 | Existing cve_ids records retain lookup behavior. | cve_ids are included in the same union at src/meta/security_search.rs:37-42; union regression test at :1630. |
| 5 | Canonical gate passes on the closing tree and live probes are retained. | Met: the integrated gate passed on the closed tree; see the reproduced review log ~/eggsearch-evidence/2026-12-08/review/gate-review.log (GATE_EXIT: 0; 105 test-binary invocations, 7,004 passed, 0 failed, 32 ignored). Live probes are retained. |

## Focused validation

The initial M023 focused run passed: security_search unit tests 39/39; security_applicability_corpus 29/29; security_workflow 24/24; mcp_tools 50/50; tool_inventory_parity 5/5; mcp_schema_slimming 33/33. The following were also reported successful before the concurrent shared-tree edits: Rustfmt, cargo clippy --locked --all-features --all-targets, and cargo build --locked. This worker additionally ran provider_capability_contract: 24/24 passed.

The intermediate mcp_schema_slimming rerun was 31/33: cutoff_override_and_character_budget_constraints_are_advertised at tests/mcp_schema_slimming.rs:580 and full_and_compact_advertisements_are_smaller_than_the_ten_tool_baseline at tests/mcp_schema_slimming.rs:652 were attributable to M024's registered model_id description edit and its accepted surface re-pin. The integrated tree passes 33/33 at 34,050 bytes; see ~/eggsearch-evidence/2026-12-08/review/gate-review.log.

## Live probes

Both diagnostic requests used the built binary through MCP stdio and returned is_error=false. Diagnostic detail was added only to expose the serialized retrieval dimensions; the security arguments are the same as the earlier compact probes.

| Probe | Request | cisa_kev result | KEV result | Latency | Retained response |
|---|---|---|---|---:|---|
| W11 | query=log4j remote code execution; cve_id=CVE-2021-44228; include=[kev, exploit_context]; max_results=6 | success_with_results; 1 result | summary kev=true; kev_match | 15,998 ms | /Users/davidbowman/eggsearch-evidence/2026-12-08/m023/out/w11-diagnostic/w11-security-cve-diagnostic.json |
| X08 | cve_id=CVE-2021-44228; include=[kev] | success_with_results; 1 result | summary kev=true; kev_match | 15,794 ms | /Users/davidbowman/eggsearch-evidence/2026-12-08/m023/out/x08-diagnostic/x08-security-kev-only-diagnostic.json |

The diagnostic request files are retained at /Users/davidbowman/eggsearch-evidence/2026-12-08/m023/probes/w11-security-cve-diagnostic.json and /Users/davidbowman/eggsearch-evidence/2026-12-08/m023/probes/x08-security-kev-only-diagnostic.json. The original compact responses are retained at out/w11/w11-security-cve.json and out/x08/x08-security-kev-only.json under the same evidence root.

## Measured surface

| File | Baseline 4ec0d48 lines / bytes | Current lines / bytes | Diff lines (+/-) | Ceiling / note |
|---|---:|---:|---:|---|
| src/meta/security_search.rs | 2,170 / 84,300 | 2,272 / 87,905 | +115 / -13 | 88,000-byte limit; 95 bytes remaining |
| src/core/security.rs | 2,959 / 105,429 | 2,960 / 105,487 | +4 / -3 | Existing ratchet unchanged |
| architecture/security.md | 491 / 27,876 | 497 / 28,183 | +6 / -0 | Existing documentation limit unchanged |

The accepted re-pin is full tools/list 34,050 bytes, SHA-256 b564b005b660499db98893b3070e921f0dc2ddc421615120588cd60d7786e3ab, fingerprint 340dde5144f22b34; compact tools/list is 21,734 bytes and all tool definitions are 34,040 bytes. Both live MCP sessions advertised 9 tools. The full surface is 12 bytes below the 34,062-byte ceiling.

## Integration note: tool matrix applied

Applied at integration: docs/tool-matrix.md:12 carries the union and tri-state sentence; the integrator added the (SitemapFormatUnsupported, ...) and (IndexDisabled, ...) guard pairs.

## Gate result

GATE_EXIT: 0 (canonical gate on the closed tree; reproduced review log `~/eggsearch-evidence/2026-12-08/review/gate-review.log`; 105 test-binary invocations, 7,004 passed, 0 failed, 32 ignored)

## Integration note

The shared worktree contained concurrent milestone edits during the M023 implementation; the M023 worker changed only src/meta/security_search.rs, src/core/security.rs, architecture/security.md, and this closure record. docs/tool-matrix.md was corrected at integration.
