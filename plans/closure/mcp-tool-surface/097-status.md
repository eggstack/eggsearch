# M097 Brief Projection Item Survival, Omission-Warning Creation, and Warning Clipping Parity — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/097-brief-projection-item-survival-and-warning-views.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M097

Implementation: M097 implementation commit `0ed80898c236b3652f7ecd7ae38b0142758bc44c` on `release/v0.4.5` above `f10d0c7` (registration `f10d0c7`, planning baseline `dd660e0`, `eggsearch 0.4.5`), plus subscript-ratchet follow-up `fa95fac` on `src/mcp/projection/brief_accounting.rs`. The closing tree is `fa95fac`.

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. Brief projection now measures count fields, creates warning arrays on demand, preserves warning-view clipping parity, and trims `document.outline` tails before omitting a primary record; M084/M085/M087/M089/M092 contracts and the advertised surface stay in force.

## Defect

Three brief-projection defects were found live in the 2026-12-24 trial: (a) a focused fetch response whose sole successful item carried a large `document.outline` was dropped by a second brief projection after the final `returned_count`/`omitted_count`/`output_truncated` insertion pushed it over `brief_max_chars` by a small overshoot; (b) a brief budget omission warning was silently lost when the raw fetch response had no pre-existing `warnings`/`structured_warnings` arrays because `BatchFetchResponse` serialization skips empty vectors; (c) `clip_warning_text` split every string warning at the first colon as if it were a `code: message` pair, mangling the free-form budget notice and diverging from the typed warning message on reprojection.

## Change

1. New `src/mcp/projection/brief_accounting.rs`: shared brief accounting for count-field measurement (`refresh`), removal target calculation, primary-record removal (`remove_primary_record`), outline tail trimming (`trim_outline_tail`, `pop_object_outline`), warning array creation and rollback (`ensure_brief_array`, `brief_array_push`, `brief_array_pop`), and clipping parity (`warning_code_prefix`, `clip_warning_text`, `clip_framed_text`). The follow-up `fa95fac` rewrites four slicing subscripts with checked `.get(...)` calls so the production subscript ratchet stays at 845.
2. `src/mcp/projection.rs` reworks brief projection onto the accounting helpers; `src/mcp/projection/brief_warning.rs` creates the warning pair on demand when raw arrays are absent and keeps both views aligned through clipping and reprojection.
3. Tests: `tests/mcp_projection.rs` adds `brief_creates_warning_pair_when_raw_fetch_lacks_warning_arrays`, `brief_reprojection_trims_outline_tail_before_omitting_focused_item`, `brief_warning_clipping_preserves_free_form_notice_and_matches_structured_message`, and `brief_keeps_complete_outline_when_focused_item_fits_without_trimming` (suite 70); `tests/batch_fetch_retrieval.rs` adds `brief_batch_omission_warning_survives_between_projections_without_raw_warning_arrays` (suite 44 after M098).
4. Documentation: `architecture/mcp.md`, `docs/features.md`, `docs/tool-matrix.md`, `architecture/test-inventory.md`, and `CHANGELOG.md` were updated in the implementation commit.

## Live post-fix probes

Evidence root `~/eggsearch-evidence/2026-12-24/m097/` with `manifest.json` (9 probes plus 4 reprojection cases; all files carry `probe_id`, `date: 2026-12-24`, `version: 0.4.5`, and `egress_class: direct`). Manifest checks are all true: `focused_small_retains_item`, `focused_two_retains_item`, `example_retains_item_with_complete_outline`, `nofocus_brief_retains_item_and_outline`, `brief_probes_within_budget`, `omission_warning_pair_emitted_and_aligned`, and `all_probes_retain_trace_fields`; `failures: []`.

- `fetch_focus_brief_small` and `fetch_focus_brief_two`: results 1, returned_count 1, omitted_count 0, `output_truncated: true`, text chars 512, outline entries 52, focus present, serialized response 7,959 / 7,938 chars within the 8,000-char brief budget.
- `fetch_focus_brief_example`: results 1, returned 1, omitted 0, `output_truncated: false`, outline entries 1, text 226, response 2,081 chars.
- `fetch_wiki_nofocus_brief`: results 1, returned 1, omitted 0, outline entries 54, text 512.
- `brief_omit_three_items`: results 2, returned_count 2, omitted_count 1, one aligned warning pair (`warnings` string and structured code `fetch_content_truncated`) with identical message; `warning_pair_aligned: true`.
- Reprojection (`reprojection_check.json`, four cases) retains its item within the 8,000-char budget in every case (`all_cases_retain_item_within_budget: true`), without duplicating warnings.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test mcp_projection` | 70 passed, 0 failed (`~/eggsearch-evidence/2026-12-24/m097/ratchet-fix-tests.log`, `m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test batch_fetch_retrieval` | 44 passed, 0 failed (`m097/ratchet-fix-tests.log`, `m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test style_conformance` | 5 passed, 0 failed (`m097/ratchet-fix-tests.log`, `m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test knowledge_delta_brief` | 84 passed, 0 failed (`m097/focused-suites.log`) |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 38 passed, 0 failed (`m097/focused-suites.log`) |
| `cargo test --locked --all-features --test mcp_tool_contract` | 34 passed, 0 failed (`m097/focused-suites.log`) |
| `cargo test --locked --all-features --test static_guards` | 92 passed, 0 failed (`m097/focused-suites.log`) |
| `cargo test --locked --all-features --test comment_house_style` | 5 passed, 0 failed (`m097/focused-suites.log`) |
| `cargo test --locked --all-features --test tool_surface_live` | 1 passed, 0 failed, 1 ignored (`m097/focused-suites.log`) |
| `cargo fmt --check` | Passed (`m098/gate-impl-fix.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` (run inside `make check`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 107 test result lines: 7,374 passed, 0 failed, 32 ignored (`m098/gate-impl-fix.log`) |

Test-list measurements on 2026-12-30: `--all-features` 7,402 tests / 32 ignored; `--features mock` 7,348 tests / 6 ignored (`~/eggsearch-evidence/2026-12-24/closing/list-*.log`). `architecture/test-inventory.md` records these totals and the updated discussion of brief accounting.

An intermediate canonical gate run (`m098/gate-m098.log`) failed only `clippy::type_complexity` in the M095 test recorder (fixed in `96cc17e`); a second run (`m098/gate-ratchet-fail.log`) failed only `production_style_dimensions_stay_within_their_ratchet` at 847 > 845 because `brief_accounting.rs` added four slicing subscripts. `fa95fac` rewrites them with checked `.get(...)`, `style_conformance` passes, and the final canonical gate passes.

## Migration, security, and documentation

- Migration: none; no persisted data, argument, or response-schema change.
- Security: no new input or outbound path; the warning-array creation/rollback confines brief mutation to the existing projection seam, and checked `.get(...)` slicing removes the new panic-on-malformed-frame possibility.
- Documentation: `architecture/mcp.md`, `docs/features.md`, `docs/tool-matrix.md`, `architecture/test-inventory.md`, and `CHANGELOG.md`; the plan's WP5 named `docs/test-inventory.md`, and the actual inventory file is `architecture/test-inventory.md`.

## Known limitations

- The follow-up `fa95fac` uses an empty body fallback when a malformed frame has `>>>` after `<<<END>>>`; well-formed framed text keeps identical output.
- The focused brief still truncates `document.text` to the 512-character floor and sets `output_truncated: true` when the item plus outline fits within budget; that is the intended M092 floor behavior, not an omission.
- The omission warning in `brief_omit_three_items` names the first omitted label only; remaining omitted items are counted by `omitted_count`.

## Record reconciliation

M097 is corrective to closed M084, M085, M087, M089, and M092 without reopening them; their brief fidelity, warning-shape, optional-pruning, and text-floor contracts remain in force. The `fa95fac` follow-up is included in the closing tree. M021 and M095-M098 close together, and the addendum closes once every registered milestone is closed.

## Recommendation

Close M097. Focused briefs retain their sole item and outline within budget, warning arrays and both views are created and aligned even without raw arrays, clipping parity holds through reprojection, the ratchet follow-up is green, and the canonical gate passed.
