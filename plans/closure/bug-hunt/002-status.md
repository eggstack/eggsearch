# M002 Cycle 2 Cross-Subsystem Defect Correctives — Closure Evidence

Status: closed

Source plan: `plans/implementation/bug-hunt/002-cycle-2-cross-subsystem-defect-correctives.md`

Roadmap: `plans/subsystems/repository-bug-hunt-roadmap.md`, row M002

Implementation: M002 commits `f4c07d23b5580f8c69191bb41ba7b4e4ab45b70c` (C2-F1–C2-F21 and documentation/inventory sync), `8433f4c6055d6d6a202fdc96cd4b55edaf94cfb5` (C2-F16 clippy lifetime elision), and `cb95ee6021d2de9cfdd0de21433398fdb1992cba` (C2-F11 numeric-cast removal) on `release/v0.4.5` above `96bc74c7ff2f9bca2319d75ebec01c8fac556273` (planning baseline `96bc74c7ff2f9bca2319d75ebec01c8fac556273`, `eggsearch 0.4.5`). The closing tree is `cb95ee6021d2de9cfdd0de21433398fdb1992cba`.

Decision authority: ADR-0002 (eggfetch transport ownership), ADR-0004 (typed dependency evidence semantics), ADR-0006 (deterministic retrieval/identity and ordering), ADR-0014 (browser artifact/render bounds), ADR-0022 (nine-tool MCP surface and response contract), and ADR-0030 (browser backend/resource posture) are untouched. No advertised tool name, tool description, response schema, provider routing/ranking policy, fetch safety bound, or deterministic ID semantics changed.

## Defect inventory and corrections

Cycle-2 interrogation confirmed 21 defects (C2-F1–C2-F21). Every finding has a fix and regression test.

| Finding | Change | Regression coverage |
|---|---|---|
| C2-F1 | `src/meta/engines/github_advisory.rs`: list endpoints deserialize a top-level `Vec<GhAdvisory>` array while the single-advisory object shape remains supported. | `test_list_response_parses_array` in `src/meta/engines/github_advisory.rs` |
| C2-F2 | `src/meta/engines/github_advisory.rs`: map eggsearch ecosystems to GitHub names and send separate `ecosystem=<mapped>&affects=<package>` package parameters; keyword queries containing whitespace return `EngineError::Unsupported` and single-token queries filter by `affects`. | `test_github_ecosystem_mapping`, `test_package_query_url_uses_separate_ecosystem_and_affects`, `test_keyword_search_rejects_prose` in `src/meta/engines/github_advisory.rs` |
| C2-F3 | `src/meta/engines/rustsec.rs` and `src/meta/engines/osv.rs`: lookups request OSV's structured `GET /v1/vulns/{id}` endpoint, 404 returns an empty result, and `osv::convert_rustsec_vuln_metadata` preserves `VulnerabilitySource::Rustsec` and canonical RustSec advisory URLs. | `lookup_uses_the_osv_vuln_endpoint`, `test_convert_to_metadata` in `src/meta/engines/rustsec.rs` |
| C2-F4 | `src/meta/engines/cisa_kev.rs`: ASCII case-insensitive `CVE-` prefix detection avoids byte slicing at a non-char boundary. | `test_query_uppercase_multibyte_prefix_does_not_panic` in `src/meta/engines/cisa_kev.rs` |
| C2-F5 | `src/meta/engines/semantic_scholar.rs`: serde renames map `paperId`, `externalIds`, `abstract`, `citationCount`, and `openAccessPdf` into DOI fallback, identifiers, abstract text, citation labels, and OA PDF links. | `test_deserialize_wire_shape_populates_fields`, `test_deserialize_wire_shape_doi_fallback_without_oa_pdf` in `src/meta/engines/semantic_scholar.rs` |
| C2-F6 | `src/meta/engines/crossref.rs`: serde renames map `container-title`, `abstract`, `date-parts`, and `content-type` into venue, snippet, year, and PDF-link fields. | `test_deserialize_wire_shape_populates_work` in `src/meta/engines/crossref.rs` |
| C2-F7 | `src/meta/engines/hn_algolia.rs`: an inclusive exact-range end uses the full UTC end day (`epoch_day + 86_399`) rather than midnight, with the existing numeric-filter test updated. | `inclusive_end_date_covers_the_full_day` in `src/meta/engines/hn_algolia.rs` |
| C2-F8 | `src/meta/knowledge_delta/execute.rs`: retention planning and accounting use the selected pre-budget deltas, so budget-omitted selected candidates remain in retained plus skipped totals and no false no-candidate warning is emitted. | `retain_plans_from_selected_deltas_before_the_output_budget` in `tests/knowledge_delta_brief.rs` |
| C2-F9 | `src/mcp/tools/common.rs`, `repo_search.rs`, `research_search.rs`, `security_search.rs`, `web_search.rs`, and `src/meta/security_search.rs`: selection-stage skip attempts receive the owning request's normalized query fingerprint, or the effective selector query for security search, instead of a provider-id hash. | `selection_stage_skip_attempts_use_the_request_fingerprint` in `src/mcp/tools/common.rs` |
| C2-F10 | `src/fetch/extract.rs`: `iso_date_time_prefix` verifies the byte-10 UTF-8 boundary before splitting and returns `None` otherwise. | `iso_date_time_prefix_handles_multibyte_at_the_boundary` in `src/fetch/extract.rs` |
| C2-F11 | `src/fetch/pdf_stream.rs`: stream-budget scanning measures bounded `ASCIIHexDecode` and `RunLengthDecode` output under the remaining allowance and conservatively refuses `BrotliDecode` as a structural bound like `LZWDecode`. | `ascii_hex_stream_is_measured_under_the_cap`, `run_length_stream_is_measured_under_the_cap`, `brotli_stream_is_refused_rather_than_inflated_unmeasured` in `src/fetch/pdf_stream.rs` |
| C2-F12 | `src/fetch/render/code.rs`: plaintext rendering sets truncation when trailing paragraphs are omitted by the character budget instead of silently dropping them. | `render_plaintext_marks_dropped_paragraphs_when_budget_is_exhausted` in `src/fetch/render/code.rs` |
| C2-F13 | `src/fetch/span.rs`: explicit single-bound ranges select start-to-EOF for a start-only bound and line-1-to-end for an end-only bound. | `single_bound_explicit_ranges_select_to_file_end_and_from_file_start` in `src/fetch/span.rs` |
| C2-F14 | `src/fetch/render/markdown_source.rs`: list items use a buffer stack so nested list text is emitted once in source order. | `render_markdown_nested_list_items_keep_each_text_once` in `src/fetch/render/markdown_source.rs` |
| C2-F15 | `src/fetch/render/code.rs`: code and diff renderers count only real line terminators and set truncation only when content is omitted, so exact-fit output is not marked truncated. | `render_code_exact_fit_is_not_truncated`, `render_diff_exact_fit_is_not_truncated` in `src/fetch/render/code.rs` |
| C2-F16 | `src/fetch/pdf_quality.rs`: page resources walk inherited `/Resources` ancestors with a cycle guard, and image counting considers only XObjects whose resolved `/Subtype` is `/Image`. | `page_images_use_inherited_resources_and_skip_non_image_xobjects` in `src/fetch/pdf_quality.rs` |
| C2-F17 | `src/fetch/documents/extract.rs`: EPUB manifest href targets are percent-decoded as UTF-8 before path-safety checks and archive lookup. | `epub_percent_decoded_manifest_hrefs_resolve_archive_entries` in `src/fetch/documents/tests.rs` |
| C2-F18 | `src/fetch/limits.rs`: shared resolved-target validation enforces `max_url_len` on every validated URL, including redirect hops. | `fetch_redirect_url_longer_than_limit_rejected` in `src/fetch/client_tests.rs` |
| C2-F19 | `src/fetch/detect.rs` and `src/fetch/documents/extract.rs`: `.tsv` detection checks the parsed URL path, ignoring query strings and fragments. | `extraction_classification_distinguishes_csv_tab_separator_shapes` in `src/fetch/detect.rs`; `csv_tsv_url_detection_ignores_query_and_fragment` in `src/fetch/documents/tests.rs` |
| C2-F20 | `src/fetch/detect.rs`: shebang detection parses the interpreter token (including `env` indirection), mapping Node interpreters to JavaScript and shell interpreters to Bash. | `classify_shebang_identifies_node_and_shell_scripts` in `src/fetch/detect.rs` |
| C2-F21 | `src/fetch/detect.rs`: source-extension metadata comes only from a dot in the final path segment, so dotless and query/fragment-only paths return no extension. | `source_extension_helpers_preserve_bounded_url_metadata` in `src/fetch/detect.rs` |

## Deviations from planned fix directions

- C2-F2: The planned direction said to stop misusing `affects` for keyword queries. GitHub's advisories API has no full-text parameter, so multi-token keyword queries now return `EngineError::Unsupported`, while single-token queries still filter by `affects`; this behavior is documented in `architecture/engines.md`, `architecture/security.md`, `docs/provider-setup.md`, and `CHANGELOG.md`.
- C2-F7: The existing numeric-filter test was updated rather than duplicated for the midnight boundary, and a new test pins the full-day inclusive contract.
- C2-F11: `BrotliDecode` is structurally refused like `LZWDecode` instead of decoded, because measuring it would require a second decompressor; bounded decoders were added for `ASCIIHexDecode` and `RunLengthDecode`.
- C2-F16: The first implementation used a helper lifetime that Clippy flagged as needless; `8433f4c6055d6d6a202fdc96cd4b55edaf94cfb5` elided it with no behavior change.
- C2-F18: The length check was centralized in `validate_fetch_target_with_resolved_addrs`, which redirect targets already call; no separate client branch was needed.
- C2-F19/C2-F21: The plan named a mirror helper in `src/fetch/documents/extract.rs`. That module's CSV detector and `document_source_extension_from_url` already used parsed paths and the final path segment; `source_extension_from_url` was corrected, the CSV detector was aligned, and both public helper assertions were extended.
- C2-F11 follow-up: Gate attempt 2 found production numeric casts at 212 against the ratchet of 211. Replacing the ASCII-hex nibble cast with a byte match in `cb95ee6021d2de9cfdd0de21433398fdb1992cba` restored the ratchet.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib` | 4,277 passed, 0 failed (`~/eggsearch-evidence/2026-12-24/m001-bughunt/c2-lib-tests.log`) |
| Focused fetch/PDF/knowledge-delta suites (`fetch_safety`, `knowledge_delta_brief`, `documents`, `property_fetch_redirects`, `property_fetch_limits`, `engine_parse_conformance`, `static_guards`, `comment_house_style`, `property_render_code`, `property_render_safety`) | 405 passed, 0 failed (`~/eggsearch-evidence/2026-12-24/m001-bughunt/c2-focused-suites.log`) |
| Documentation and provenance suites (`docs_provider_inventory`, `docs_tool_names`, `docs_keyless_contract`, `docs_links`, `docs_config_snippets`, `docs_safety_vocabulary`, `static_guards`, `comment_house_style`, `provider_capability_contract`) | 154 passed, 0 failed (`~/eggsearch-evidence/2026-12-24/m001-bughunt/c2-docs-guards.log`) |
| Affected behavioral suites (`provider_request_contract` 36, `engine_api_conformance` 7, `mcp_tools` 82, `provider_routing` 106, `web_search_integration` 92, `security_workflow` 38, `repo_workflow` 123, `research_workflow` 142, `mcp_projection` 70, `web_fetch_integration` 170 + 1 ignored, `style_conformance` 5, `tool_inventory_parity` 5, `tool_surface_evaluation` 5, `static_guards` 92, `comment_house_style` 5) | Passed, 0 failed |
| `cargo fmt --check`; `cargo clippy --locked --all-targets --all-features -- -D warnings` | Passed |
| `python3 packaging/check-planning-consistency.py`; `python3 packaging/check-dependency-policy.py`; `make hygiene`; `make packaging-check` | `planning-consistency: ok`, `dependency-policy-check: ok`, `repo-hygiene: ok`, packaging contracts passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 107 test result lines: 7,435 passed, 0 failed, 32 ignored; `planning-consistency: ok` (`~/eggsearch-evidence/2026-12-24/m001-bughunt/gate-c2-impl-fix.log`) |

Test-list measurements on 2026-12-31: `--all-features` 7,463 tests / 32 ignored; `--features mock` 7,409 tests / 6 ignored (`~/eggsearch-evidence/2026-12-24/m001-bughunt/list-*.log`). `architecture/test-inventory.md` records these totals.

Two earlier gate attempts are retained as `gate-c2-impl-fix-attempt1.log` (Clippy needless lifetime in `page_resources`, fixed in `8433f4c`) and `gate-c2-impl-fix-attempt2.log` (style-conformance numeric-cast ratchet, fixed in `cb95ee6`). Both defects were corrected before the retained passing `gate-c2-impl-fix.log`.

## Migration, security, and documentation

- Migration: none; no persisted data, CLI argument, request schema, response schema, provider inventory, or MCP surface changed. Advisory and scholarly wire decoding changed for existing providers without changing tool ids or deterministic ID semantics.
- Security: multibyte boundary checks remove panic paths; PDF stream budgets now cover ASCIIHex/RunLength and refuse unmeasurable Brotli; inherited PDF resources and image-only XObject classification stamp image quality accurately; redirect hops enforce `max_url_len`; EPUB hrefs are percent-decoded before path-safety checks and archive lookup; RustSec lookups use OSV's structured endpoint. No new dependencies, no production `reqwest`, and no live-network test requirement.
- Documentation: `architecture/engines.md`, `architecture/fetch.md`, `architecture/mcp.md`, `architecture/research.md`, `architecture/security.md`, `docs/provider-setup.md`, `docs/tool-matrix.md`, `architecture/test-inventory.md`, and `CHANGELOG.md` were updated; `tests/static_guards.rs` pins the revised CSV/TSV sentence.

## Known limitations

- GitHub Advisory keyword queries containing whitespace return `Unsupported` because the advisories API has no full-text parameter; single-token keyword queries still filter by `affects`.
- PDF `BrotliDecode` streams are structurally refused rather than decoded; `ASCIIHexDecode` and `RunLengthDecode` are decoded and measured under the shared stream budget.
- GitHub package lookups for ecosystems without a mapped GitHub name return an empty result rather than sending an unmapped wire query.
- No live-network qualification was required for M002; all tests run keyless and offline.

## Record reconciliation

M002 is corrective to closed subsystem workstreams without reopening them. The repository bug-hunt workstream remains active for further cycles; only M002 is closed here. Plan, roadmap, registry, and this closure record flip together in the closure change set, and the registry follow-up records the closure commit SHA. `bugs.md` is deleted and absent from the tree.

## Recommendation

Close M002. All C2-F1–C2-F21 defects have fixes and regression coverage, the focused suites and canonical gate pass, the test inventory matches the re-measured totals, and the closing commit is ready to push to `release/v0.4.5`.
