# M089 Brief Optional-Pruning Protected Truth-Marker Retention — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/089-brief-optional-pruning-truth-marker-retention.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M089

Implementation: M089 implementation commit `194baa6` on `release/v0.4.5` above `cf881a8` (registration; planning baseline `14f7aac`, `eggsearch 0.4.5`).

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. M089 changes only the brief optional-pruning key classification and its disjointness guard, plus the M087 regressions, documentation, and record correction; no schema shape, field, tool, alias, provider, warning code, config key, or advertised byte changed.

## Defect

M087's pre-primary optional-guidance pruning (`src/mcp/projection.rs:348-354`) used `brief_budget::optional_keys()` as an undifferentiated removal list. That list included `routing_summary`, `suggested_fetches_omitted`, and `next_actions_omitted` (`src/mcp/projection/brief_budget.rs:1-11` at `14f7aac`), so an over-budget grouped brief could drop protected compact truth markers while keeping primary records or even before primary-record omission. The 2026-12-18 post-closure audit of M086-M088 and the r10 live trial showed the regression: `scenario-base/scn3_security_search.json` omitted 1 primary group and lacked `routing_summary` while its compact probe still published it, and `scenario-base/scn2_repo_search.json` lacked the `suggested_fetches_omitted` marker (2) that the r9 baseline retained. The M087 regression `brief_grouped_search_omits_primary_records_only_after_optional_guidance` asserted that `routing_summary` was absent, encoding the defect; the M084 regression checked `routing_summary` and omission markers only on a payload where optional pruning never triggered. Documentation contradicted the retained-truth contract by listing `routing_summary` as both retained and optional, and the M087 closure record carried a stale `tests/mcp_projection.rs` hash (`d33249f1...` against the actual `f3fce23e...`) and an incorrect retained-truth claim.

## Change

1. `src/mcp/projection/brief_budget.rs` (66 lines / 1,488 bytes, SHA-256 `b45b758bf9bbf300079b82af08ebca447f843f73f495e8f4dc6da537d5bade2d`): `OPTIONAL_KEYS` now contains only true optional guidance/telemetry in order (`excerpt_economy`, `suggested_fetches`, `next_actions`, `providers_queried`, `workflow_coverage`, `capability_enforcement`, `query`); `routing_summary`, `suggested_fetches_omitted`, and `next_actions_omitted` were removed. A `#[cfg(test)] PROTECTED_BRIEF_KEYS` inventory and unit guard `optional_keys_are_disjoint_from_protected_truth_and_evidence_keys` assert the optional list is disjoint from the documented compact truth markers and retained evidence arrays.
2. `src/mcp/projection.rs` (1,555 lines / 56,094 bytes, SHA-256 `7cf26fb273b4c78f841d23ee670c2a6457ddeea31f101d868f6266d3136f6e69`): unchanged. The pre-primary optional-pruning loop and notice-fallback loop continue to share `brief_budget::optional_keys()`, so protected truth markers now survive optional pruning and primary omission. The post-recompute extreme-budget fallback at `:538-589` is unchanged and remains the only fallback that may remove remaining optional presentation keys after warning publication and recomputation.
3. `tests/mcp_projection.rs` (65 tests / 4,060 lines / 148,509 bytes, SHA-256 `1196ba1ea9a6832d4e7d9bb03affbbd31009fb42719ba86e94c7ab56eb32f1ad`): added the pre-fix regression `brief_grouped_search_retains_protected_truth_markers_when_pruning_optional_guidance` for over-budget grouped repo/research/security briefs that must retain `routing_summary`, `suggested_fetches_omitted`, and `next_actions_omitted` while dropping optional guidance; extended the `m087_grouped_payload` helper to produce 6 `next_actions` and 9 `suggested_fetches` (deriving `suggested_fetches_omitted: 1`, `next_actions_omitted: 1`), to derive `routing_summary` from `routing_decision` for `security_search` (top-level for repo/research), and to pad the query so pre-fix pruning reaches the protected markers; updated both existing M087 regressions to assert the protected truth markers in the optional-pruning-only and primary-omission cases while keeping `trust_markers`, warning pair/shape, count, and structured-evidence assertions. No assertion was weakened and no truth-marker deletion was restored.
4. Documentation updated in the implementation commit: `architecture/mcp.md:457`, `docs/tool-matrix.md:200`, and `docs/features.md:43-51` list the protected truth markers as retained, list only the remaining optional order, and state the existing extreme-budget fallback exception truthfully; `docs/test-inventory.md` records the measured totals and the updated `mcp_projection` count/description.
5. Record reconciliation in the implementation commit: `plans/closure/mcp-tool-surface/087-status.md` corrected in place (M022 precedent) with the accurate historical `tests/mcp_projection.rs` hash `f3fce23eafe2b765285b53ea1f5b6210fc005245f05374cf1ad1fb2e11f4680b`, a correction note for the stale hash in the historical `m087/fix-hashes.txt` and `restored-hashes.txt` (not rewritten), the corrected truth-marker claim, and the M089 evidence pointers. The actual hash correction is retained at `~/eggsearch-evidence/2026-12-18/m089/hash-correction.txt`.

## Mutation evidence

- Pre-fix regression: `brief_grouped_search_retains_protected_truth_markers_when_pruning_optional_guidance` failed with `repo_search lost suggested_fetches_omitted` (0 passed, 1 failed, 64 filtered; `~/eggsearch-evidence/2026-12-18/m089/pre-fix-regression.log`). The failure was re-confirmed against the final fixture.
- Reintroducing `routing_summary` into `OPTIONAL_KEYS` made the regression fail with `repo_search lost routing_summary` (0 passed, 1 failed, 64 filtered; `m089/mutation-routing-summary.log`); restored byte-identically to SHA-256 `b45b758bf9bbf300079b82af08ebca447f843f73f495e8f4dc6da537d5bade2d`.
- Reintroducing `suggested_fetches_omitted` made the regression fail with `repo_search lost suggested_fetches_omitted` (0 passed, 1 failed, 64 filtered; `m089/mutation-suggested-fetches-omitted.log`); restored byte-identically to the same hash.
- Reintroducing `next_actions_omitted` made the regression fail with `repo_search lost next_actions_omitted` (0 passed, 1 failed, 64 filtered; `m089/mutation-next-actions-omitted.log`); restored byte-identically to the same hash.
- Implementation and restored hashes are recorded in `m089/fix-hashes.txt` and `m089/restored-hashes.txt`.

## Live post-fix probes

The fresh r11 trial (`~/eggsearch-evidence/2026-12-18/agent-trial-r11/`, default-provider run under `default/`, audit `audit_r11.py`, summary `audit-r11.txt`) ran the fixed binary built from `194baa6` (SHA-256 `638038e969b672f77b23fb8f59713cfeac7f3e727374e317c054e39b9c227f60`; `agent-trial-r11/build.log`). It contains 18 live probes across `default/scenario-base` (13) and `default/fixes-probes` (5); all carry `probe_id`, `date: 2026-12-18`, `version: 0.4.5`, and `egress_class: direct`; both trial logs end `TRIAL_COMPLETE`; all probes are non-error; and the `tools/list` surface is unchanged at 9 unique tools with SHA-256 `d012af8d9e012df110ef3e3240c5cf57097f6441632ce941ff41b144ca927ee5`, matching r10.

- Default-provider conditions match the r10 comparison run. (An auxiliary r11 run with `r10-ts.toml` restricts providers to `hn_algolia` and `wikipedia` and returned fewer live results; it is not used for the r10 delta.)
- `scenario-base/scn2_repo_search` and `fixes-probes/fix_repo_search_brief_8k`: returned 2 groups (`returned_count: 2`, `omitted_count: 3`), dropped all observable optional guidance/telemetry (`excerpt_economy`, `suggested_fetches`, `next_actions`, `providers_queried`, `query`), and retained `suggested_fetches_omitted: 2` plus `trust_markers`, `retrieval_status`, `conflict_indicator`, `projection_excerpts_trimmed`, `resolved_hints_summary`, `providers_failed`, `warnings`, and `structured_warnings`. The budget warning strings in both views match exactly (`brief budget 8000 chars omitted 3 item(s) after clipping; first: Other`). The r10 delta shows `suggested_fetches_omitted` absent in r10 and present (2) in r11 while both runs dropped optional guidance.
- `scenario-base/scn3_security_search` and `fixes-probes/fix_security_search_brief_8k`: returned 1 group (`returned_count: 1`, `omitted_count: 1`), dropped all observable optional guidance/telemetry, and retained `routing_summary` (`degraded: false, partial: false, selected_count: 2, skipped_count: 2`) plus `capability_summary`, `resolved_identifiers`, `security_context`, `vulnerabilities`, `trust_markers`, `retrieval_status`, `warnings`, and `structured_warnings`. The budget warning strings in both views match exactly (`brief budget 8000 chars omitted 1 item(s) after clipping; first: General Context`). The r10 delta shows `routing_summary` absent in r10 and present in r11 while both runs dropped optional guidance.
- `scenario-base/scn_research_brief` and `fixes-probes/fix_research_search_brief_8k`: returned 1 group (`returned_count: 1`, `omitted_count: 0`, `returned_groups: 1`, `total_groups: 1`), dropped `excerpt_economy`, `suggested_fetches`, and `next_actions` while retaining `providers_queried` and `query`, and kept `claims`, `evidence_gaps`, `aggregate_scope`, `research_domain`, `trust_markers`, `retrieval_status`, `warnings`, and `structured_warnings`. `output_truncated: true` was set by optional pruning alone with no omission warning.
- Search-to-bundle chain: `scn1_bundle`, `scn2_bundle`, and `scn3_bundle` all succeeded with `bundle_id` values and 3 sources each; `scn1_bundle` and `scn3_bundle` carry 1 fetched item each. `scn2_fetch_selected` returned `fetched: 1`, `returned_count: 0`, `omitted_count: 1` exactly as r10 did (pre-existing fetch-brief behavior unchanged by M089), and `scn2_bundle` still succeeded from the search sources.
- Fetch links parity: `fix_fetch_links_compact` and `fix_fetch_links_brief_confirm` each returned 37 links, matching r10; no runtime behavior changed.
- `audit_r11.py` checks probe metadata, trial completion, errors, tool listing parity, nested truth markers (core markers, complete `trust_markers`, structured `routing_summary`, `warnings`/`structured_warnings` object shape and budget-message parity, count agreement between `returned_count` and the primary collection), optional-guidance pruning, search-to-bundle outcomes, and the r10 delta; it reports 0 violations. Live payloads did not produce `next_actions_omitted` because all live producers cap `next_actions` at 5; its retention is proven by the deterministic regression and the `next_actions_omitted` mutation, while `routing_summary` and `suggested_fetches_omitted` were observed live.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test mcp_projection` | 65 passed, 0 failed (`m089/focused-mcp_projection.log`; pre-fix 0 passed, 1 failed in `m089/pre-fix-regression.log`) |
| `cargo test --locked --all-features --lib brief_budget` | 1 passed, 0 failed (`m089/unit-brief-budget.log`) |
| combined focused suites | `batch_fetch_retrieval` 42, `docs_tool_names` 5, `mcp_projection` 65, `mcp_schema_slimming` 38, `mcp_tool_contract` 34, `mcp_tools` 82, `static_guards` 87 passed, 0 failed (`m089/focused-suites.log`) |
| `cargo fmt --check` | passed with no output (`m089/fmt-check.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` (`m089/planning-consistency.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 104 test result lines: 7,280 passed, 0 failed, 32 ignored (`m089/gate-impl.log`; closing re-run `m089/gate-closing.log`) |

Test-list measurements on 2026-12-18: `cargo test --locked --all-features -- --list` counted 7,308 tests and `-- --list --ignored` counted 32 (`m089/list-all-features.log`, `m089/list-all-features-ignored.log`); `--features mock` counted 7,254 tests and 6 ignored (`m089/list-mock.log`, `m089/list-mock-ignored.log`). `docs/test-inventory.md` records these totals and the updated `mcp_projection` suite description.

## Migration, security, and documentation

- Migration: no request or response schema, config schema, default, enum, tool, provider, or advertised byte changed. Protected brief truth markers are no longer removed by optional pruning; the extreme fallback is unchanged. No config migration or fixture change is needed.
- Security: no new input, output, network path, trust marker, or file write changed; the pruning helper only removes existing optional projection keys in a fixed order.
- Documentation: `architecture/mcp.md`, `docs/tool-matrix.md`, `docs/features.md`, and `docs/test-inventory.md` state the retained protected truth markers, remaining optional order, and truthful extreme-fallback exception. `plans/closure/mcp-tool-surface/087-status.md` carries the in-place correction note.

## Known limitations

- The post-recompute extreme-budget fallback in `src/mcp/projection.rs` remains unchanged and is still able to remove remaining optional presentation keys, including protected truth markers, only after warning publication and recomputation; the docs state this exception truthfully.
- Live payloads did not exceed the five-action cap, so `next_actions_omitted` was not observed in r11; the regression and its per-key mutation cover it, while `routing_summary` and `suggested_fetches_omitted` were retained live.
- Live provider results vary between runs. The r11 default-provider run matched r10 conditions; the auxiliary restricted-provider r11 run under `agent-trial-r11/scenario-base` and `fixes-probes` is retained but not used for the r10 delta.
- `scn2_fetch_selected` omitted its one selected fetch in both r10 and r11 with the empty results/omitted accounting; that pre-existing fetch-brief behavior is outside M089's grouped-search brief scope and the bundle still uses the search sources.

## Record reconciliation

M089 is corrective to M087, M084, and M085, which stay `closed` and are not reopened; M086 and M088 remain `closed` and unmodified. M021 stays `proposed`, so the corrective addendum stays `active`. The M087 closure record is corrected in place with a dated M089 correction note; historical mutation logs and hash files under `m087/` are not rewritten.

## Recommendation

Close M089. The protected truth-marker pruning defect is proven by a pre-fix failing regression, post-fix focused suites and the disjointness guard, three per-key mutations each failing and restoring byte-identically, the canonical gate exit 0, and fresh r11 live probes showing `routing_summary` and `suggested_fetches_omitted` retained while optional guidance is dropped with matching warning views, counts, and a succeeding search-to-bundle chain.
