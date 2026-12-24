# M084 Brief Projection Content Fidelity and Character Accounting — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/084-agent-trial-r6-brief-projection-content-and-accounting-truth.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M084

Implementation: M084 implementation commit `fed6587` on `release/v0.4.5` above `6ba8619` (registration `c0a6fda`, planning baseline `6ba8619`, `eggsearch 0.4.5`). The documentation updates for this plan landed with the M085 commit `5a1686c`, which extended the same brief sections.

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. The five fixes bring delivered brief projection behaviour back to the documented contracts; no schema shape, field, tool, alias, provider, warning code, config key, or advertised byte changed.

## Defect

The 2026-12-17 agent trial r6 (`~/eggsearch-evidence/2026-12-17/agent-trial-r6/`) exercised all nine canonical tools, three compatibility aliases, and the supplementary brief probes and found five brief-projection defects:

- A1: brief fetch `chars_returned` counted only `response.text` and ignored visible metadata, and never updated `telemetry.total_chars_returned`. Probe `fetch_detail_brief` returned 226 while the framed title was 85 characters and telemetry remained 311; `fetch_brief_repo` returned 4,000 against telemetry 9,770; `fetch_brief_links` returned 2,230 against telemetry 4,436 because links were stripped (A2).
- A2: brief fetch silently erased requested structured content: `fetch_brief_site` returned `response: {}` for a successful site item with `chars_returned: 121`; `fetch_brief_links` dialed `include_links: true` and lost all 37 links, `links_seen`, `links_truncated`, and link markers; `fetch_brief_repo` kept only `locator.kind` and `locator.path`, dropping host/owner/repo/ref_name, citation URLs, `representation`, `ref_resolved`, line spans, and `total_lines`; focused and container fetch briefs lost the entire `document` object (metadata, outline, and content-bearing `parts`).
- A3: brief `repo_map` erased `entries` and repository identity: probe `repo_map_brief` returned `returned_count: 0`, `omitted_count: 0`, `output_truncated: false` with no `entries` and no host/owner/repo/ref_name/resolved_ref_name/default_branch/tree_sha/provenance_pinned/projection_entries_truncated, although compact published 42 entries and the full identity.
- A4: brief research and security projections erased primary evidence: `research_search_brief_claims` dropped every `claims` record and `research_domain`, and gap evidence lost affected claim/source ids and recommended actions; `security_search_brief_kev` reduced `vulnerabilities` to severity/source and dropped `security_context`, `resolved_identifiers`, and vulnerability ids/CVSS/KEV/versions/ranges/summary; structured action inputs were stripped by the recursive allowlist.
- A5: brief nested truth and truncation markers were stripped: `retrieval_status`, `routing_summary`, `capability_summary`, `projection_excerpts_trimmed`, `projection_entries_truncated`, `derived_intent`, `resolved_hints_summary`, and complete `trust_markers` were built by the compact projection and then removed by `reduce_brief_fields`.
- A6: earlier verification missed this class: `tests/mcp_projection.rs` asserted brief `chars_returned` equals `text` only on metadata-less fixtures, asserted only that `repo_map` brief drops `root_entries`, and had no brief preservation tests for site maps, explicit links, repository citation/span fields, document metadata/parts, research claims, security context/KEV evidence, or nested truth markers.

Pre-fix regressions failed for the recorded reasons in `tests/mcp_projection.rs`: `brief_fetch_chars_count_visible_metadata_and_update_telemetry`, `brief_fetch_preserves_site_map_links_and_repo_truth`, `brief_fetch_preserves_document_identity_metadata_and_parts`, `brief_repo_map_preserves_entries_identity_and_counts`, `brief_research_preserves_claims_domain_and_gap_actions`, `brief_security_preserves_context_identifiers_and_advisory_evidence`, and `brief_preserves_nested_truth_markers_and_trust_details` all FAILED (52 passed, 7 failed; `m084/pre-fix-mcp-projection.log`, cargo exit 101).

## Change

1. `src/core/batch_fetch.rs` (573 lines / 22,667 bytes): now owns the shared `batch_returned_chars` readable-text measure (M036: Unicode scalar values in `text` plus bounded visible metadata: title, description, link URL/text, site-map origin and URL source/lastmod, repository locator values plus citation URLs) with its private helpers; `src/mcp/tools/batch_fetch.rs` (1,525 / 60,422), `src/mcp/tools/batch_fetch_item.rs` (397 / 17,655), and `src/mcp/tools/tests.rs` (1,073 / 35,210) import it instead of duplicating the measure.
2. `src/mcp/projection.rs` (1,550 lines / 55,656 bytes at `fed6587`; 1,558 / 56,163 after the M085 helper split): `recompute_brief_fetch_chars` measures each emitted projected `response` with the shared helper by item type (`web`/`repo`/`site`), writes each item's `chars_returned`, sets top-level `total_chars_returned` to the sum, and updates `telemetry.total_chars_returned` when telemetry is present. Failed or omitted items with a null response contribute 0; `payload_chars` keeps its serialized projected-response measure.
3. `src/mcp/projection/brief_fields.rs` (296 lines / 5,796 bytes): extends the allowlist and structural passthroughs with site-map, explicit-link, repository citation/span/representation, document metadata/outline/parts, `repo_map` entry/identity, research `claims`/`research_domain`/gap ids/actions, security `security_context`/`resolved_identifiers`/KEV/vulnerability evidence, and nested truth keys. `document` is allowlisted without duplicating bulky `blocks`/`chunks` bodies.
4. `entries` joins the primary-array key list so brief `repo_map` reports `returned_count`/`omitted_count` from retained entries, sets `output_truncated: true` with the existing omission warning when the budget removes entries, and keeps repository identity.
5. Seven regressions in `tests/mcp_projection.rs` cover A1-A5 (suite 52 -> 59): brief fetch chars/telemetry, site/links/repo truth, document identity/metadata/parts, repo_map entries/identity/counts, research claims/domain/gap actions, security context/identifiers/KEV, and nested truth markers plus trust details.
6. Summary: the shared M036 measure is now single-sourced in core; brief retains requested structured content and nested truth without rewriting compact/standard/diagnostic output or the advertised surface.

## Mutation evidence

Seven mutations reverted each production fix category in turn and ran the matching regression; all failed with exit 101 and were restored byte-identically:

- Char/telemetry recompute removed from `src/mcp/projection.rs`: `brief_fetch_chars_count_visible_metadata_and_update_telemetry` failed (0 passed; 1 failed; 58 filtered; `m084/mutation-char-accounting.log`); original and restored SHA-256 `84b2d6e0cb7838c78706777029f052e4b0429a2a65a0113fefdc7a0d3f8bc95a`.
- Site/links/repo allowlist keys removed from `src/mcp/projection/brief_fields.rs`: `brief_fetch_preserves_site_map_links_and_repo_truth` failed (0 passed; 1 failed; 58 filtered; `m084/mutation-fetch-structured-1.log`).
- Document allowlist/passthrough removed from `src/mcp/projection/brief_fields.rs`: `brief_fetch_preserves_document_identity_metadata_and_parts` failed (0 passed; 1 failed; 58 filtered; `m084/mutation-fetch-structured-2.log`).
- `repo_map` entries/identity/primary-key revert in `src/mcp/projection.rs` and `src/mcp/projection/brief_fields.rs`: `brief_repo_map_preserves_entries_identity_and_counts` failed (0 passed; 1 failed; 58 filtered; `m084/mutation-repo-map-entries.log`).
- Research keys removed from `src/mcp/projection/brief_fields.rs`: `brief_research_preserves_claims_domain_and_gap_actions` failed (0 passed; 1 failed; 58 filtered; `m084/mutation-research-security-1.log`).
- Security keys removed from `src/mcp/projection/brief_fields.rs`: `brief_security_preserves_context_identifiers_and_advisory_evidence` failed (0 passed; 1 failed; 58 filtered; `m084/mutation-research-security-2.log`).
- Nested truth markers removed from `src/mcp/projection/brief_fields.rs`: `brief_preserves_nested_truth_markers_and_trust_details` failed (0 passed; 1 failed; 58 filtered; `m084/mutation-nested-truth.log`).

`src/mcp/projection/brief_fields.rs` original and restored SHA-256 is `eef0bb477a8513367e3bac0841d88dcf2b2d8ee85036439ef949a4176957112f`; every original/restored pair matches in `m084/mutation-hashes.txt`.

## Live post-fix probes

The same 121-probe base trial, 13-probe operator trial, and 18 supplementary edge/brief probes were run against `fed6587` under `~/eggsearch-evidence/2026-12-17/agent-trial-r7/` (baseline `agent-trial-r6/` retained unchanged). The r7 root retains 124 base files, 16 operator files, 9 edge files, 6 edge-brief files, 8 edge-brief-all files, 5 edge-brief-search files, and 5 edge-brief-rs files; all seven logs end `TRIAL_COMPLETE`; every probe JSON carries `probe_id`, `date: 2026-12-17`, `version: 0.4.5`, and `egress_class: direct`. Summary documents: `~/eggsearch-evidence/2026-12-17/m084/live-r7-audit.txt` and `live-r7-verification.txt`.

- Coverage: all nine advertised tools (`build_evidence_bundle`, `fetch`, `knowledge_brief`, `provider_status`, `repo_map`, `repo_search`, `research_search`, `security_search`, `web_search`) and all three compatibility aliases (`web_fetch`, `batch_fetch`, `repo_fetch`) were exercised. r7 matched r6 with identical probe sets, 0 `is_error` differences (24 expected validation errors in the base trial, 2 in edge-brief-all), 0 `model_resolution` differences across 55 base and 13 operator `knowledge_brief` probes, and an equal `tools/list` result (SHA-256 `dec195700b0d8cb6c64d984b95a2468aed09fe371d35194a6b889357b9ab9af0`; no advertised bytes moved).
- A1 fixed live: `fetch_detail_brief` reports `chars_returned: 311` equal to the readable-text measure (226 text + 85 title), top-level `total_chars_returned: 311`, and `telemetry.total_chars_returned: 311`; `fetch_brief_repo` reports 4,091 (4,000 clipped text plus 91 locator/citation metadata) with telemetry 4,091; `fetch_brief_links` reports 3,049 with telemetry 3,049 across 37 links.
- A2 fixed live: `fetch_brief_site` keeps `response.site_map` (origin `https://www.rust-lang.org`, counts, `truncated: true`, URL entries, `chars_returned: 121`); `fetch_brief_links` keeps 37 `links`, `links_seen: 37`, `links_truncated: false`, and document metadata keys; `fetch_brief_repo` keeps full locator keys (host, kind, owner, path, ref_name, repo), `browser_url`, `ref_resolved: HEAD`, `returned_line_start: 1`, `returned_line_end: 265`, `total_lines: 265`; document metadata keys (kind, metadata, outline, parts_total, render_format, text counts/format/truncated) are kept without duplicate `blocks`/`chunks`.
- A3 fixed live: `repo_map_brief` keeps 5 `entries` with `returned_count: 5`, `omitted_count: 0`, `output_truncated: false`, repository identity (host, owner, repo, ref_name, resolved_ref_name, default_branch, tree_sha, commit_sha, provenance_pinned, projection_entries_truncated), `trust_markers`, and matching warning views.
- A4 fixed live: `research_search_brief_claims` keeps 2 `claims`, `research_domain: general`, retrieval status keys, `projection_excerpts_trimmed: false`, and trust markers; `security_search_brief` keeps 2 `vulnerabilities`, `security_context`, `resolved_identifiers`, `capability_summary`, retrieval status, and trust markers; `security_search_brief_kev` keeps the KEV vulnerability (catalog/due dates, ransomware usage, product, required action, vendor) and full vulnerability fields.
- A5 fixed live: nested truth markers (`retrieval_status`, `routing_summary`, `capability_summary`, `projection_excerpts_trimmed`, `derived_intent`, `resolved_hints_summary`, `trust_markers`) are present across the r7 brief matrix.
- Operator trial: `agent-trial-r7/plan_operator.json` under `yahoo-60s.toml`; 13/13 probes succeeded with `knowledge_brief` model resolution identical to r6.
- The r7 audit found two new warning-projection defects while verifying M084: three over-budget grouped-search brief probes dropped the typed `fetch_content_truncated` twin while keeping the string warning, and search-tool/`repo_map` brief budget warnings used bare strings instead of `{provider_id, message}` objects. They were registered as M085 (`plans/implementation/mcp-tool-surface/085-agent-trial-r7-brief-warning-view-parity-and-shape.md`), fixed in `5a1686c`, and closed in `plans/closure/mcp-tool-surface/085-status.md`. The fresh r8 trial confirmed the M085 fixes, re-verified every M084 fix above, and found no new live defect. All five M084 fixes remained verified in both r7 and r8.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test mcp_projection` | 59 passed, 0 failed (`m084/post-fix-mcp-projection.log`; pre-fix 52 passed, 7 failed in `m084/pre-fix-mcp-projection.log`) |
| `cargo test --locked --all-features --test batch_fetch_retrieval` | 42 passed, 0 failed (`m084/focused-batch_fetch_retrieval.log`) |
| `cargo test --locked --all-features --test mcp_tools` | 82 passed, 0 failed (`m084/focused-mcp_tools.log`) |
| `cargo test --locked --all-features --test static_guards` | 87 passed, 0 failed (`m084/focused-static_guards.log`) |
| `cargo test --locked --all-features --test mcp_tool_contract` | 34 passed, 0 failed (`m084/focused-mcp_tool_contract.log`) |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 37 passed, 0 failed (`m084/focused-mcp_schema_slimming.log`) |
| `cargo test --locked --all-features --test docs_tool_names` | 5 passed, 0 failed (`m084/focused-docs_tool_names.log`) |
| `cargo test --locked --all-features --lib` | 4,187 passed, 0 failed (`m084/focused-lib.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 104 test result lines: 7,273 passed, 0 failed, 32 ignored (`m085/gate-impl.log`; closing re-run in `m085/gate-closing.log`) |

Test list measurements on 2026-12-17: `cargo test --locked --all-features -- --list` counted 7,301 tests and `-- --list --ignored` counted 32 (`m085/list-all-features.log`, `m085/list-all-features-ignored.log`); `--features mock` counted 7,247 tests and 6 ignored (`m085/list-mock.log`, `m085/list-mock-ignored.log`). `docs/test-inventory.md` records these measured totals and the updated `mcp_projection` suite count.

## Migration, security, and documentation

- Migration: no request or response schema changes. Brief fetch responses keep their existing fields and add the previously dropped structured content/truth markers; `chars_returned`/`total_chars_returned` follow the already documented M036 readable-text measure and agree with `telemetry.total_chars_returned`, so values may increase when visible metadata is present or decrease to the clipped value when brief clips text. Brief `repo_map` gains `entries`/identity and accounts for them in `returned_count`/`omitted_count`; brief search responses retain structured evidence and nested markers. Diagnostics, compact, standard, schemas, and advertised surface are unchanged. No config migration, provider change, or new fixture is needed.
- Security: no new input, output, network path, trust marker, or file write; the projection change retains existing fields and measures existing data.
- Documentation: `docs/tool-matrix.md`, `architecture/mcp.md`, and `docs/features.md` (landed in `5a1686c`) state the brief fetch measure/telemetry agreement, the retained brief structured content and truth markers, warning priority, and primary-collection count meaning; `docs/test-inventory.md` records the measured suite counts and totals.

## Known limitations

- Brief remains a lossy view for intentionally reduced fields (search card `metadata`/`quality`/`providers`/`score`, group `quality_summary`, repository categorized duplicate sections, document `blocks`/`chunks` duplicates); M084 retains requested structured content without duplicating bulky bodies.
- `chars_returned` measures emitted projected response content only; failed/omitted items with a null response contribute 0.
- The r7 follow-up M085 warning-view parity and search-tool warning-shape defects were found during verification of this plan; they are fixed in `5a1686c` and verified in r8.
- No new fixture, schema property, warning code, or config key was added.

## Record reconciliation

M084 corrects no earlier closure record. M079, M080, M081, M082, and M083 remain `closed` and unmodified. M085 is the corrective registered from the r7 audit of this implementation and closes in the same pass (`plans/closure/mcp-tool-surface/085-status.md`). M021 stays `proposed`, so the corrective addendum stays `active`.

## Recommendation

Close M084. All five brief-projection findings are proven by pre-fix failing regressions, post-fix focused suites, seven byte-identical mutations, the canonical gate exit 0, and the fresh r7 base, operator, and supplementary trials, with the r8 re-trial confirming the fixes and no further live defect.
