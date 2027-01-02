# M005 Cycle 5 Cross-Subsystem Defect Correctives — Closure Evidence

Status: closed

Source plan: `plans/implementation/bug-hunt/005-cycle-5-cross-subsystem-defect-correctives.md`

Roadmap: `plans/subsystems/repository-bug-hunt-roadmap.md`, row M005

Implementation: M005 commit `c83ae224181a815710aa455a1891a9ce3da03f9d` (C5-F1–C5-F38 and documentation/inventory sync) on `release/v0.4.5` above `d5b6b2a8ad6404efdf6c27f328850ff4084d32cf` (planning baseline `d5b6b2a8ad6404efdf6c27f328850ff4084d32cf`, `eggsearch 0.4.5`). The closing tree is `c83ae224181a815710aa455a1891a9ce3da03f9d`.

Decision authority: ADR-0002 (eggfetch transport ownership), ADR-0004 (typed dependency evidence semantics), ADR-0006 (deterministic retrieval/identity and ordering), ADR-0014 (browser artifact/render bounds), ADR-0018 (challenge pass-cookie reuse bounds), ADR-0022 (nine-tool MCP surface and response contract), and ADR-0030 (browser backend/resource posture) are untouched. No advertised tool name, tool description, response schema, provider inventory/routing policy, fetch safety bound, or deterministic ID semantics changed; the only response-value change is `cache_status: not_cacheable` for challenge and consent-gate responses, using the existing `CacheStatus` vocabulary.

## Defect inventory and corrections

Cycle-5 interrogation confirmed 38 defects (C5-F1–C5-F38). Every finding has a fix and regression test.

| Finding | Change | Regression coverage |
|---|---|---|
| C5-F1 | `src/meta/knowledge_delta/discovery.rs`: generic token table restored to sorted order so binary search finds `changelog`. | `generic_table_is_sorted_and_matches_changelog` in `src/meta/knowledge_delta/discovery.rs` |
| C5-F2 | `src/meta/version_compare.rs`: hyphenated numeric prereleases keep their number and rank numerically below named tags. | `hyphenated_numeric_prerelease_orders_numerically_below_named_tags` in `src/meta/version_compare.rs` |
| C5-F3 | `src/meta/version_compare.rs`: range conjunction rejects empty clause sets and applies false > unknown > true independent of order. | `range_conjunction_is_order_independent_and_rejects_empty_clauses` in `src/meta/version_compare.rs` |
| C5-F4 | `src/meta/advisory_range.rs`: clause aggregation uses the same order-independent semantics, so unknown before false stays not affected. | `unknown_clause_before_definitive_false_stays_not_affected` in `src/meta/advisory_range.rs` |
| C5-F5 | `src/meta/dependency_parse/python.rs`: requirements continuation tracks its start line, flushes at EOF, and finalizes on comments or blank lines. | `continuation_reports_start_line_and_flushes_at_eof`, `blank_and_comment_lines_flush_pending_continuation` in `src/meta/dependency_parse/python.rs` |
| C5-F6 | `src/meta/dependency_parse/mod.rs`: out-of-range source lines clear to `None` instead of clamping to the last line. | `out_of_range_source_lines_are_cleared_not_clamped` in `src/meta/dependency_parse/mod.rs` |
| C5-F7 | `src/meta/forge_adapter/gitea.rs`, `gitlab.rs`, `mod.rs`: complete listings at the entry limit do not warn, and the budget warning is emitted once. | `forge_tree_gitea_complete_listing_at_entry_limit_does_not_warn`, `forge_tree_gitlab_complete_listing_at_entry_limit_does_not_warn`, `forge_tree_budget_warning_is_emitted_once` in `tests/forge_adapter.rs` |
| C5-F8 | `src/meta/forge_adapter/mod.rs`: tree responses derive sorted root entries and deterministic summaries. | `build_response_derives_sorted_root_entries_and_deterministic_summaries` in `tests/forge_adapter.rs` |
| C5-F9 | `src/meta/forge_adapter/budget.rs`: error body previews and stream failure markers stay within the byte budget. | `test_error_body_preview_tiny_budget_is_bounded` in `tests/forge_adapter.rs`; `stream_failure_marker_is_bounded_by_cap` in `src/meta/forge_adapter/budget.rs` |
| C5-F10 | `src/meta/forge_adapter/policy.rs`: IPv4-mapped unspecified and IPv6 site-local addresses classify correctly. | `test_ipv6_mapped_unspecified_and_site_local_classification` in `tests/forge_adapter.rs` |
| C5-F11 | `src/meta/engines/gitlab_code.rs`: blob URL is derived from base/project/ref/path when the payload omits `url`, and non-HTTP URLs fall back. | `test_convert_builds_url_when_missing`, `test_convert_falls_back_when_non_http_url` in `src/meta/engines/gitlab_code.rs`; `gitlab_code_derives_blob_url_when_payload_omits_url` in `tests/engine_api_conformance.rs` |
| C5-F12 | `src/meta/engines/brave_api.rs`: structured `page_age` is preferred, with human-readable `age` only as parseable fallback. | `test_convert_prefers_page_age_over_age`, `test_convert_falls_back_to_age_when_page_age_unparseable` in `src/meta/engines/brave_api.rs` |
| C5-F13 | `src/core/package.rs`: Go proxy paths use Go `!lower` escaping while preserving segment traversal protection. | `go_registry_api_url_escapes_uppercase_and_special_characters` in `src/core/package.rs` |
| C5-F14 | `src/meta/engines/duckduckgo.rs`: body reading routes through `read_search_body`, preserving rate-limit and challenge classification. | `test_search_classifies_rate_limit_with_retry_after`, `test_search_classifies_challenge_page_as_blocked` in `src/meta/engines/duckduckgo.rs` |
| C5-F15 | `src/meta/engines/openalex.rs`, `semantic_scholar.rs`: request limits clamp to provider maxima while output limits are preserved. | `test_search_clamps_per_page_to_api_maximum` in `src/meta/engines/openalex.rs`; `test_search_clamps_limit_to_api_maximum` in `src/meta/engines/semantic_scholar.rs` |
| C5-F16 | `src/meta/suggested_fetches.rs`: manifest lookup maps path extensions to ecosystems and complementary suggestions match them. | `find_manifest_maps_extension_to_ecosystem`, `complementary_suggestions_match_manifest_to_ecosystem` in `src/meta/suggested_fetches.rs` |
| C5-F17 | `src/meta/adapter/repo.rs`, `execution.rs`, `src/meta/engines/mod.rs`, `request.rs`, `gitea_code.rs`, `gitea_issues.rs`: per-engine repo-scope qualification and Gitea scoped filtering, with dispatch gating fallback per engine. | `repo_scope_qualifies_query_without_duplicates` in `src/meta/engines/request.rs`; `test_search_scoped_filters_results_to_repository` in `src/meta/engines/gitea_code.rs`; `test_search_scoped_filters_issues_to_repository`, `test_scope_filter_resolves_relative_item_urls` in `src/meta/engines/gitea_issues.rs`; `dispatch_qualifies_non_native_engines_without_rewriting_native_queries` in `src/meta/adapter/execution.rs`; `github_and_gitea_adapters_apply_repo_scope_natively` in `tests/engine_api_conformance.rs` |
| C5-F18 | `src/meta/challenge/anubis.rs`: pass cookies are accepted only on success/redirect; error-status responses return `Refused`. | `pass_response_with_cookie_on_error_status_is_refused` in `src/meta/challenge/anubis_tests.rs` |
| C5-F19 | `src/fetch/browser/navigate.rs`: `final_url` is re-read and revalidated after challenge verification. | `refreshed_final_url_is_revalidated_after_verification` in `src/fetch/browser/navigate.rs` |
| C5-F20 | `src/fetch/client.rs`, `src/mcp/tools/web_fetch.rs`, `web_fetch_options.rs`: route selection, fingerprint, and response route derive from the effective code-host URL. | `code_host_rewrite_selects_route_from_the_effective_url` in `src/fetch/client_tests.rs`; `effective_url_applies_code_host_rewrite_before_proxy_selection` in `src/mcp/tools/web_fetch_options.rs` |
| C5-F21 | `src/fetch/browser/navigate.rs`: browser responses leave `accept_policy: None` so cache lookups use the requested policy. | `browser_response_preserves_cache_identity_and_headers` in `src/fetch/browser/navigate.rs` |
| C5-F22 | `src/fetch/browser/navigate.rs`: main-document CDP headers supply cache-relevant `response_headers` for freshness and validators. | `cache_headers_keep_only_cache_relevant_entries`, `browser_response_frames_untrusted_fields_when_enabled` in `src/fetch/browser/navigate.rs` |
| C5-F23 | `src/mcp/tools/web_fetch.rs`, `web_fetch_options.rs`: `manual_interaction_required`, challenge warnings, and consent-gate interstitials report `not_cacheable` and skip insertion; empty-shell documents stay cacheable. | `web_fetch_does_not_cache_challenge_pages`, `web_fetch_does_not_cache_a_consent_gate` in `tests/web_fetch_integration.rs`; `challenge_pages_and_consent_gates_are_not_cacheable_but_empty_shells_are` in `src/mcp/tools/web_fetch_options.rs` |
| C5-F24 | `src/fetch/snapshot/store.rs`: removed-content probes cover `pdf_text` and `document` representations. | `observe_removed_probes_pdf_and_document_representations` in `src/fetch/snapshot/store.rs` |
| C5-F25 | `src/fetch/snapshot/store.rs`: small limits reserve schema/index overhead and near-cap inserts prune before putting. | `tiny_byte_limit_reserves_schema_overhead_pages`, `near_cap_insert_prunes_before_put_without_warnings` in `src/fetch/snapshot/store.rs` |
| C5-F26 | `src/fetch/cache.rs`: `s-maxage` is stored separately and applies only to shared scopes; profile entries use `max-age`/`expires`. | `freshness_from_headers_prefers_s_maxage_for_shared_scope`, `s_maxage_does_not_apply_to_private_profile_scope`, `private_s_maxage_only_can_use_expires_for_profile_scope`, `apply_304_headers_refreshes_age_and_s_maxage` in `src/fetch/cache/tests.rs` |
| C5-F27 | `src/fetch/cache.rs`: `Age` and `Date` reduce remaining freshness, stale-at-zero ages report stale immediately, and 304 merges refresh age. | `age_header_reduces_remaining_freshness`, `age_header_at_or_past_max_age_is_stale_immediately`, `date_header_apparent_age_reduces_freshness`, `apply_304_headers_refreshes_age_and_s_maxage` in `src/fetch/cache/tests.rs` |
| C5-F28 | `src/fetch/browser/navigate.rs`: interceptor/collector setup failures map to typed navigation errors and preserve the configured heap bound. | `setup_failures_are_typed_navigation_errors`, `iframe_document_responses_do_not_replace_the_main_response` in `src/fetch/browser/navigate.rs` |
| C5-F29 | `src/fetch/browser/lifecycle.rs`: crash handler cleanup removes only the crashed launch directory. | `crash_handler_cleanup_removes_the_crashed_launch_directory`, `crash_handler_cleanup_keeps_a_newer_launch_directory` in `src/fetch/browser/lifecycle.rs` |
| C5-F30 | `src/fetch/browser/profiles.rs`: profile metadata rejects tampered identifiers and unsafe directories. | `load_metadata_rejects_tampered_id_and_unsafe_directories` in `src/fetch/browser/profiles.rs` |
| C5-F31 | `src/fetch/pdf.rs`: outline traversal is iterative and bounded by total visited nodes. | `untitled_outline_chain_is_visited_bounded_on_a_small_stack` in `src/fetch/pdf_tests.rs` |
| C5-F32 | `src/fetch/pdf.rs`: page-label prefixes are bounded and sanitized and generated pages are capped. | `page_labels_bound_prefix_and_sanitize_controls`, `page_labels_cap_generated_pages` in `src/fetch/pdf_tests.rs` |
| C5-F33 | `src/fetch/pdf.rs`: outline titles and page-label prefixes strip control and bidi characters. | `outline_title_strips_control_and_bidi_characters` in `src/fetch/pdf_tests.rs` |
| C5-F34 | `src/fetch/render/markdown_source.rs`: block line ranges derive from parser source offsets. | `render_markdown_line_ranges_follow_source_locations` in `src/fetch/render/markdown_source.rs` |
| C5-F35 | `src/fetch/classify.rs`, `src/fetch/detect.rs`: media-type normalization handles mixed case and XHTML as HTML. | `mixed_case_and_xhtml_content_types_take_the_html_path` in `src/fetch/classify.rs` |
| C5-F36 | `src/fetch/pdf.rs`: sanitized text counts drive character budgets and page-bound truncation flags match metadata. | `pdf_character_budget_uses_sanitized_text_counts`, `pdf_sanitized_page_bound_truncation_sets_flag_and_matches_metadata` in `src/fetch/pdf_tests.rs` |
| C5-F37 | `src/fetch/render/csv.rs`, `notebook.rs`: row/cell caps and budget cuts set both truncation flags. | `csv_budget_truncation_sets_document_truncated` in `src/fetch/client_tests.rs`; `i6b_notebook_char_budget_sets_both_truncation_flags` in `tests/fetch_safety.rs` |
| C5-F38 | `src/fetch/detect.rs`: charset parameters parse case-insensitively, unquoted, normalized, and bounded. | `charset_parameter_parsing_is_case_insensitive_unquoted_and_bounded` in `src/fetch/detect.rs` |

## Deviations from planned fix directions

- C5-F17: Per-engine `applies_repo_scope()` decides whether dispatch qualifies a query or filters locally. GitHub and Gitea apply repository scope natively in their engine wrappers without changing the provider-capability contract; Gitea issue/code results are filtered locally and relative item URLs resolve scope; release lookups consume scope.
- C5-F23: The cacheability rule distinguishes interstitial kinds. `manual_interaction_required`, `FetchChallengePage`, and consent-gate interstitials report `not_cacheable` and skip cache insertion, while an empty-shell document stays cacheable and reprojects per URL to preserve the M070 empty-block contract. Unit coverage in `src/mcp/tools/web_fetch_options.rs` pins all three interstitial outcomes plus manual interaction; integration coverage adds a mock consent-gate fetch.
- C5-F28: Coverage is typed-boundary testing (`setup_failures_are_typed_navigation_errors`) plus the existing `iframe_document_responses_do_not_replace_the_main_response` case. No live Chrome CDP listener-failure test was added because keyless tests cannot construct a live Page.
- Module ceilings and cited tests: to stay under the existing 1,600-line ceiling without raising a ratchet, cache storage tests split into `src/fetch/cache/storage_tests.rs`; the four tests cited by closed M062/M070 closure records and their shared derived-entry helpers stay in `src/fetch/cache/tests.rs`. The `web_fetch` URL/challenge helpers moved to `src/mcp/tools/web_fetch_options.rs`. Comment and doc-comment trims kept the corpus at the existing ratchet ceilings.
- Verification corrections before the clean gate: repo-adapter warning exemption call-site pins in `src/core/warning/tests.rs` moved 176→177, 184→185, and 364→365 after adapter edits shifted those lines; two Clippy `field_reassign_with_default` lints were fixed with struct-literal fixtures; and the final test-inventory snapshot was re-measured after the two F23 tests were added.

## Tests and guards run

| Command | Outcome |
|---|---|
| Focused regression suites (`focused-suites-c5.log`, 20 suites excluding `mcp_tools`) | 5,749 passed, 0 failed, 1 ignored (`FOCUSED_EXIT:0`) |
| Post-review targeted runs (`mcp_tools`, `web_fetch_integration`, cache unit tests, planning consistency, static guards, comment house style) | All passed; `planning-consistency: ok`; static guards 92 passed; comment guard 5 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT:0`): 107 test result lines, 7,625 passed, 0 failed, 32 ignored; format and Clippy clean; no-default and documents feature-off parity passed; `planning-consistency: ok`, `repo-hygiene: ok`, `dependency-policy-check: ok`, catalog verification current, packaging contracts passed (`~/eggsearch-evidence/2026-12-24/m001-bughunt/gate-c5-closing.log`) |

Test-list measurements on 2027-01-01: `--all-features` 7,653 tests / 32 ignored; `--features mock` 7,599 tests / 6 ignored (`~/eggsearch-evidence/2026-12-24/m001-bughunt/list-all-features.log`, `list-all-features-ignored.log`, `list-mock.log`, `list-mock-ignored.log`). `architecture/test-inventory.md` records these totals.

## Migration, security, and documentation

- Migration: none; no persisted data format, derived-cache renderer version, CLI argument, request schema, response schema, provider inventory, or MCP surface changed.
- Security: challenge and consent-gate responses are no longer cached as documents; browser responses keep cache identity and captured cache headers; snapshot stores reserve schema overhead and prune before putting; crash cleanup removes only the crashed launch directory; profile metadata validates ids; PDF extraction bounds outline traversal and page labels and sanitizes strings before accounting; Markdown line ranges follow source offsets; CSV and notebook truncation flags agree; charset parameters parse safely; and no new dependency, no production `reqwest`, and no live-network test requirement were introduced.
- Documentation: `architecture/engines.md`, `architecture/fetch.md`, `docs/config.md`, `architecture/test-inventory.md`, and `CHANGELOG.md` were updated; the cycle-5 bullets live under Unreleased `### Fixed`.

## Known limitations

- No live-network qualification was required for M005; all tests run keyless and offline.
- C5-F17 Gitea repository-scope filtering is verified by unit and conformance fixtures rather than live Gitea host calls; the provider-capability matrix remains unchanged.
- C5-F28 covers the typed navigation-error boundary and main-frame capture behavior without a live browser listener-failure test.
- C5-F11 and C5-F12 wire-shape corrections are pinned by conformance and unit fixtures; C5-F13 Go path escaping is pinned by unit tests after a read-only proxy probe, not by a live module fetch.
- C5-F23 excludes challenge and consent-gate responses from new cache insertion; any pre-existing cache entry written before the fix is served until it expires or is evicted.

## Record reconciliation

M005 is corrective to closed subsystem workstreams without reopening them. The repository bug-hunt workstream remains active for further cycles; only M005 is closed here. Plan, roadmap, registry, and this closure record flip together in the closure change set, and the registry follow-up records the closure commit SHA. `bugs.md` is deleted and absent from the tree.

## Recommendation

Close M005. All C5-F1–C5-F38 defects have fixes and regression coverage, the focused and targeted suites and canonical gate pass, the test inventory matches the re-measured totals, and the closing commit is ready to push to `release/v0.4.5`.
