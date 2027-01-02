# M004 Cycle 4 Cross-Subsystem Defect Correctives — Closure Evidence

Status: closed

Source plan: `plans/implementation/bug-hunt/004-cycle-4-cross-subsystem-defect-correctives.md`

Roadmap: `plans/subsystems/repository-bug-hunt-roadmap.md`, row M004

Implementation: M004 commit `ad9e7c31757778f139a4abafe1e07bccceeb5d26` (C4-F1–C4-F45 and documentation/inventory sync) on `release/v0.4.5` above `fc20ec1ac600f037bfb4c5209570dd93e825275a` (planning baseline `fc20ec1ac600f037bfb4c5209570dd93e825275a`, `eggsearch 0.4.5`). The closing tree is `ad9e7c31757778f139a4abafe1e07bccceeb5d26`.

Decision authority: ADR-0002 (eggfetch transport ownership), ADR-0004 (typed dependency evidence semantics), ADR-0006 (deterministic retrieval/identity and ordering), ADR-0014 (browser artifact/render bounds), ADR-0018 (challenge pass-cookie reuse bounds), ADR-0022 (nine-tool MCP surface and response contract), and ADR-0030 (browser backend/resource posture) are untouched. No advertised tool name, tool description, response schema, provider inventory/routing policy, fetch safety bound, or deterministic ID semantics changed; the only ranking change enforces the already-documented 30% boost cap.

## Defect inventory and corrections

Cycle-4 interrogation confirmed 45 defects (C4-F1–C4-F45). Every finding has a fix and regression test.

| Finding | Change | Regression coverage |
|---|---|---|
| C4-F1 | `src/fetch/render/streaming.rs`: `$RC` fallback detachment skips the content node just placed. | `fallback_detachment_keeps_nested_streamed_content` in `src/fetch/render/streaming.rs` |
| C4-F2 | `src/fetch/pdf_stream.rs`: predictor row width uses ceiling division of `columns * colors * max(1, bits)` by 8. | `four_bit_predictor_row_uses_ceil_width`, `twelve_bit_predictor_row_uses_ceil_width` in `src/fetch/pdf_stream.rs` |
| C4-F3 | `src/fetch/pdf.rs`: total-character cutoff sanitizes bounded partial text, emits the `Page N` outline entry and page metadata, and updates running totals. | `pdf_total_char_cutoff_sanitizes_and_records_partial_page` in `src/fetch/pdf_tests.rs` |
| C4-F4 | `src/fetch/render/markdown_source.rs`: headings preserve inline code, including code-only headings. | `render_markdown_heading_preserves_inline_code` in `src/fetch/render/markdown_source.rs` |
| C4-F5 | `src/fetch/render/blocks.rs`: table cells receive Markdown mode and base URL so links and inline code render correctly. | `render_blocks_table_cells_honor_markdown_and_base_url` in `src/fetch/render/blocks.rs` |
| C4-F6 | `src/fetch/pdf.rs`: page labels use fresh per-dictionary defaults and omit the numeric suffix when `/S` is absent. | `page_labels_reset_defaults_per_label_dictionary` in `src/fetch/pdf_tests.rs` |
| C4-F7 | `src/fetch/extract.rs`: link truncation is set only when an otherwise-admissible link exceeds the cap. | `rejected_after_cap_links_do_not_report_truncation`, `admissible_after_cap_link_reports_truncation` in `src/fetch/extract.rs` |
| C4-F8 | `src/fetch/span.rs`: YAML expansion finds the nearest preceding lower-indent ancestor key. | `yaml_top_level_key_after_nested_sibling_starts_at_itself` in `src/fetch/span_selection_tests.rs` |
| C4-F9 | `src/fetch/span.rs`: Markdown body expansion finds the enclosing ATX heading and ignores `#` lines inside fenced code. | `markdown_heading_inside_fence_is_ignored` and existing Markdown heading tests in `src/fetch/span_selection_tests.rs` |
| C4-F10 | `src/fetch/pdf.rs`: outline truncation warns only on an actual omission (201st entry or depth cut). | `outline_truncation_reports_only_actual_omission` in `src/fetch/pdf_tests.rs` |
| C4-F11 | `src/fetch/render/blocks.rs`: nested HTML tables render only rows owned by the current table. | `render_blocks_nested_table_rows_are_not_duplicated` in `src/fetch/render/blocks.rs` |
| C4-F12 | `src/fetch/browser/lifecycle.rs`: planned `Idle`/`SessionCap` teardown resets planned restart state while preserving failed-launch retry limits. | `planned_teardown_restores_the_launch_budget` in `src/fetch/browser/lifecycle.rs` |
| C4-F13 | `src/challenge_replay/mod.rs`, `altcha.rs`, `src/fetch/client.rs`: solved and cached replay requests are bounded by the remaining call deadline, issue no request after expiry, and preserve the original response. | `expired_deadline_issues_no_replay_request`, `replay_is_bounded_by_the_remaining_deadline` in `src/challenge_replay/mod.rs` |
| C4-F14 | `src/challenge_replay/mod.rs`: challenge detection derives readable text from extracted/raw content before applying the 200-character floor. | `response_challenge_applies_the_readable_text_floor`, `cached_replay_keeps_solved_document_with_markup_markers` in `src/challenge_replay/mod.rs` |
| C4-F15 | `src/fetch/browser/navigate.rs`: interceptor validates DNS per request with no hostname-decision cache. | `interceptor_revalidates_every_request_for_the_same_host` in `src/fetch/browser/navigate.rs` |
| C4-F16 | `src/fetch/origin.rs`: timeout errors classify as retryable so retries and circuit accounting apply. | `timeout_text_opens_the_circuit` in `src/fetch/origin.rs`; `web_fetch_timeouts_retry_and_open_the_origin_circuit` in `tests/web_fetch_integration.rs` |
| C4-F17 | `src/fetch/client.rs`: conditional revalidation uses the representation-aware body cap. | `fetch_conditional_uses_pdf_body_cap` in `src/fetch/client_conditional_tests.rs` |
| C4-F18 | `src/fetch/browser/navigate.rs`: only main-frame `Document` events set status/content-type. | `iframe_document_responses_do_not_replace_the_main_response` in `src/fetch/browser/navigate.rs` |
| C4-F19 | `src/fetch/client.rs`, `src/fetch/cache.rs`: repeated `Cache-Control`/`Vary` header lines comma-join before policy parsing. | `collect_cache_headers_joins_repeated_list_headers` in `src/fetch/client_conditional_tests.rs`; `freshness_from_headers_joins_duplicate_cache_control_and_vary_lines` in `src/fetch/cache/tests.rs` |
| C4-F20 | `src/fetch/cache.rs`, `src/mcp/tools/web_fetch.rs`: redirected raw-cache entries resolve by requested key while retaining final URL and redirect metadata. | `redirected_raw_entry_is_returned_by_the_requested_key` in `src/fetch/cache/tests.rs`; `web_fetch_redirected_response_is_served_from_cache_with_redirect_metadata` in `tests/web_fetch_integration.rs` |
| C4-F21 | `src/fetch/client.rs`, `src/mcp/tools/web_fetch.rs`: conditional revalidation holds per-hop origin permits and records circuit success/failure. | `fetch_conditional_waits_for_the_origin_permit`, `fetch_conditional_records_failure_and_opens_the_circuit` in `src/fetch/client_conditional_tests.rs` |
| C4-F22 | `src/fetch/browser/navigate.rs`: screenshot capture uses its own positive timeout after post-load waits. | `screenshot_capture_keeps_a_positive_budget_after_post_load_waits` in `src/fetch/browser/navigate.rs` |
| C4-F23 | `src/mcp/tools/web_fetch.rs`, `batch_fetch.rs`, `batch_fetch_item.rs`: non-addressed longer `timeout_ms` overrides widen the client while addressed reads stay capped at `min(caller, config)`. | `web_fetch_longer_timeout_override_widens_the_client`, `web_fetch_addressed_longer_timeout_override_stays_capped`, `batch_fetch_longer_timeout_override_widens_web_items` in `tests/web_fetch_integration.rs` |
| C4-F24 | `src/mcp/tools/batch_fetch_item.rs`, `repo_fetch.rs`: batch repo items reuse the prepared fetch client and effective addressed cap; standalone repo_fetch keeps per-call behavior. | `repo_fetch_reuses_prepared_batch_client_and_widens_standalone` in `src/mcp/tools/tests.rs`; `batch_repo_items_use_the_prepared_client_and_addressed_timeout_cap` in `tests/repo_workflow.rs` |
| C4-F25 | `src/commands/browser_profiles.rs`: `browser-profiles inspect` resolves configured browser slots. | `inspect_browser_major_honours_the_configured_headed_executable` in `src/commands/browser_profiles.rs` |
| C4-F26 | `src/startup.rs`: croncheck post-lock recheck accepts only `Healthy` as ready, `Refused` as spawnable, and errors on ambiguous states. | `croncheck_post_lock_recheck_classifies_only_healthy_and_refused_as_actionable` in `src/startup/tests.rs` |
| C4-F27 | `src/core/identity/canonicalize.rs`: authority splits at the earliest `/`, `?`, or `#`, preserving query case, dropping fragments, and emitting the canonical root slash. | `canonicalize_url_splits_authority_before_query_and_fragment` in `src/core/identity.rs` |
| C4-F28 | `src/core/evidence_postprocess.rs`, `src/core/conflict.rs`: conflicts deduplicate by ID before truncation. | `structured_conflicts_deduplicate_repository_mutable_vs_pinned` in `tests/conflict_source_attribution.rs` |
| C4-F29 | `src/core/knowledge_delta.rs`: cutoff resolution applies caller > operator > provider_official > models_dev > openrouter across all candidates. | `operator_override_precedes_a_raw_alias_table_match`, `operator_override_precedes_a_raw_catalog_facts_match` in `tests/knowledge_delta_catalog.rs` |
| C4-F30 | `src/core/repo_map.rs`: path-independent important files classify by lower basename while path-specific checks stay intact. | `classify_important_file_matches_path_independent_names_in_nested_directories` in `src/core/repo_map.rs` |
| C4-F31 | `src/core/repo_fetch.rs`: forge URL builders percent-encode owner/repo/ref/path segments while preserving separators. | `github_urls_percent_encode_reserved_characters`, `forge_url_builders_encode_segments_and_preserve_slashes` in `src/core/repo_fetch.rs`; `reserved_characters_are_percent_encoded` in `tests/property_forge_url.rs` |
| C4-F32 | `src/core/config.rs`: default, explicit, and profile provider resolution apply the SearXNG availability gate. | `resolve_providers_rejects_enabled_but_unavailable_searxng`, `resolve_providers_filters_unavailable_searxng_from_defaults`, `resolve_profile_providers_degrades_when_searxng_is_unavailable` in `src/core/config/tests.rs` |
| C4-F33 | `src/meta/engines/github_releases.rs`: releases decode a top-level array; conformance fixture updated. | `test_empty_release_array_returns_empty_results` in `src/meta/engines/github_releases.rs`; `tests/engine_api_conformance.rs` GitHub Releases fixture |
| C4-F34 | `src/meta/engines/sourcegraph.rs`: SSE `/.api/search/stream?q=...&v=V3` with `Accept: text/event-stream`, `event: matches` mapping, endpoint normalization, and strict SSE payload rejection. | `stream_endpoint_normalizes_base_url_variants`, `parse_sse_collects_matches_and_ignores_other_events`, `parse_sse_accepts_explicit_empty_matches_event`, `parse_sse_rejects_non_sse_body`, `parse_sse_rejects_malformed_matches_payload`, `search_uses_sse_stream_endpoint_and_decodes_matches` in `src/meta/engines/sourcegraph.rs` |
| C4-F35 | `src/meta/engines/gitea_code.rs`, `gitea_issues.rs`: endpoints and decoders use `/api/v1/search/code` (`items`) and `/api/v1/repos/issues/search` (top-level issue array with `html_url`, object labels, optional `pull_request`); conformance fixtures updated. | `test_convert_prefers_html_url_and_accepts_legacy_url` in `src/meta/engines/gitea_code.rs`; `test_convert_marks_pull_request_from_pull_request_field`, `test_convert_derives_owner_repo_from_html_url_when_repository_missing` in `src/meta/engines/gitea_issues.rs`; `tests/engine_api_conformance.rs` Gitea fixtures |
| C4-F36 | `src/meta/adapter/mod.rs`, `execution.rs`, `research.rs`, `repo.rs`, `security.rs`, `src/meta/dispatch/types.rs`, `execution.rs`, `src/meta/security_search.rs`: `PlannedSubquery`/`DispatchJob` carry intent and freshness into `EngineSearchRequest` for research, repo, and security lanes. | `dispatch_preserves_subquery_intent_and_freshness` in `src/meta/dispatch/execution.rs`; `research_dispatch_preserves_subquery_intent_and_freshness` in `src/meta/adapter/research.rs`; `repo_dispatch_preserves_request_freshness` in `src/meta/adapter/repo.rs`; `security_web_dispatch_preserves_security_intent_and_freshness` in `src/meta/security_search_tests.rs` |
| C4-F37 | `src/meta/engines/nvd.rs`: CPE ranges model and format all four bounds (`versionStartIncluding`, `versionStartExcluding`, `versionEndIncluding`, `versionEndExcluding`). | `test_build_version_range_exclusive_start_and_inclusive_end`, `test_build_version_range_inclusive_end_only`, `test_convert_cve_preserves_inclusive_upper_bound_for_applicability` in `src/meta/engines/nvd.rs` |
| C4-F38 | `src/meta/security_search.rs`, `src/meta/engines/kev.rs`: KEV lookups use the remaining request deadline via typed `KevLookupError`/`lookup_with_timeout`; deadline-cut attempts record `InterruptedByDeadline` with `error_class: deadline`; warm cache answers zero-budget lookups. | `lookup_with_timeout_bounds_a_delayed_catalog_fetch`, `warm_cache_answers_lookup_with_zero_budget` in `src/meta/engines/kev.rs`; `kev_lookup_is_bounded_by_security_request_deadline` in `src/meta/security_search_tests.rs` |
| C4-F39 | `src/meta/adapter/repo.rs`, `advisory.rs`: repo security-context advisory lookup uses the effective request timeout. | `security_context_advisory_lookup_honors_request_timeout` in `src/meta/adapter/repo.rs` |
| C4-F40 | `src/meta/adapter/repo.rs`, `advisory.rs`: repo security-context advisory lookup is scoped to `req.providers` (empty means all enabled). | `security_context_advisory_lookup_scopes_to_requested_providers` in `src/meta/adapter/repo.rs` |
| C4-F41 | `src/meta/security_search.rs`: one request deadline bounds web dispatch, native advisory lookups, and KEV enrichment. | `native_advisory_phase_shares_the_web_request_deadline` in `src/meta/security_search_tests.rs` |
| C4-F42 | `src/meta/repo_planner.rs`, `src/meta/adapter/repo.rs`: the issues lane builds when either `include_issues_enabled()` or `include_pull_requests_enabled()` is set, groups filter independently, and the missing-native-provider warning follows either flag. | `issue_and_pull_request_groups_are_filtered_independently` in `src/meta/adapter/repo.rs`; `pull_request_flag_alone_builds_issues_lane` in `src/meta/repo_planner.rs` |
| C4-F43 | `src/meta/adapter/normalization.rs`, `src/meta/repo_grouping.rs`: `MAX_RERANK_BOOST_RATIO = 0.30` clamps each card's summed boost in intent and repo/error reranking. | `security_intent_with_freshness_boost_is_capped_at_thirty_percent` in `src/meta/adapter/tests.rs`; `rerank_all_signals_boost_is_capped_at_thirty_percent`, `error_rerank_boost_is_capped_at_thirty_percent` in `src/meta/repo_grouping.rs` |
| C4-F44 | `src/meta/package_resolver.rs`: PyPI ReadTheDocs fallback emits `https://{slug}.readthedocs.io/en/stable/` with underscores normalized to hyphens. | `parse_pypi_response_readthedocs_fallback_without_documentation_url` in `src/meta/package_resolver.rs` |
| C4-F45 | `src/meta/engines/github_issues.rs`: PR detection requires the API `pull_request` object or a real `/{owner}/{repo}/pull/{number}` path segment. | `test_convert_is_pull_request_true_for_pull_number_path`, `test_convert_issue_in_repository_named_pull_is_not_a_pull_request`, `test_is_pull_request_url_requires_pull_number_segment` in `src/meta/engines/github_issues.rs` |

## Deviations from planned fix directions

- C4-F17: The conditional-revalidation PDF cap supersedes the prior deviation recorded in `plans/closure/pdf-ingestion-fidelity/001-status.md` ("`fetch_conditional` keeps `max_bytes`"); that closed record is not amended.
- C4-F34: Sourcegraph endpoint normalization accepts the configured origin, `/.api`, `/.api/search`, and `/.api/search/stream`; the SSE parser rejects non-SSE bodies and malformed `matches` payloads instead of returning empty results.
- C4-F38: KEV bounding uses a typed `KevLookupError` (`Deadline` vs `Failed`) and `lookup_with_timeout`; a deadline-cut lookup records `InterruptedByDeadline` with `error_class: deadline`, and a warm cache answers a zero-budget lookup.
- C4-F39/C4-F40: `query_advisories_by_package_for(allowed_provider_ids, ..., timeout)` was added for the scoped/timeout-bounded repo path; the existing `query_advisories_by_package` delegates with an empty provider list and the global timeout.
- C4-F42: The issues lane is built when either issue or pull-request flag is enabled; the missing-native-provider warning is gated on either flag, and `Issues`/`PullRequests` groups are retained independently.
- C4-F43: The existing `error_reranking_boosts_exact_phrase_match` test now locates the phrase card by title and asserts the match reason and a score above its base, because both fixture cards legitimately reach the 30% cap and the capped boost no longer guarantees index 0.
- Module ceilings: to satisfy the existing module-size ratchets without raising any ceiling, inline/oversized test blocks moved to sibling test-only files `src/fetch/pdf_tests.rs`, `src/fetch/span_expansion_tests.rs`, `src/fetch/span_selection_tests.rs`, and `src/fetch/client_conditional_tests.rs`, with notes updated in `architecture/maintenance.md`.
- Verification corrections before the clean gate: two Clippy lints were fixed (`canonicalize.rs` uses `.find(['/', '?', '#'])` and the `challenge_replay` test helper uses a struct literal); repo-adapter warning exemption call-site pins in `src/core/warning/tests.rs` were updated (174→176, 182→184, 355→364) after the adapter edits shifted those lines; and the Sourcegraph test literal `"impl Foo {"` was balanced to `"impl Foo {}"` so the style guard's test-module brace scan no longer leaked test code into production metrics.

## Tests and guards run

| Command | Outcome |
|---|---|
| Focused regression suites (`focused-suites-c4.log`, `cargo test --locked --all-features --lib` plus touched integration and guard suites) | 13 test result lines, 5,183 passed, 0 failed, 1 ignored (`FOCUSED_EXIT:0`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT:0`): 107 test result lines, 7,560 passed, 0 failed, 32 ignored; format and Clippy clean; no-default and documents feature-off parity passed; `planning-consistency: ok`, `repo-hygiene: ok`, `dependency-policy-check: ok`, catalog verification current, packaging contracts passed (`~/eggsearch-evidence/2026-12-24/m001-bughunt/gate-c4-impl-fix.log`) |

Test-list measurements on 2026-12-31: `--all-features` 7,588 tests / 32 ignored; `--features mock` 7,534 tests / 6 ignored (`~/eggsearch-evidence/2026-12-24/m001-bughunt/list-all-features.log`, `list-all-features-ignored.log`, `list-mock.log`, `list-mock-ignored.log`). `architecture/test-inventory.md` records these totals.

## Migration, security, and documentation

- Migration: none; no persisted data, CLI argument, request schema, response schema, provider inventory, or MCP surface changed.
- Security: PDF total-character cutoffs now sanitize partial text; conditional revalidation holds per-hop origin permits and records circuits; browser requests revalidate DNS per request; challenge/cached replay and KEV/native phases share the remaining deadline; repo advisory lookups are provider-scoped; repeated cache headers preserve `no-store`; canonical URL authority splitting preserves query case; and forge URL segments are percent-encoded. No new dependencies, no production `reqwest`, and no live-network test requirement.
- Documentation: `architecture/engines.md`, `architecture/fetch.md`, `architecture/meta.md`, `architecture/startup.md`, `architecture/maintenance.md`, `architecture/test-inventory.md`, and `CHANGELOG.md` were updated; the five cycle-4 bullets live under Unreleased `### Fixed`.

## Known limitations

- No live-network qualification was required for M004; all tests run keyless and offline.
- Sourcegraph SSE behavior is pinned by fixture and unit tests rather than a live streaming endpoint; the parser accepts the documented event stream and rejects non-SSE/malformed payloads.
- GitHub/Gitea wire-format fixes are verified against updated conformance and unit fixtures, not live host calls.
- The C4-F43 ranking cap test asserts the phrase card keeps its exact-phrase reason and receives a capped boost rather than a fixed rank, because both fixture cards hit the documented ceiling.

## Record reconciliation

M004 is corrective to closed subsystem workstreams without reopening them. The repository bug-hunt workstream remains active for further cycles; only M004 is closed here. Plan, roadmap, registry, and this closure record flip together in the closure change set, and the registry follow-up records the closure commit SHA. `bugs.md` is deleted and absent from the tree.

## Recommendation

Close M004. All C4-F1–C4-F45 defects have fixes and regression coverage, the focused suites and canonical gate pass, the test inventory matches the re-measured totals, and the closing commit is ready to push to `release/v0.4.5`.
