# M003 Cycle 3 Cross-Subsystem Defect Correctives — Closure Evidence

Status: closed

Source plan: `plans/implementation/bug-hunt/003-cycle-3-cross-subsystem-defect-correctives.md`

Roadmap: `plans/subsystems/repository-bug-hunt-roadmap.md`, row M003

Implementation: M003 commits `340341b56d54d640de9c4afb57665910ec5aba26` (C3-F1–C3-F38 and documentation/inventory sync) and `402394ed5a584ac589a47a865be32f41071e2540` (style-ratchet refactors in `repo_query`, `limits`, `pdf_stream`, `span`, and `suggested_fetches`) on `release/v0.4.5` above `2dbd9282768402d086020eb16b1da34dfb2ad7af` (planning baseline `2dbd9282768402d086020eb16b1da34dfb2ad7af`, `eggsearch 0.4.5`). The closing tree is `402394ed5a584ac589a47a865be32f41071e2540`.

Decision authority: ADR-0002 (eggfetch transport ownership), ADR-0004 (typed dependency evidence semantics), ADR-0006 (deterministic retrieval/identity and ordering), ADR-0014 (browser artifact/render bounds), ADR-0018 (challenge pass-cookie reuse bounds), ADR-0022 (nine-tool MCP surface and response contract), and ADR-0030 (browser backend/resource posture) are untouched. No advertised tool name, tool description, response schema, provider inventory/routing/ranking policy, fetch safety bound, or deterministic ID semantics changed.

## Defect inventory and corrections

Cycle-3 interrogation confirmed 38 defects (C3-F1–C3-F38). Every finding has a fix and regression test.

| Finding | Change | Regression coverage |
|---|---|---|
| C3-F1 | `src/fetch/pdf_stream.rs`: `next_stream_keyword` skips `%` comments, literal strings, and hex strings so a commented `stream` keyword cannot be mistaken for a stream header. | `tests/adversarial_corpus.rs::pdf_stream_keyword_inside_comment_does_not_bypass_budget` |
| C3-F2 | `src/fetch/render/markdown_source.rs`: `HtmlBlock` events render as raw-text blocks and inline HTML text stays in the inline output. | `render_markdown_html_block_is_preserved` in `src/fetch/render/markdown_source.rs` |
| C3-F3 | `src/fetch/render/blocks.rs`: list-item inline collection stops at nested lists (`collect_list_item_text`), so nested lists render once as their own items. | `render_blocks_nested_list_keeps_each_item_text_once` in `src/fetch/render/blocks.rs` |
| C3-F4 | `src/fetch/render/markdown_source.rs`: pending list-item text flushes around block-level events (`flush_pending_item_text`) so block children and item text keep source order. | `render_markdown_block_children_inside_list_item_keep_source_order` in `src/fetch/render/markdown_source.rs` |
| C3-F5 | `src/fetch/render/notebook.rs`: cell `source` accepts both a JSON string and a string array. | `tests/fetch_safety.rs::i1b_notebook_accepts_string_source` |
| C3-F6 | `src/fetch/span.rs`: explicit-range expansion unions expanded bounds with the requested range, and Python indentation expansion finds a lower-indent `def`/`async def`/`class` header (`is_python_block_header`), decorators/comments, and stops at same-indent lines. | `explicit_python_range_expands_to_enclosing_block` in `src/fetch/span.rs` (with existing `explicit_range_with_expansion` and `explicit_range_expansion_handles_extreme_line_numbers`) |
| C3-F7 | `src/fetch/detect.rs` and `src/fetch/documents/extract.rs`: `application/tsv` is recognized as tab-delimited in both TSV helpers. | `application_tsv_is_recognized_as_tab_separated_csv` in `src/fetch/detect.rs`; `application_tsv_with_comma_header_uses_tab_delimiter` in `src/fetch/documents/tests.rs` |
| C3-F8 | `src/fetch/render/blocks.rs`: inline collection inserts boundary whitespace at `<br>` and block-level boundaries. | `render_blocks_preserves_br_and_blockquote_paragraph_boundaries` in `src/fetch/render/blocks.rs` |
| C3-F9 | `src/challenge_replay/mod.rs`: a cross-origin challenge response replays at `response.final_url` (the issuer) and stores nothing. | `tests/web_fetch_integration.rs::web_fetch_does_not_replay_cross_origin_challenge_cookie_to_redirecting_origin` |
| C3-F10 | `src/meta/challenge/altcha.rs`: validated ALTCHA challenge GET and verify POST set `RedirectPolicy::new(false, 0)`. | `verify_redirect_is_not_followed` in `src/meta/challenge/altcha.rs`; `tests/web_fetch_integration.rs::altcha_endpoint_redirect_is_not_followed` |
| C3-F11 | `src/fetch/browser/profiles.rs`: `ProfileLock` uses persistent std `File::try_lock`/`unlock`; `tests/static_guards.rs` unsafe-allow inventory drops the removed libc calls (total 9). | `profile_lock_is_exclusive_and_persists` in `src/fetch/browser/profiles.rs` |
| C3-F12 | `src/meta/challenge/altcha.rs`: challenge GET and verify POST are bounded by `SolveBudget::remaining_time()` and refuse with `BOUND_WALL_CLOCK` before an expired request. | `expired_budget_refuses_before_the_challenge_request`, `deadline_bounds_the_verify_request_after_a_slow_challenge_fetch` in `src/meta/challenge/altcha.rs` |
| C3-F13 | `src/fetch/browser/lifecycle.rs` and `src/fetch/browser/navigate.rs`: `RenderFinishGuard` drop finishes render accounting and `RenderCleanup` drop aborts interceptor/collector tasks and closes the page/disposes the browser context without releasing concurrency permits early. | `dropped_render_guard_finishes_accounting` in `src/fetch/browser/lifecycle.rs`; existing `tests/browser_transport.rs::test13_navigation_timeout_cleanup` and `test14_page_context_cleanup_after_failure` exercise page/context cleanup |
| C3-F14 | `src/fetch/limits.rs`: IPv6 `fec0::/10` site-local and `64:ff9b::/96` / `64:ff9b:1::/48` NAT64 classify as `Private` or by embedded IPv4. | `classify_ipv6_site_local_and_nat64_prefixes` in `src/fetch/limits.rs` |
| C3-F15 | `src/core/config.rs` and `src/fetch/browser/types.rs`: both validators reject zero global or per-origin browser concurrency. | `validate_rejects_zero_browser_concurrency` in `src/core/config/tests.rs`; `zero_concurrency_fails_validation` in `src/fetch/browser/types.rs` |
| C3-F16 | `src/meta/challenge/anubis.rs`: `check_projection` returns `ProjectionRefusal { message, reason }` and the solver records `AttemptsExhausted`, `WallClockExhausted`, or `MalformedParameters` instead of `UnsafeBasePrefix`. | `difficulty_six_projection_matches_the_release_measurement`, `projection_refuses_before_hashing`, `projection_breach_blocks_with_zero_requests`, `sha256_projection_refuses_an_unaffordable_bit_count` in `src/meta/challenge/anubis_tests.rs`; `projection_breach_is_blocked_without_a_submission` in `src/meta/engines/startpage_tests.rs` |
| C3-F17 | `src/mcp/tools/repo_fetch.rs`: workspace text and PDF line ranges clamp through `requested_line_range_clamped`, emit `workspace_fetch_line_range_clamped`, and set `truncated`. | `tests/research_workflow.rs::workspace_fetch_line_range_beyond_eof_marks_truncated`; `tests/local_workspace_integration.rs::local_repo_fetch_pdf_line_range_beyond_eof_marks_truncated` |
| C3-F18 | `src/startup.rs`: `croncheck` creates the cron state directory before acquiring its lock. | `startup_lock_creates_missing_state_directory_and_persists` in `src/startup/tests.rs` |
| C3-F19 | `src/startup.rs`: `StartupLock` uses a persistent advisory std file lock instead of create-new PID parsing. | `startup_lock_reports_busy_while_held_and_releases_on_drop`, `startup_lock_ignores_empty_and_stale_contents` in `src/startup/tests.rs` |
| C3-F20 | `src/startup.rs`: `stop_owned_process_if_running`/`terminate_owned_process` treat missing or stale PID records as absent and stop the owned process before editing crontab. | `stop_owned_process_if_running_treats_absent_and_stale_records_as_absent` in `src/startup/tests.rs` |
| C3-F21 | `src/mcp/tools/repo_fetch.rs` and `src/core/code_context.rs`: code context is computed from full source with the absolute target line; `extract_rust_fn` recognizes bare line-start `fn`. | `tests/research_workflow.rs::workspace_fetch_code_context_resolves_enclosing_symbol`; `find_enclosing_symbol_rust_bare_fn` in `src/core/code_context.rs`; extended `repo_fetch_code_context_present_for_rust_file` |
| C3-F22 | `src/core/provider.rs`: shared `patch_local_workspace_descriptor` sets enabled/configured/routable and clears skip fields for both CLI `providers` and MCP `provider_status`. | `patch_local_workspace_descriptor_tracks_backend_availability` in `src/core/provider.rs`; `tests/local_workspace_integration.rs::cli_providers_reports_enabled_local_workspace_as_routable` |
| C3-F23 | `src/mcp/tools/batch_fetch.rs`: batch pre-validation reports request-global item indices (`window.from + offset`). | `tests/batch_fetch_retrieval.rs::batch_validation_error_uses_request_item_index_with_offset` |
| C3-F24 | `src/core/quality.rs`: freshness metadata falls back through structured timestamps to generic `published_at`. | `freshness_uses_generic_published_at` in `src/core/quality.rs` |
| C3-F25 | `src/core/repo_map.rs`: lockfile classification matches `gemfile.lock` by basename. | `classify_important_file_gemfile_lock` in `src/core/repo_map.rs` |
| C3-F26 | `src/core/repo_query.rs`: every accepted recognized hint token is recorded and excluded from `residual_query`. | `duplicate_hints_do_not_leak_into_residual` in `src/core/repo_query.rs` |
| C3-F27 | `src/core/retrieval_status.rs` and `src/core/evidence_postprocess.rs`: `NotApplicable` roles are excluded from attempted roles and the legacy fallback marks successful dimensions explicitly `Satisfied`. | `not_applicable_roles_not_counted_as_attempted` in `src/core/retrieval_status.rs`; `fallback_summary_with_cards_is_not_absence_only` in `src/core/evidence_postprocess.rs` |
| C3-F28 | `src/core/focus.rs`: focus tokenization and phrase normalization use Unicode-aware lowercasing. | `focus_matches_non_ascii_case_insensitively` in `src/core/focus.rs` |
| C3-F29 | `src/core/source_card.rs`: `parse_result_timestamp` preserves sub-millisecond precision with `SecondsFormat::AutoSi`. | `parse_result_timestamp_preserves_submillisecond_precision` in `src/core/source_card.rs` |
| C3-F30 | `src/core/local.rs`: eligibility checks root-relative components after relativizing paths under the configured root. | `tests/inventory_freshness.rs::is_eligible_ignores_root_ancestor_components` |
| C3-F31 | `src/meta/engines/mod.rs`: `gitlab_releases` adapter computes the project path from `request.repo_scope` and calls `search_with_project`. | `tests/engine_api_conformance.rs::gitlab_adapters_apply_repo_scope_to_project_endpoints` |
| C3-F32 | `src/meta/engines/mod.rs`: `gitlab_code` and `gitlab_issues` adapters pass `request.repo_scope` to their project-scoped endpoints. | `tests/engine_api_conformance.rs::gitlab_adapters_apply_repo_scope_to_project_endpoints` |
| C3-F33 | `src/meta/evidence_bundle.rs`: `apply_fetch_caps` no longer breaks at the first over-budget item and clips every remaining item to the shared budget. | `total_chars_budget_clips_every_item_after_budget_exhaustion` in `src/meta/evidence_bundle.rs` |
| C3-F34 | `src/meta/evidence_bundle.rs`: fetch caps run before linking, and sources/source links are retained only when their fetch and source ids survive. | `fetch_cap_reconciles_retained_sources_and_links` in `src/meta/evidence_bundle.rs` |
| C3-F35 | `src/meta/adapter/web.rs`: raw-result attempts set `limit_reached_unknown` and `TruncationEvidence::LimitReachedUnknown` when a provider saturates `candidate_limit`. | `tests/web_search_integration.rs::web_search_candidate_limit_saturation_sets_limit_reached_unknown` |
| C3-F36 | `src/meta/suggested_fetches.rs`: complementary suggestions are renumbered after scored priorities before extension. | `complementary_suggestions_rank_after_scored_candidates` in `src/meta/suggested_fetches.rs`; `tests/mcp_projection.rs::capped_projection_prefers_scored_suggestions_over_complementary` |
| C3-F37 | `src/meta/dispatch/execution.rs`: deadline accounting counts only subqueries with no running and no terminal job as skipped; a completed-plus-pending subquery is partial/interrupted. | `completed_plus_pending_subquery_is_partial_not_skipped` in `src/meta/dispatch/execution.rs` |
| C3-F38 | `src/meta/fetch_ranking.rs`: `extract_domain` parses with `Url`, lowercases the host, and adds only an explicit non-default port. | `extract_domain_normalizes_host_case_and_default_port`, `diversity_caps_treat_host_case_and_default_port_as_same_domain` in `src/meta/fetch_ranking.rs` |

## Deviations from planned fix directions

- C3-F13: Cleanup on cancellation is structural via the `RenderCleanup` drop guard (tasks abort synchronously; page/context disposal is spawned on the current runtime when one exists). Render-finish accounting is pinned by `dropped_render_guard_finishes_accounting`; page/context cleanup paths are exercised by the existing browser transport cleanup tests, and no new browser-cancellation harness was added.
- C3-F16: The typed `RefusalReason` enum already existed in `src/meta/challenge/ledger.rs`; only `check_projection` and its solver call site changed to produce and forward `ProjectionRefusal`, so the ledger module itself required no edit.
- C3-F21: The planned direction assumed code-context slicing was the only cause. The regression also exposed that `extract_rust_fn` did not recognize a bare line-start `fn`; that helper was corrected and `find_enclosing_symbol_rust_bare_fn` covers it. Other language extractors are unchanged.
- C3-F33/C3-F34: Cap application moved ahead of `link_fetches_to_sources` so links are built and reconciled against the retained fetch/source sets; `include_unfetched_sources: false` also excludes sources whose fetch was capped away.
- C3-F36: Complementary generators continue to emit `priority: 0`; the combined `generate_suggested_fetches` renumbers complementary entries after the scored list, and `cap_prioritized_array` is unchanged.
- WP2 guard correction: the lock rewrite removed two `unsafe` call sites, so `tests/static_guards.rs` now pins the unsafe-allow inventory at 9 instead of 11. An intermediate integration run retained as `c3-wp2-int.log` failed that stale count; the guard expectation was updated and `static_guards` passes 92 tests in the final runs.
- Gate attempt 1 (retained as `gate-c3-impl-fix-attempt1.log`) failed `tests/style_conformance.rs` at `production_style_dimensions_stay_within_their_ratchet`: subscript sites 865 exceeded the 845 ratchet and numeric cast sites 214 exceeded the 211 ratchet. Follow-up commit `402394ed5a584ac589a47a865be32f41071e2540` refactored the added code without behavior change: the accepted-hint set uses a `BTreeSet`, IPv6 segments/octets are destructured, cursor scans use `.get()`, explicit range bounds use `usize::try_from`, and suggestion priorities use `u8::try_from`. The metrics are now 837 subscript sites and 211 cast sites.

## Tests and guards run

| Command | Outcome |
|---|---|
| WP1 focused run (`c3-wp1-test.log`) | 3 suites, 4,286 passed, 0 failed (`WP1_EXIT:0`) |
| WP2 library run (`c3-wp2-lib.log`) | 4,292 passed, 0 failed (`WP2_LIB_EXIT:0`) |
| WP3 targeted and behavioral suites (`c3-wp3-test.log`, `c3-wp3-suites.log`) | 7 suites / 29 passed (`WP3_EXIT:0`) and 4 suites / 308 passed (`WP3_SUITES_EXIT:0`), including `static_guards` 92 passed |
| WP4 library and freshness suites (`c3-wp4-test.log`, `c3-evidence-contract-wp4.log`) | 2 suites / 4,318 passed (`WP4_EXIT:0`); `evidence_contract` 14 passed (`EVIDENCE_EXIT:0`) |
| WP5 focused and adjacent suites (`c3-wp5-*.log`) | `meta::` 2,000 passed; `engine_api_conformance` 8; `web_search_integration` 93; `mcp_projection` 71; adjacent `evidence_bundle_handoff` 34, `evidence_integration` 23, `evidence_contract` 14, `dispatch_fault_injection` 24 — all passed |
| Style-follow-up verification (`c3-style-fix.log`) | `cargo fmt`, `style_conformance` 5 passed, targeted module tests, and `cargo clippy --locked --all-targets --all-features -- -D warnings` all passed (6 suites, 235 passed, 0 failed) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`): 107 test result lines, 7,482 passed, 0 failed, 32 ignored; `planning-consistency: ok`, `repo-hygiene: ok`, `dependency-policy-check: ok`, packaging contracts passed (`~/eggsearch-evidence/2026-12-24/m001-bughunt/gate-c3-impl-fix.log`) |

Test-list measurements on 2026-12-31: `--all-features` 7,510 tests / 32 ignored; `--features mock` 7,456 tests / 6 ignored (`~/eggsearch-evidence/2026-12-24/m001-bughunt/list-all-features.log`, `list-all-features-ignored.log`, `list-mock.log`, `list-mock-ignored.log`). `architecture/test-inventory.md` records these totals.

## Migration, security, and documentation

- Migration: none; no persisted data, CLI argument, request schema, response schema, provider inventory, or MCP surface changed. Browser lock files remain on disk after drop by design (advisory locks are released without unlinking), as documented in `architecture/fetch.md` and `architecture/hardening.md`.
- Security: cross-origin challenge responses no longer send the issuer's pass cookie to the redirecting origin; ALTCHA endpoint requests refuse redirects and are charged to the remaining solve deadline; profile and cron locks use cross-platform advisory std locks; cancelled browser renders still account for the render and abort/clean up tasks, pages, and contexts; IPv6 site-local and NAT64 prefixes classify as private or by embedded IPv4; zero browser concurrency is rejected; Anubis projection refusals carry accurate ledger reasons; PDF keyword scanning cannot let a `%` comment bypass stream budgets. The unsafe-allow inventory shrinks from 11 to 9. No new dependencies, no production `reqwest`, and no live-network test requirement.
- Documentation: `architecture/engines.md`, `architecture/evidence-workflow.md`, `architecture/fetch.md`, `architecture/hardening.md`, `architecture/maintenance.md`, `architecture/meta.md`, `architecture/startup.md`, `architecture/test-inventory.md`, and `CHANGELOG.md` were updated; the five cycle-3 bullets live under Unreleased `### Fixed`.

## Known limitations

- No live-network qualification was required for M003; all tests run keyless and offline.
- Cancellation cleanup of page/context/tasks is enforced by the `RenderCleanup` drop guard and exercised through existing browser transport cleanup tests; the direct drop regression covers render-finish accounting.
- `extract_rust_fn` bare line-start `fn` recognition applies to the Rust extractor only; other language extractors keep their existing behavior.

## Record reconciliation

M003 is corrective to closed subsystem workstreams without reopening them. The repository bug-hunt workstream remains active for further cycles; only M003 is closed here. Plan, roadmap, registry, and this closure record flip together in the closure change set, and the registry follow-up records the closure commit SHA. `bugs.md` is deleted and absent from the tree.

## Recommendation

Close M003. All C3-F1–C3-F38 defects have fixes and regression coverage, the focused suites and canonical gate pass, the test inventory matches the re-measured totals, and the closing commit is ready to push to `release/v0.4.5`.
