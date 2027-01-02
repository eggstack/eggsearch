# M071 Bounded Fetch Failures Name the Source, and the Tool Matrix States the Timestamp Warning Scope — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/071-knowledge-brief-bounded-fetch-source-id-and-tool-matrix-timestamp-truth.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M071

Implementation: uncommitted working tree on `release/v0.4.5` at `ec59899` (planning baseline `ec59899`, `eggsearch 0.4.5`). The tree also carries pre-existing uncommitted M005 changes that are not part of M071.

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. The warning code, severity, recommended action, raw prefix, retain admission, retain skip reasons, `nothing_retained` branches, and index schema are preserved. Only the source identifier in the dated-delta bounded-fetch failure text and the live-retrieval qualification in documentation change; no advertised tool, argument, alias, preset, or schema moves, and no `WarningCode` is added.

## Defect

The registering loopback `knowledge_brief` probe (`m071/before/`, summarized in `m071/before-summary.json`) selected the timestamp-capable `exa` provider at fixed port `18871`, dated one delta `kdelta_747622368731d61c` with `source_ids: ["src_5738b9704b4bbf40"]` and URL `http://127.0.0.1:18871/unavailable`, and attempted a bounded fetch that failed. Before the fix:

- raw warning: `bounded source fetch failed: kdelta_747622368731d61c (http://127.0.0.1:18871/unavailable)`;
- structured `bounded_source_fetch_failed` message: `kdelta_747622368731d61c (http://127.0.0.1:18871/unavailable)`;
- retain: `{"requested":true,"retained":0,"skipped":1,"skipped_reasons":{"evidence_not_cacheable":1}}`;
- `nothing_retained`: `no index record was written; every selected delta was skipped (1 evidence_not_cacheable); a bounded source fetch failed`.

1. `src/meta/knowledge_delta/execute.rs` used `delta.id` in the dated-delta bounded source-fetch failure warning, so the failure named the delta id instead of the internal `src_...` id; the undated-candidate arm already used `card.id` and `card.url`.
2. `docs/tool-matrix.md` described `knowledge_brief_cutoff_unverifiable_no_timestamp_providers` without the live-retrieval qualification the code enforces; an index-only read emits no such warning.
3. `tests/fixtures/m010/published-only-responses.json` pinned the dated-delta warning with the `kdelta_...` ids, and no guard prevented the tool matrix sentence from returning to an unconditional description.

## Change

1. `src/meta/knowledge_delta/execute.rs` adds `primary_source_id(delta, url, selected)`. At M071 the implementation returned `delta.source_ids.first()` when it was non-empty and not a `kdelta_` id; otherwise it resolved the selected source card matching the URL directly or canonically and returned `card.stable_id` or `card.id`, never returning a `kdelta_` id. The dated-delta bounded-fetch failure arm used the helper for its raw warning; the undated-candidate arm kept `card.id` plus `card.url`, and the deadline-interrupted and truncation warnings kept their existing delta-id text. M075 completes the helper contract across mixed lists and rejected `stable_id` inputs without changing the warning contract or fixture bytes.
2. Warning contract preserved: `bounded source fetch failed: <source_id> (<url>)`, structured code `bounded_source_fetch_failed`, severity `warning`, existing recommended action, `fetch_failed` flag, retain counts, and the `nothing_retained` fetch-failure sentence are unchanged apart from the identifier.
3. `tests/fixtures/m010/published-only-responses.json` expects `src_5406151489ce1b25` and `src_347927156fd4ce77` in the two raw warnings and two structured messages; the parsed fixture diff shows exactly four changed leaves.
4. `docs/tool-matrix.md` states that the warning is emitted only when a live retrieval phase ran with a resolved cutoff and no selected provider advertising `result_timestamps`, and that an index-only read emits none. `docs/knowledge-delta-cutoffs.md`, `docs/agent-workflows.md`, and `architecture/research.md` were audited and already state the same qualification.
5. `tests/static_guards.rs` adds `tool_matrix_qualifies_knowledge_brief_timestamp_warning_with_live_retrieval`, which extracts the `knowledge_brief` row and fails if the live-retrieval qualification is removed or an unqualified sentence returns.
6. Tests: `tests/knowledge_delta_brief.rs` adds the dated-delta failure regression; `src/meta/knowledge_delta/execute/source_id_tests.rs` adds helper tests for one, multiple, empty, and delta-only inputs; the pinned published-only fixture is replayed without regeneration.
7. Record, docs, and inventory: `plans/closure/mcp-tool-surface/065-status.md` records the correction under `## Record reconciliation (M071)` and stays `closed`; `docs/test-inventory.md` and `architecture/testing.md` update measured counts and coverage.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | A dated-delta bounded source-fetch failure reports the internal `src_...` id and the fetched URL in both raw warnings and the structured `bounded_source_fetch_failed` message, with no `kdelta_...` id in either; the undated arm remains `card.id` plus `card.url` | `m071/before-summary.json` records the `kdelta_747622368731d61c` raw and structured warning before; `m071/after-summary.json` records raw `bounded source fetch failed: src_5738b9704b4bbf40 (http://127.0.0.1:18871/unavailable)` and structured message `src_5738b9704b4bbf40 (http://127.0.0.1:18871/unavailable)`, while the delta's own `id` remains `kdelta_747622368731d61c`. The undated arm remains `card.id` plus `card.url`. Met by `dated_delta_failed_bounded_fetch_names_internal_source_id_and_url` and `failed_bounded_fetch_names_source_id_and_url_and_explains_retain` in `tests/knowledge_delta_brief.rs`. |
| 2 | The warning keeps the `bounded source fetch failed` prefix, `bounded_source_fetch_failed` code, warning severity, existing recommended action, `fetch_failed` behavior, `nothing_retained` fetch-failure wording, and unchanged retain counts; at M071, single-valid, valid multiple, empty-list, and delta-only singleton helper behavior was pinned, and no failure warning substitutes the delta id; M075 extends that contract to mixed lists, all-unusable lists, canonical-match fallback, and rejected-`stable_id` card-id fallback | `m071/before-summary.json` and `m071/after-summary.json` both record retain `{"requested":true,"retained":0,"skipped":1,"skipped_reasons":{"evidence_not_cacheable":1}}`, the same `knowledge_brief_nothing_retained: no index record was written; every selected delta was skipped (1 evidence_not_cacheable); a bounded source fetch failed`, severity `warning`, and the same action `Retry the bounded fetch using the source id and URL the delta cites, or read the returned delta without its fetched page.`; only the id in the bounded-fetch warning changes. `m071/source-id-helper.log` records 4 passed helper tests; M075 extends the suite to seven helper tests and records 54 passed in `m075/lib-knowledge-delta-final.log`. Met by `primary_source_id_returns_the_single_source_id`, `primary_source_id_returns_the_first_of_multiple_source_ids`, `primary_source_id_resolves_an_empty_list_from_the_matching_selected_card`, and `primary_source_id_never_returns_a_delta_id` in `src/meta/knowledge_delta/execute/source_id_tests.rs`, and `dated_delta_failed_bounded_fetch_names_internal_source_id_and_url` in `tests/knowledge_delta_brief.rs`. |
| 3 | `tests/fixtures/m010/published-only-responses.json` expects `src_5406151489ce1b25` and `src_347927156fd4ce77` in raw and structured warnings, the replay test passes without regeneration, and the fixture diff is limited to those warning ids | `m071/fixture-validation.json` records exactly four changed leaves: `$.responses.gpt-4o.structured_warnings[0].message` and `[1].message` change from `kdelta_34f556b49520114c`/`kdelta_b26c076cab613ba3` to `src_5406151489ce1b25`/`src_347927156fd4ce77`, and `warnings[0]`/`warnings[1]` change the same ids inside `bounded source fetch failed: ...`; before SHA-256 `82b62c235468f05e18a75d154d204d37c4435faac6d62a5af756c4b5eb54ff36`, after SHA-256 `25a1c5417daa9077ff2cd5f8fa7676be5aabb208452ec072b7ced98107ed2158`; `m071/fixture-replay.log` records 1 passed. Met by `published_only_matches_the_pinned_response_body_bytes` in `tests/knowledge_delta_brief.rs`. |
| 4 | `docs/tool-matrix.md` states that `knowledge_brief` emits `knowledge_brief_cutoff_unverifiable_no_timestamp_providers` only after a live retrieval with a resolved cutoff and no selected timestamp-capable provider, and that an index-only read emits none; no documentation mentions the warning as unconditional; the static guard fails if the qualification is removed | `docs/tool-matrix.md` row `knowledge_brief` now says `When a live retrieval phase ran with a resolved cutoff and no selected provider advertising result_timestamps, knowledge_brief emits knowledge_brief_cutoff_unverifiable_no_timestamp_providers ...; an index-only read emits no such warning`; `docs/knowledge-delta-cutoffs.md`, `docs/agent-workflows.md`, and `architecture/research.md` carry the same live-only condition. `m071/docs-tool-matrix.diff` records the documentation line change; `m071/mutation-docs-mut.log` shows the guard failing with `TEST_EXIT=101` when the qualification is removed and passing after restore. Met by `tool_matrix_qualifies_knowledge_brief_timestamp_warning_with_live_retrieval` in `tests/static_guards.rs`. |
| 5 | The M065 closure record is corrected with its status still `closed`; the change is noted in the M071 closure record | `plans/closure/mcp-tool-surface/065-status.md` now qualifies change item 3 and acceptance row 2 and carries `## Record reconciliation (M071)`, explaining that M065 added the URL on both arms and the internal id to the undated arm while the dated-delta arm used `delta.id`; it remains `Status: closed` with its measured figures unchanged. |
| 6 | The advertised surface is byte-identical, the focused suites pass, and `make check` exits 0 | `m071/before/_tools_list.json` and `m071/after/_tools_list.json` are identical 61,361 bytes (SHA-256 `72d2289f1de4bbf143e0306005bdffeeb14a7728cb61e616ad4c4a924e50d835`); `tests/support/advertised_surface.rs` constants remain 37,502 serialized bytes (SHA-256 `8625c2a06b099661d1c314795080875799e8c8492c37efb659180855dc52cf91`), 37,492 summed, 22,111 compact, and 15,062 search-schema ceiling. Focused logs: `m071/knowledge-delta-brief.log` 76 passed, `m071/knowledge-delta-index.log` 17 passed, `m071/lib-knowledge-delta.log` 51 passed, `m071/static-guards.log` 87 passed, `m071/source-id-helper.log` 4 passed, and `m071/fixture-replay.log` 1 passed. Met by `full_preset_advertisement_is_byte_identical_to_the_pinned_surface` in `tests/mcp_tool_contract.rs` and `advertised_surface_figures_have_one_source_of_truth` in `tests/static_guards.rs`. The canonical gate log is `~/eggsearch-evidence/2026-12-15/gate-m070-m073.log` and ends `GATE_EXIT: 0`; the log records 104 test result lines summing 7,215 passed, 0 failed, and 32 ignored (the `--all-features` lane contributes 7,211 passed and 32 ignored, matching the 7,243-test inventory total, and the feature-off parity lane adds 4 passed). |

## After-probe

The loopback probe selected `exa` as both the only selected and only timestamp-capable provider, recorded one dated delta (`kdelta_747622368731d61c`, `date_source: provider_index`, `temporal_relationship: after_cutoff`), attempted one bounded fetch, and completed none. The before and after summaries differ only in the bounded-fetch warning identifier:

| Field | Before (`m071/before-summary.json`) | After (`m071/after-summary.json`) |
|---|---|---|
| Raw warning | `bounded source fetch failed: kdelta_747622368731d61c (http://127.0.0.1:18871/unavailable)` | `bounded source fetch failed: src_5738b9704b4bbf40 (http://127.0.0.1:18871/unavailable)` |
| Structured message | `kdelta_747622368731d61c (http://127.0.0.1:18871/unavailable)` | `src_5738b9704b4bbf40 (http://127.0.0.1:18871/unavailable)` |
| Structured code / severity / action | `bounded_source_fetch_failed` / `warning` / existing retry action | unchanged |
| Retain | `requested: true, retained: 0, skipped: 1, skipped_reasons: {evidence_not_cacheable: 1}` | unchanged |
| `nothing_retained` | `no index record was written; every selected delta was skipped (1 evidence_not_cacheable); a bounded source fetch failed` | unchanged |
| Delta id / source id / URL | `kdelta_747622368731d61c` / `src_5738b9704b4bbf40` / `http://127.0.0.1:18871/unavailable` | delta id and source id unchanged |

Raw probe responses are retained in `m071/before/` and `m071/after/`; the before/after probe store directories are `m071/before-store/` and `m071/after-store/`.

## Measured advertised surface

No advertised schema or description byte changed. `m071/before/_tools_list.json` and `m071/after/_tools_list.json` are identical at 61,361 bytes (SHA-256 `72d2289f1de4bbf143e0306005bdffeeb14a7728cb61e616ad4c4a924e50d835`); the shared constants in `tests/support/advertised_surface.rs` remain 37,502 serialized full bytes (SHA-256 `8625c2a06b099661d1c314795080875799e8c8492c37efb659180855dc52cf91`), 37,492 summed definition bytes, and 22,111 compact bytes.

## Mutation evidence

1. Production mutation in `src/meta/knowledge_delta/execute.rs` restored `delta.id` in the dated-delta bounded-fetch warning. Baseline and restored SHA-256 `f1e012feb44dcb826e44ef0d6b7d18c8c27ce19437c0524da84a38a87ea644fc`; mutated SHA-256 `c6999f81b46c3b346d808d2117edca81746c78a8d752fd7a0197b3d1f305716e`. The mutated binary reproduced the before-probe `kdelta_747622368731d61c` warning; the focused regression `dated_delta_failed_bounded_fetch_names_internal_source_id_and_url` failed at `tests/knowledge_delta_brief.rs:3582` with left `bounded source fetch failed: kdelta_45338e2e910a8dea (https://example.com/dated-unavailable)` and right `bounded source fetch failed: src_9ea8e85a7cfc7171 (https://example.com/dated-unavailable)` (`TEST_EXIT=101`). Restore was byte-identical; rebuild, after-probe, and the focused test passed (`TEST_EXIT=0`). Raw output: `m071/mutation-prod.log` and `m071/mutation.log`.
2. Documentation mutation in `docs/tool-matrix.md` removed the live-retrieval qualification. Baseline and restored SHA-256 `7723648fcc698e475210a95c145f593c24313d4b8b8ede4a329e240179290391`; mutated SHA-256 `929922cc7571a622de02ae42d84e226cf1421ece59c812933e1fdbcdd872b14a`. The static guard failed at `tests/static_guards.rs:2993` (`TEST_EXIT=101`); restore was byte-identical and the guard passed after restore (`TEST_EXIT=0`). Raw output: `m071/mutation-docs-mut.log` and `m071/mutation.log`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test knowledge_delta_brief` | 76 passed, 0 failed (`m071/knowledge-delta-brief.log`) |
| `cargo test --locked --all-features --test knowledge_delta_index` | 17 passed, 0 failed (`m071/knowledge-delta-index.log`) |
| `cargo test --locked --all-features --lib knowledge_delta` | 51 passed, 0 failed, 4,107 filtered (`m071/lib-knowledge-delta.log`) |
| `cargo test --locked --all-features --test static_guards` | 87 passed, 0 failed (`m071/static-guards.log`) |
| Focused source-id helper tests | 4 passed, 0 failed (`m071/source-id-helper.log`) |
| Pinned published-only fixture replay | 1 passed, 0 failed, 75 filtered (`m071/fixture-replay.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); retained at `~/eggsearch-evidence/2026-12-15/gate-m070-m073.log` (104 test result lines: 7,215 passed, 0 failed, 32 ignored) |

## Migration, security, and documentation

- Migration: dated-delta bounded source-fetch failure raw warnings change from `bounded source fetch failed: kdelta_... (url)` to `bounded source fetch failed: src_... (url)`, and the structured `bounded_source_fetch_failed` message changes from `kdelta_... (url)` to `src_... (url)`. The delta object keeps its `kdelta_...` id; warning code, severity, action, retain counts, skip reasons, `nothing_retained`, and schema are unchanged. Documentation states the live-retrieval condition already enforced by code. No tool surface change.
- Security: no change to untrusted input handling, bounded fetch, network bounds, sanitization, file writes, or trust markers. Warning messages continue to name only the source id and URL already present in the delta and source card.
- Documentation: `docs/tool-matrix.md` qualifies the timestamp warning; `docs/knowledge-delta-cutoffs.md`, `docs/agent-workflows.md`, and `architecture/research.md` carry the same live-only condition; `docs/test-inventory.md` and `architecture/testing.md` reflect measured counts and coverage; the M065 closure record carries the reconciliation note.

## Known limitations

- The fix covers both bounded source-fetch failure arms: the dated-delta arm now resolves the internal source id and URL, while the undated arm already used `card.id` and `card.url` and is unchanged. Other delta-id warnings, `source fetch deadline interrupted: <delta.id>` and `source excerpt was fetched with truncation: <delta.id>`, deliberately keep their delta-id text and were not changed.
- The loopback probe uses a fixed Exa endpoint and a deliberately unavailable local source URL to force the bounded-fetch failure deterministically; it does not exercise live upstream search variability.
- `m071/fixture-diff.txt` is a wide single-line diff because each fixture response body is one JSON string; `m071/fixture-validation.json` proves by parsed leaf comparison that only the two raw warning strings and two structured messages changed, and the fixture hashes are recorded there.
- Index-only behavior is pinned by existing live-vs-index tests and the documentation guard; the loopback probe exercises the live dated-delta failure path rather than an index-only read.

## Record reconciliation

M071 closes the source-id gap left by M065 and corrects `plans/closure/mcp-tool-surface/065-status.md`: M065 added the source URL to both bounded-fetch failure arms and the internal `card.id` to the undated-candidate arm, while the dated-delta arm continued to name `delta.id` until M071. The M065 record now qualifies change item 3 and acceptance row 2 under `## Record reconciliation (M071)`; it remains `closed` and its measured figures are unchanged.

## Record reconciliation (M075)

M075 closes the mixed-entry and fallback gap in the `primary_source_id` contract stated by M071. At M071 the helper checked only `delta.source_ids.first()` and used `card.stable_id.or(Some(card.id))`, while its helper tests covered only single-valid, valid-multiple, empty-list, and delta-only singleton inputs. M075 scans the full `delta.source_ids` order for the first usable entry, resolves the matching selected card only after every list entry is unusable, returns a usable `stable_id` before a usable `card.id`, and adds mixed-list, all-unusable, canonical-match, and rejected-`stable_id` tests. M071 remains `closed` with its measured figures unchanged; M075 did not reopen M071.

## Recommendation

Close M071. Dated-delta bounded-fetch failures name the internal source id and URL in raw and structured warnings, the undated arm and warning contract are preserved, the published-only fixture diff is limited to the expected warning ids and replays cleanly, the tool matrix states the live-retrieval condition with a failing guard on regression, the M065 record is reconciled, and the focused, mutation, surface, and gate evidence cover the change.
