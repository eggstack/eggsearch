# M007 — Agent-Trial Default-Path and Context-Economy Correctives: Closure

Status: closed
Date: 2026-12-05
Baseline: `4f5bb58605c84662b2cbcdb7d8940fad37faa6d6` on `release/v0.4.5`
Plan: `plans/implementation/mcp-tool-surface/007-agent-trial-default-path-and-context-economy-correctives.md`
Live evidence: `~/eggsearch-evidence/2026-12-05/agent-trial-r2/` (baseline `r1/`–`r4/`, fixed `fixed/r1/`–`fixed/r4/`, `list/tools_list.json`)

Implementation is committed at `744570b118b4e0938a6fbbb5ad467a5f5449985d` on `release/v0.4.5`, over baseline
`4f5bb58605c84662b2cbcdb7d8940fad37faa6d6`.

## Delivered

| WP | Change | Files |
|---|---|---|
| WP1 | The default search budget rises from 8,000 ms to 15,000 ms, the pinned default assertion and every document that states the default follow, and the `request_deadline_exceeded` warning names the effective budget and the retry instruction. No per-call `timeout_ms` argument is added to a search tool. | `src/core/config/search_defaults.rs`; `src/core/config.rs`; `src/meta/adapter/execution.rs`; `docs/config.md`; `architecture/config.md` |
| WP2 | A zero-provider live aggregate returns the normal response envelope with `deltas: []`, the collected warnings, `budget_exhausted`, `model_resolution`, and `not_evidence_of_absence` instead of `BriefFailure::RetrievalFailed`. `refresh: "index"` is unchanged. | `src/meta/knowledge_delta/execute.rs`; `docs/tool-matrix.md` |
| WP3 | An omitted `provider_status.response_detail` resolves through `from_opt_for_profile` — compact under the full schema profile, brief under compact — instead of returning the raw payload. An explicit `diagnostic` is unchanged. | `src/mcp/tools/provider_status.rs`; `docs/tool-matrix.md`; `architecture/mcp.md` |
| WP4 | Brief projection exempts `next_actions` from the field reduction, so a retained entry keeps `input_template`, `source_ids`, `priority`, and `reason_code`. A full-file repository item in compact or brief detail drops `lines` and keeps `text`; `lines` is kept for a span, symbol, or explicit line range. | `src/mcp/projection.rs`; `src/mcp/projection/brief_fields.rs`; `src/mcp/projection/warning_views.rs` |
| WP5 | The three forge adapters emit the existing `forge_tree_truncated` prefix, `structured_warnings` is deduplicated by code and provider with an occurrence count, M007 did not collapse the six repeated `brave` `{provider_id, message}` objects in `warnings`, `providers_failed` stays the id list, and every structured warning carries a `recommended_action`. | `src/meta/forge_adapter/github.rs`; `src/meta/forge_adapter/gitlab.rs`; `src/meta/forge_adapter/gitea.rs`; `src/mcp/projection/warning_views.rs` |
| WP6 | The web, repo, and site fetch-item structs reject unknown fields with the field name and the accepted-shape list. Site discovery follows one hop when only the `www.` label changes on the same registrable domain, scheme, and port; every other cross-origin redirect stays refused. | `src/mcp/tools/fetch.rs`; `src/fetch/client.rs`; `src/fetch/origin.rs` |
| WP7 | The `batch_fetch` compatibility alias accepts `urls` without advertising a new argument, `repair.accepted` carries the accepted-shape list, semantic errors carry the same `{code, field, message, repair}` envelope as shape errors, and the doubled `invalid query:` prefix is gone. | `src/mcp/tools/batch_fetch.rs`; `src/mcp/tools/batch_fetch_item.rs`; `src/mcp/tools/common.rs`; `src/mcp/tools/web_search.rs` |
| WP8 | Web source cards carry an additive `display_title` with the un-fenced title beside the framed `title`. The frame stays in force, `stable_id` is unchanged, and no output-schema property is needed. | `src/core/source_card.rs`; `src/meta/adapter/normalization.rs`; `docs/tool-matrix.md`; `architecture/mcp.md` |
| WP9 | The regression tests and negative controls for WP1–WP8, the focused suites, the canonical gate, the affected documents, and the live re-trial. | `tests/`; `src/mcp/tools/browser_availability_tests.rs`; `docs/test-inventory.md` |

## Requirement-to-evidence matrix

The row numbers are the plan's F1–F10; each defect the plan names has its own row.

| # | Defect | Requirement | Negative control | Live evidence |
|---|---|---|---|---|
| F1 | The default search budget is shorter than the default fan-out | The default is 15,000 ms and a deadline warning names the budget and the retry | `shipped_search_timeout_default_is_15000_ms` (`config_validation`); `deadline_warning_reports_effective_timeout_and_retry` (`src/meta/adapter/tests.rs`) | Eight deadline probes complete instead of ending at 8.0–8.4 s: `03-repo-search-nl` 12,455 ms, `04-repo-search-symbol` 12,647 ms, `05-research-search` 12,548 ms, `26-research-compare` 15,010 ms, `51-repo-brief` 13,543 ms |
| F2 | The knowledge brief cannot succeed on its default path | A zero-provider aggregate returns a warning envelope, not `upstream_failed`; `refresh: "index"` is unchanged | `zero_provider_live_run_is_a_successful_non_absence_envelope`, `malformed_override_is_rejected_and_total_failure_returns_warning_envelope` (`knowledge_delta_brief`) | `08-knowledge-brief` 676-byte error → 3,918-byte ok with `coverage.empty_state_reason: "no_dated_sources"`; `41-knowledge-nomodel` 462-byte error → 4,531-byte ok; `53-knowledge-index` unchanged at 1,670 bytes |
| F3 | The diagnostic tool skips its own projection | The omitted default is at most 10,000 bytes and still reports every routable provider; `diagnostic` is unchanged | `provider_status_omitted_detail_projects_all_routable_providers`, `provider_status_explicit_diagnostic_remains_unprojected` (`mcp_tools`) | `09-provider-status` 61,106 → 5,845 bytes, `response_detail: "compact"`, 44 providers; `25-status-brief` unchanged at 5,843 bytes |
| F4 | Brief projection strips the executable part of a hint | A brief next action stays replayable | `economy_repo_map_preserves_bounded_executable_next_actions`, `brief_preserves_web_display_title` (`mcp_projection`) | `50-web-brief` next actions carry `input_template`, `priority`, `reason_code`, `source_ids`; `51-repo-brief` completes at 13,543 ms |
| F5 | Repository fetches return the file twice | A full-file repository payload is at most 60% of baseline; span behavior is unchanged | `economy_repo_fetch_omits_duplicate_full_file_lines`, `economy_repo_fetch_keeps_numbered_lines_for_ranges_spans_and_symbols`, `economy_repo_fetch_drops_lines_when_only_the_derived_code_span_is_present` (`mcp_projection`); `batch_repo_item_detail_controls_the_lines_array` (`batch_fetch_retrieval`) | `23-alias-repo-fetch` 31,443 → 13,349 bytes (42.4%); `52-fetch-span` unchanged at 2,525 bytes |
| F6 | A forge truncation fact is unclassified and warnings are triplicated | A truncated `repo_map` reports `forge_tree_truncated`; `structured_warnings` is deduplicated with counts, but M007 did not collapse the six repeated `brave` `{provider_id, message}` objects in `warnings`; every structured warning has a recommended action | `gitlab_entry_limit_warning_maps_to_repo_map_forge_tree_truncated` (`forge_adapter`); `warning_views_deduplicate_without_changing_diagnostics_or_provider_failures` (`mcp_projection`) | `10-repo-map` reports `forge_tree_truncated` with `provider_ids: ["github_tree"]` and a `recommended_action`; `26-research-compare` warning bytes 4,503 → 2,286 (see the measured split below) |
| F7 | Unknown fetch-item fields are ignored | `max_lines` is rejected with `field` and the accepted shapes; a known field still succeeds | `fetch_items_reject_unknown_fields_and_accept_known_fields_for_each_variant` (`src/mcp/tools/fetch.rs`) | `12-fetch-repo` 8,716-byte ok → 724-byte error naming `field: "max_lines"` and the three accepted shapes |
| F8 | Site inventory refuses a www-to-apex redirect | The www-to-apex site inventory succeeds; a redirect to a different registrable domain is still refused | `site_discovery_follows_one_www_to_apex_sitemap_redirect`, `site_discovery_refuses_a_second_www_to_apex_site_map_transition` (`site_map`) | `44-fetch-site` 541-byte refusal → 686-byte ok with `fetched: 1`; see the measured caveat below |
| F9 | Alias inputs are undiscoverable and the error envelope is inconsistent | The alias accepts `urls`; the missing-field error carries three accepted shapes; `items: []` and the empty query return a populated `repair`; the doubled prefix is gone | `batch_fetch_compatibility_alias_accepts_urls`, `batch_fetch_missing_items_has_a_repair_envelope`, `semantic_validation_errors_include_repair_hints_without_duplicate_prefixes` (`web_fetch_integration`) | `22-alias-batch-fetch` 154-byte "missing field `items`" → 223-byte error naming `field: "urls"`; `28-empty-query` 99 → 189 bytes with `repair.accepted: ["non-empty query"]` and one prefix |
| F10 | Trust fences are embedded in citation fields | Every web card carries `display_title` equal to the un-fenced title and the fingerprint is unchanged | `web_search_returns_clean_display_titles_without_changing_stable_ids` (`web_search_integration`); `brief_preserves_web_display_title` (`mcp_projection`) | `01-web-search-default` and `27-max-results-clamp` carry `display_title`; `stable_id` unchanged |

## Regression tests

- `config_validation::shipped_search_timeout_default_is_15000_ms`
- `meta::adapter::tests::deadline_warning_reports_effective_timeout_and_retry`
- `knowledge_delta_brief::zero_provider_live_run_is_a_successful_non_absence_envelope`
- `knowledge_delta_brief::malformed_override_is_rejected_and_total_failure_returns_warning_envelope`
- `mcp_tools::provider_status_omitted_detail_projects_all_routable_providers`
- `mcp_tools::provider_status_explicit_diagnostic_remains_unprojected`
- `mcp_projection::economy_repo_map_preserves_bounded_executable_next_actions`
- `mcp_projection::economy_repo_fetch_omits_duplicate_full_file_lines`
- `mcp_projection::economy_repo_fetch_keeps_numbered_lines_for_ranges_spans_and_symbols`
- `mcp_projection::economy_repo_fetch_drops_lines_when_only_the_derived_code_span_is_present`
- `mcp_projection::brief_preserves_web_display_title`
- `mcp_projection::warning_views_deduplicate_without_changing_diagnostics_or_provider_failures`
- `forge_adapter::gitlab_entry_limit_warning_maps_to_repo_map_forge_tree_truncated`
- `mcp::tools::fetch::tests::fetch_items_reject_unknown_fields_and_accept_known_fields_for_each_variant`
- `site_map::site_discovery_follows_one_www_to_apex_sitemap_redirect`
- `site_map::site_discovery_refuses_a_second_www_to_apex_site_map_transition`
- `web_fetch_integration::batch_fetch_compatibility_alias_accepts_urls`
- `web_fetch_integration::batch_fetch_missing_items_has_a_repair_envelope`
- `web_fetch_integration::semantic_validation_errors_include_repair_hints_without_duplicate_prefixes`
- `web_search_integration::web_search_returns_clean_display_titles_without_changing_stable_ids`
- `batch_fetch_retrieval::batch_repo_item_detail_controls_the_lines_array`

## Verification

Focused suites passed on the candidate:

```text
cargo test --locked --all-features --lib                   4051 passed
cargo test --locked --all-features --test config_validation 110 passed
cargo test --locked --all-features --test mcp_tools          34 passed
cargo test --locked --all-features --test mcp_projection     46 passed
cargo test --locked --all-features --test mcp_tool_contract  26 passed
cargo test --locked --all-features --test tool_inventory_parity 5 passed
cargo test --locked --all-features --test provider_routing  102 passed
cargo test --locked --all-features --test mcp_http           14 passed; 1 ignored
cargo test --locked --all-features --test keyless_core        24 passed
cargo test --locked --all-features --test fetch_proxy_route    7 passed
cargo test --locked --all-features --test web_search_integration 79 passed
cargo test --locked --all-features --test web_fetch_integration 162 passed; 1 ignored
cargo test --locked --all-features --test site_map             9 passed
cargo test --locked --all-features --test knowledge_delta_brief 33 passed
cargo test --locked --all-features --test knowledge_delta_index  1 passed
cargo test --locked --all-features --test repo_workflow      111 passed
cargo test --locked --all-features --test research_workflow  141 passed
cargo test --locked --all-features --test security_workflow   24 passed
cargo test --locked --all-features --test dispatch_fault_injection 34 passed
cargo test --locked --all-features --test evidence_contract   14 passed
cargo test --locked --all-features --test docs_config_snippets  2 passed
cargo test --locked --all-features --test docs_tool_names       3 passed
cargo test --locked --all-features --test static_guards       69 passed
cargo test --locked --no-default-features --features mock --test batch_fetch_retrieval 30 passed
```

`make check` exits 0 on the candidate: `cargo fmt --check`, `cargo clippy --locked --all-targets --all-features -- -D warnings`, `cargo check --locked --no-default-features`, the `documents` feature-off parity lane, `cargo test --locked --all-features` with 6,873 tests passing and 0 failing across 101 suites, `./packaging/check-repo-hygiene.sh`, `./packaging/check-dependency-policy.sh`, and `./packaging/check-contract.sh` including `planning-consistency: ok` and `catalog-verify: manifest and coverage table are current`.

The `tools/list` surface is byte-identical to the baseline. The JSON-RPC `tools/list` result holds 9 tools; the compact serialization is 32,862 bytes, the Python-default serialization is 35,079 bytes, and the sha256 of the compact serialization is `3a43c6c70ebf343d37fcf38a4952fa5dadb8a89bb11fd102df11d4765739270f` — identical in the baseline `list/tools_list.json` and in each of the four fixed rounds. The pinned in-repo fingerprints (`2497d6cf7194bedd` at 32,862 bytes, `28b4e2b35bcb18f6` at 22,113 bytes) are unchanged.

No predecessor closure record was modified. `git diff --name-only 4f5bb58..744570b -- plans/closure` is empty apart from the new M007 record.

## Live before and after

All 33 probes were re-run against the rebuilt candidate with the same driver and call files. Sizes are response payload bytes; the fixed column is `fixed/r1/` against baseline `r1/`.

| Probe | Baseline | Fixed |
|---|---|---|
| `01-web-search-default` | 5,815 ms / 12,825 B | 4,741 ms / 13,381 B (`display_title` added) |
| `03-repo-search-nl` | 8,028 ms deadline / 28,847 B | 12,455 ms / 34,610 B (completes) |
| `04-repo-search-symbol` | 8,025 ms deadline / 28,168 B | 12,647 ms / 32,010 B |
| `05-research-search` | 8,019 ms deadline / 21,237 B | 12,548 ms / 30,027 B |
| `06-security-query` | 8,042 ms / 17,153 B | 8,003 ms / 24,377 B |
| `07-security-package` | 8,391 ms / 27,080 B | 8,179 ms / 30,452 B |
| `08-knowledge-brief` | 8,009 ms **error** / 676 B | 15,010 ms ok / 3,918 B |
| `09-provider-status` | 49 ms / 61,106 B | 2 ms / **5,845 B** (44 providers) |
| `10-repo-map` | 728 ms / 20,233 B, `unknown_warning` | 929 ms / 20,229 B, `forge_tree_truncated` + `recommended_action` |
| `11-fetch-web` | error / 351 B | error / 734 B (accepted shapes named) |
| `12-fetch-repo` | 150 ms / 8,716 B, `max_lines` ignored | **error** / 724 B, `field: "max_lines"` |
| `22-alias-batch-fetch` | error / 154 B, "missing field `items`" | error / 223 B, `field: "urls"` |
| `23-alias-repo-fetch` | 162 ms / 31,443 B | 161 ms / **13,349 B** (42.4% of baseline) |
| `26-research-compare` | 8,028 ms / 29,719 B, 10 warnings | 15,010 ms / 30,177 B, 8 `{provider_id, message}` warning objects (six repeated `brave`) / 3 structured warnings |
| `27-max-results-clamp` | 4,322 ms / 10,382 B | 4,451 ms / 14,604 B (`display_title` per card) |
| `28-empty-query` | error / 99 B, doubled prefix | error / 189 B, single prefix, `repair.accepted` populated |
| `41-knowledge-nomodel` | 8,013 ms **error** / 462 B | 15,010 ms ok / 4,531 B |
| `44-fetch-site` | 145 ms **error** / 541 B | 683 ms ok / 686 B, `cross_origin_skipped: 35` |
| `50-web-brief` | 4,362 ms / 7,649 B, next actions stripped | 4,414 ms / 7,526 B, next actions executable |
| `51-repo-brief` | 8,025 ms deadline / 6,097 B | 13,543 ms / 7,766 B |
| `52-fetch-span` | 190 ms / 2,525 B | 215 ms / **2,525 B (unchanged)** |
| `53-knowledge-index` | 24 ms / 1,670 B | 8 ms / **1,670 B (unchanged)** |
| `40-bundle-handoff` | 16 ms / 10,415 B | 2 ms / **10,415 B (unchanged)** |

## Measured caveats

Three acceptance figures did not land exactly as the plan worded them. They are recorded here rather than restated as met.

**The `26-research-compare` warning bytes fell by 49.2 percent, not by half.** The baseline carried 10 `{provider_id, message}` objects in `warnings` and 1,657 bytes plus 10 structured entries and 2,846 bytes, 4,503 bytes in total. The fixed response carries 8 `{provider_id, message}` objects in `warnings` and 1,419 bytes plus 3 structured entries and 867 bytes, 2,286 bytes in total. The 49.2 percent combined figure comes from the structured view alone for the repeated `brave` warnings: it fell by 69.5 percent, from 10 entries to 3, because the six repeated `brave` occurrences collapse into one entry carrying `"count": 6`. M007 did not collapse the six byte-identical `brave` `{provider_id, message}` objects in `warnings`, which still carries them. The classification, structured deduplication, and per-provider occurrence count are delivered; the combined byte target is not.

**`44-fetch-site` succeeds but returns no URLs.** The www-to-apex redirect is no longer refused: the response is `ok` with `fetched: 1`, `origin: "https://www.rust-lang.org"`, `cross_origin_skipped: 35`, and `urls: []`. The public rust-lang.org homepage links only to other origins, so no same-origin URL survives the bound. The refusal itself is gone and the unit test in `site_map` covers the www-to-apex rule returning entries.

**The live `22-alias-batch-fetch` probe passes bare URL strings, not item objects.** The probe arguments are `{"urls": ["https://example.com", "https://www.rust-lang.org/"]}`, while the `urls` alias expects the internally tagged `BatchFetchItem` shape. The error is therefore `{code: "invalid_request", field: "urls", message: "invalid type: string ... expected internally tagged enum BatchFetchItem", repair: {accepted: [], field: "urls"}}`. The alias accepts the `urls` key — the baseline reported "missing field `items`" — and the accepted-shape list is populated on the missing-field and unknown-field paths, as `12-fetch-repo` shows. For a serde type error the accepted list is empty; the live probe does not exercise the item-object form of the alias.

## Deviations from the plan wording

- WP2 asked for the live/index trade-off to be documented "in the tool description and `docs/tool-matrix.md`". The tool description is not edited, because the advertised schemas and the `tools/list` fingerprint must stay byte-identical; the trade-off is documented in `docs/tool-matrix.md` instead.
- WP3's default move has a consequence the plan did not enumerate: the projected default no longer carries `mcp_advertisement`, `fetch_proxy`, `health`, `health_views`, `code_hosts`, `quality_metadata`, `workflow_recipes`, or `search_cache`. The compact projection already dropped those sections for an explicit `compact` request, so no new field set is introduced; the omission list in `docs/tool-matrix.md` and `architecture/mcp.md` is corrected to name `fetch_proxy` and the effect is recorded here.
- Moving the default required updating pre-existing tests that assert on diagnostic-level content. The `provider_status` payload-shape, capability, recipe, and proxy-summary tests now request the `diagnostic` detail explicitly, because the content they verify is no longer in the default projection. `fetch_proxy_route::provider_status_reports_proxy_summary_without_environment_names` keeps its security assertion — that the proxy summary never carries the credential values or their environment-variable names — and verifies it where the summary is published.

## Not delivered

- The empty `next_actions` templates observed in the same trial are M005's finding, not M007's, and are not touched.
- A per-call `timeout_ms` argument for the search tools is a contract change and was left out of this milestone by the plan.
- The `repair.accepted` list is populated on the missing-field, unknown-field, and semantic-validation paths. A serde type error inside a valid field carries no accepted list, because the error names the expected type instead of the accepted shapes.

## Status rule

M007 closes by recording the commit SHA here and flipping the plan, addendum, and registry to `closed` in the same change. Predecessor closure records are not modified. M005 remains `ready` and unstarted, so the corrective addendum stays `active`.
