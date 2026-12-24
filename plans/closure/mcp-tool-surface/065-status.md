# M065 knowledge_brief Retain, Fetch-Failure, and Timestamp-Warning Truth — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/065-knowledge-brief-retain-fetch-index-reporting-truth.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M065

Implementation: uncommitted working tree on `release/v0.4.5` at `ec59899` (planning baseline `ec59899`, `eggsearch 0.4.5`). The tree also carries pre-existing uncommitted M005 changes that are not part of M065.

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. The never-retain-document-dated rule, bounded source fetch behavior, and M056 warning taxonomy are preserved; only the retain skip cause, the fetch-failure warning/nothing_retained reason, and the timestamp-warning predicate are corrected. The advertised surface is unchanged.

## Defect

The registering probes and retained `m065/before-*.json` files show three reports contradicting what the call did:

| Path | Before |
|---|---|
| `before-kb_live_retain_progosling.json` | cacheable fetched source produced a document-dated delta (`date_source: "document_metadata"`); retain reported `{"requested":true,"retained":0,"skipped":1,"skipped_reasons":{"evidence_not_cacheable":1}}` and warning `knowledge_brief_nothing_retained: no index record was written; every selected delta was skipped (1 evidence_not_cacheable)` |
| `before-kb_live_retain_windowsreport.json` | bounded fetch failed; warning `bounded source fetch failed: src_4ab11ab0f613da06` omitted the URL, `nothing_retained` said `no index record was written; no delta candidate was selected`, and retain reported `retained: 0, skipped: 0` |
| `before-kb_hn_index_initial.json`, `before-kb_hn_index_related.json`, `before-kb_hn_index_other_topic.json` | index-only probe emitted `knowledge_brief_cutoff_unverifiable_no_timestamp_providers: cutoff resolved to ... but no selected provider advertises result_timestamps, so the dated comparison is unverified` |

1. `src/meta/knowledge_delta/document_dating.rs` set the document-dated delta's `indexable` from the extraction's cacheability bit, but the document-dated path lost that bit before `skip_reason` ran, so a cacheable document-dated delta was labelled `evidence_not_cacheable`.
2. `src/meta/knowledge_delta/execute.rs` emitted the bounded fetch-failure warning with the source id only, and `retain.rs` did not distinguish a failed bounded fetch from an ordinary no-candidate run in `nothing_retained_reason`.
3. The cutoff warning predicate ran without checking whether a live retrieval phase executed, so index-only reads warned about provider timestamp capability that was irrelevant to them.

## Change

1. `src/meta/knowledge_delta/document_dating.rs` carries `indexable: evidence.cacheable` into the document-dated delta.
2. `src/meta/knowledge_delta/retain.rs` orders `!indexable` before the document-date check so an un-cacheable document-dated delta still reports `evidence_not_cacheable` while a cacheable one reports `document_date_source`; `nothing_retained_reason(plan, fetch_failed)` emits `a bounded source fetch failed before any delta candidate could be retained` when a bounded fetch failed, and `no delta candidate was selected` otherwise.
3. `src/meta/knowledge_delta/execute.rs` tracks `fetch_failed` at both bounded source fetch failure arms, includes the source card URL in the `bounded source fetch failed` warning on both arms, appends `(document_date_source)` to the document-dates-not-retained warning, and gates `cutoff_unverifiable_warning` on the actual live-retrieval phase (`query.refresh.searches_live()`). The undated-candidate arm named `card.id`; the dated-delta arm still named `delta.id` and did not name the internal source id until M071 corrected it.
4. `src/core/warning.rs` sets the `BoundedSourceFetchFailed` recommended action to `Retry the bounded fetch using the source id and URL the delta cites, or read the returned delta without its fetched page.`
5. Tests: `tests/knowledge_delta_brief.rs` adds the four retain/fetch/no-candidate fixtures; `src/meta/knowledge_delta/execute/cutoff_warning_tests.rs` pins the live-vs-index predicate; `src/core/warning/tests.rs` pins the `BoundedSourceFetchFailed` conversion/action.
6. Docs: `docs/config.md`, `docs/agent-workflows.md`, `docs/knowledge-delta-cutoffs.md`, and `architecture/research.md` describe the corrected retain reasons, fetch-failure warning, nothing-retained branches, and live-retrieval timestamp warning.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | A cacheable document-dated retain reports `retained: 0`, `skipped: 1`, `skipped_reasons: {"document_date_source": 1}`, names that reason in `nothing_retained`, and leaves the index without that record; an un-cacheable document-dated case still reports `evidence_not_cacheable` | `m065/after-live/after_kb_live_retain_progosling.json` reports `retain: {"requested":true,"retained":0,"skipped":1,"skipped_reasons":{"document_date_source":1}}`, warnings `knowledge_brief_document_dates_not_retained: 1 delta(s) ... (document_date_source)` and `knowledge_brief_nothing_retained: no index record was written; every selected delta was skipped (1 document_date_source)`; the probe store `m065/after-store/kb.sqlite` has 0 rows in `documents` and `candidate_events`. The before probe reported `evidence_not_cacheable`. Met by `document_dated_deltas_are_not_retained_and_say_so` and `uncacheable_document_dated_delta_keeps_evidence_not_cacheable_reason` in `tests/knowledge_delta_brief.rs`. |
| 2 | A failed bounded fetch with retain reports the source id and URL in its warning (undated-candidate arm probe; the dated-delta arm carried the URL but named the delta id until M071), `retained: 0`, `skipped: 0`, and a `nothing_retained` message that identifies the fetch failure instead of no candidate | `m065/after-live/after_kb_live_retain_windowsreport.json` reports `retain: {"requested":true,"retained":0,"skipped":0,"skipped_reasons":{}}`; warning `bounded source fetch failed: src_4ab11ab0f613da06 (https://windowsreport.com/openai-launches-gpt-5-5-instant-as-new-default-chatgpt-model/)`; structured `bounded_source_fetch_failed` with the same id/URL message; and warning `knowledge_brief_nothing_retained: no index record was written; a bounded source fetch failed before any delta candidate could be retained`. The before warning omitted the URL and reported no candidate. Met by `failed_bounded_fetch_names_source_id_and_url_and_explains_retain` in `tests/knowledge_delta_brief.rs`. |
| 3 | A successful no-date run with no failed fetch still reports a no-candidate message | `m065/after-live/after_kb_live_retain_nothing.json` reports `retain: {"requested":true,"retained":0,"skipped":0,"skipped_reasons":{}}` and `knowledge_brief_nothing_retained: no index record was written; no delta candidate was selected` with no `bounded source fetch failed` warning; the isolated clean-fetch case is pinned by test. Met by `successful_undated_fetch_with_retain_still_reports_no_candidate` in `tests/knowledge_delta_brief.rs`. |
| 4 | Index-only `knowledge_brief` reads emit no `knowledge_brief_cutoff_unverifiable_no_timestamp_providers` warning; a live retrieval with no timestamp-capable provider still emits it | `m065/after-index/after_kb_hn_index_initial.json` and `after_kb_hn_index_related.json` report `warnings: []`; `after_kb_hn_index_other_topic.json` reports only `knowledge_brief_no_matching_index_hits`; the live `after-live` probes (all with `timestamp_capable_providers: []` and a live retrieval phase) still include `knowledge_brief_cutoff_unverifiable_no_timestamp_providers`. Before index probes emitted the warning. Met by `warns_only_for_a_resolved_cutoff_without_timestamp_capable_providers` in `src/meta/knowledge_delta/execute/cutoff_warning_tests.rs`. |
| 5 | The `BoundedSourceFetchFailed` action matches the warning's content | `m065/after-live/after_kb_live_retain_windowsreport.json` structured `bounded_source_fetch_failed` warning carries `recommended_action: "Retry the bounded fetch using the source id and URL the delta cites, or read the returned delta without its fetched page."`; `m065/test-evidence.log` records the bounded-fetch test passing. Met by `convert_brief_warnings_types_a_bounded_source_fetch_failure` in `src/core/warning/tests.rs` and `failed_bounded_fetch_names_source_id_and_url_and_explains_retain` in `tests/knowledge_delta_brief.rs`. |
| 6 | `make check` exits 0 and the advertised surface is unchanged | M065 adds no tool, argument, schema, or description byte; `tests/support/advertised_surface.rs` constants remain `37,502` full, `37,492` summed, `22,111` compact, `15,044` search sum. `~/eggsearch-evidence/2026-12-14/gate-m062-m069.log` ends `GATE_EXIT: 0` and the full all-features run passed 7,192 tests with 0 failed and 32 ignored. |

## After-probe

| Probe | Retain report | Key warning text |
|---|---|---|
| `after_kb_live_retain_progosling.json` | `{"requested":true,"retained":0,"skipped":1,"skipped_reasons":{"document_date_source":1}}` | `knowledge_brief_document_dates_not_retained: ... (document_date_source)`; `knowledge_brief_nothing_retained: ... every selected delta was skipped (1 document_date_source)` |
| `after_kb_live_retain_windowsreport.json` | `{"requested":true,"retained":0,"skipped":0,"skipped_reasons":{}}` | `bounded source fetch failed: src_4ab11ab0f613da06 (https://windowsreport.com/openai-launches-gpt-5-5-instant-as-new-default-chatgpt-model/)`; `knowledge_brief_nothing_retained: ... a bounded source fetch failed before any delta candidate could be retained` |
| `after_kb_live_retain_nothing.json` | `{"requested":true,"retained":0,"skipped":0,"skipped_reasons":{}}` | `knowledge_brief_nothing_retained: no index record was written; no delta candidate was selected` (no bounded-fetch-failure warning) |
| `after_kb_hn_index_initial.json`, `after_kb_hn_index_related.json` | n/a | `warnings: []` |
| `after_kb_hn_index_other_topic.json` | n/a | only `knowledge_brief_no_matching_index_hits`; no cutoff timestamp warning |

## Measured advertised surface

M065 moves no advertised schema or description byte; `tests/support/advertised_surface.rs` is unchanged. The combined M062–M069 movement and ceiling rationale are recorded in `plans/closure/mcp-tool-surface/064-status.md`, `066-status.md`, and `067-status.md`.

## Mutation evidence

Swapping the skip-reason order in `src/meta/knowledge_delta/retain.rs` so the document-date check preceded the evidence-cacheability check failed `uncacheable_document_dated_delta_keeps_evidence_not_cacheable_reason` at `tests/knowledge_delta_brief.rs:3449` with `left: Null`, `right: 1` (`0 passed; 1 failed`). The file was restored byte-identically: SHA-256 before and after `117958701e7e23b2c2f256a3e0a83f453ce571360218120b74eb456d6f9c33de`; mutated SHA-256 `a687d6b17ad30d2e4485e9ae37579d13c1272e0c18953b1d4a75e41b824d0d27`. Raw output: `~/eggsearch-evidence/2026-12-14/m065/mutation.log`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test knowledge_delta_brief` | 75 passed, 0 failed |
| `cargo test --locked --all-features --lib knowledge_delta` | 47 passed, 0 failed (4,104 filtered) |
| `cargo test --locked --all-features --test knowledge_delta_index` | 17 passed, 0 failed |
| `m065/test-evidence.log` targeted run (4 integration tests + cutoff-warning lib test) | 5 passed, 0 failed |
| `cargo test --locked --all-features` (full run) | 7,224 tests: 7,192 passed, 0 failed, 32 ignored (`~/eggsearch-evidence/2026-12-14/full-test-all-features.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | `GATE_EXIT: 0` (`~/eggsearch-evidence/2026-12-14/gate-m062-m069.log`) |

Focused log `~/eggsearch-evidence/2026-12-14/m065/focused.log`.

## Migration, security, and documentation

- Migration: retain skip reasons change for cacheable document-dated deltas from `evidence_not_cacheable` to `document_date_source`, matching the warning and `nothing_retained`; un-cacheable document-dated deltas keep `evidence_not_cacheable`. Bounded-fetch-failure warnings gain the source URL and the `nothing_retained` fetch-failure branch; the structured `BoundedSourceFetchFailed` action changes. Index-only reads no longer emit the cutoff timestamp warning. No index schema or existing record semantics change.
- Security: no change to untrusted inputs, network bounds, file writes, sanitization, or trust. The fetch-failure warning still names only the stable source id and URL already present in the source card; the index store remains private with no record written on skipped deltas.
- Documentation: `docs/config.md`, `docs/agent-workflows.md`, `docs/knowledge-delta-cutoffs.md`, and `architecture/research.md` state the corrected reporting; `docs/test-inventory.md` updates counts and coverage; `architecture/testing.md` records the suite contract.

## Known limitations

- The live retain probes (`progosling`, `windowsreport`, `nothing`) still emit `knowledge_brief_cutoff_unverifiable_no_timestamp_providers` because they execute a live retrieval phase with no timestamp-capable provider; the index-only probes omit it, and the unit test pins both live and index-only phases.
- The live no-candidate contrast (`after_kb_live_retain_nothing.json`) also recorded a provider timeout warning while reporting `no delta candidate was selected`; live network cannot guarantee a clean fetch with zero provider failures, so the isolated successful-undated-fetch case with no failed fetch is pinned by `successful_undated_fetch_with_retain_still_reports_no_candidate`.
- The bounded fetch-failure warning URL comes from the source card at both bounded fetch failure arms; if a future failure site lacks a source card URL it would need an explicit fallback, which is outside the current sites.
- `knowledge_brief_document_dates_not_retained` still states that a page-declared date is not written to the index; M065 only appends the `(document_date_source)` skip-cause identity and corrects the skip reason.

## Record reconciliation (M071)

M071 (`plans/closure/mcp-tool-surface/071-status.md`) corrects the implication in this record's change item 3 and acceptance row 2 that both bounded source-fetch failure arms already named the internal source id. M065 added the source URL to both arms and the internal `card.id` to the undated-candidate arm, while the dated-delta arm carried the source URL but named the `kdelta_...` delta id; M071 closes that gap and pins both arms. M065 remains `closed` and its measured figures are unchanged.

## Recommendation

Close M065. Retain reasons match evidence cacheability, failed bounded fetches name the source id and URL and explain the fetch failure in `nothing_retained`, a clean no-candidate fetch still reports no candidate, index-only reads no longer warn about missing provider timestamps while live reads still do, and the focused, mutation, full-suite, surface, and gate evidence pass.
