# M065 — `knowledge_brief` Retain, Fetch-Failure, and Timestamp-Warning Reports Disagree With What Ran

Status: closed
Date: 2026-12-14
Owner: `knowledge_brief` retain reporting, fetch-failure warnings, and timestamp-warning emission
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `ec59899` on `release/v0.4.5` (`eggsearch 0.4.5`), dirty working tree with the 15 uncommitted M005 files
Predecessor (closed, not reopened): M013 (`plans/closure/knowledge-delta/013-status.md`), M076 (`plans/closure/agentic-retrieval-integrity/076-status.md`), and M056 (`plans/closure/agentic-retrieval-integrity/056-status.md`). This plan preserves the never-retain-document-dated rule, bounded fetch behavior, and M056 warning taxonomy while making the reports state what actually happened.
Registered by: the 2026-12-14 agent trial over `mcp stdio`; evidence `~/eggsearch-evidence/2026-12-14/agent-trial/TRIAL.md` and `index-probes/fetch_progosling_kbargs.json`, `fetch_windowsreport_kbargs.json`, `kb_live_retain_progosling.json`, `kb_live_retain_windowsreport.json`, `kb_live_retain_nothing.json`, and `kb_hn_index_*.json`.

Why ready and not proposed: each finding is a mismatch between a report field or warning and a fact the response already carries. The policy (never retain document-dated deltas; never write un-cacheable evidence; index-only reads skips live retrieval) stays fixed; only the reporting and warning predicate are corrected.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M065.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §5: every skipped or failed operation states its real cause; a warning names the item and URL it concerns.
- `plans/001-terminology-and-domain-model.md` §§1, 3: cacheability, date provenance, and retrieval phase are distinct facts.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. Three `knowledge_brief` reports contradict the underlying operation: a document-dated delta is labelled un-cacheable when its evidence is cacheable, a bounded fetch failure omits the failed URL and is called no-candidate, and an index-only read warns that no selected provider advertises timestamps.

## Current implementation evidence at `ec59899`

### A1 — retain mislabels a document-dated skip

`kb_live_retain_progosling` selected one source and fetched it (`fetch_completed: 1`). The resulting delta has `date_source: "document_metadata"`, `date_basis: "publication"`, and day precision. The retain report says:

    requested: true, retained: 0, skipped: 1,
    skipped_reasons: { "evidence_not_cacheable": 1 }

The warnings include `knowledge_brief_document_dates_not_retained` and `knowledge_brief_nothing_retained: no index record was written; every selected delta was skipped (1 evidence_not_cacheable)`. The probe `fetch_progosling_kbargs.json` shows status 200, `cache_status: "miss"`, `trust: "external_untrusted"`, `browser_profile: null`, `transport: "http"`, and `manual_interaction_required: false`, so `fetched_evidence_is_cacheable` returns true. The document-dated delta is skipped for its date source, not for an un-cacheable fetch; the document-dated candidate path drops that cacheability bit before `skip_reason` runs.

### A2 — a failed bounded fetch is reported as no delta candidate and omits the URL

`kb_live_retain_windowsreport` selected one source with `retain: true`; `fetch_attempted: 1`, `fetch_completed: 0`, `deltas: []`. The warnings are:

- `bounded source fetch failed: src_4ab11ab0f613da06` (no URL)
- `knowledge_brief_no_dated_sources: ...`
- `knowledge_brief_nothing_retained: no index record was written; no delta candidate was selected`

The retain report has `retained: 0, skipped: 0`. The warning's recommended action (`src/core/warning.rs:592 BoundedSourceFetchFailed`) tells the caller to retry the bounded fetch for the URL the delta cites, but the warning carries only the internal id.

`kb_live_retain_nothing` is the contrast case: selected two sources, `fetch_attempted: 1, fetch_completed: 1`, no date declaration, and the same no-candidate message with no failed fetch. The two cases must remain distinguishable.

### A3 — index-only reads emit the no-timestamp-provider warning

`kb_hn_index_initial`, `kb_hn_index_after_retain`, `kb_hn_index_related`, and `kb_hn_index_other_topic` all report `selected_providers: []`, `timestamp_capable_providers: []`, and `retrieval_summary.source: "index"`, yet each emits `knowledge_brief_cutoff_unverifiable_no_timestamp_providers: cutoff resolved to ... but no selected provider advertises result_timestamps`. No live retrieval provider was selected or run; the index answered. By contrast `kb_hn_live_retain` selected `hn_algolia`, listed it in `timestamp_capable_providers`, and emitted no warning.

### A4 — the code path

- `src/meta/knowledge_delta/document_dating.rs:192-228 document_delta_base` sets `indexable: false` at `:226` for a document-dated delta.
- `src/meta/knowledge_delta/execute.rs:405` sets `delta.indexable = evidence.cacheable` on the direct loop, but the document-dated candidate loop at `:432-509` does not carry the evidence cacheability into the delta.
- `src/meta/knowledge_delta/retain.rs:55-68 skip_reason` tests `!indexable` before `date_source != provider_index`, so a document-dated delta reports `evidence_not_cacheable` instead of `document_date_source` when the cacheability bit is false/unset.
- `src/meta/knowledge_delta/retain.rs:72-82 nothing_retained_reason` says `no delta candidate was selected` when `skipped` is empty, conflating a failed fetch with no candidate.
- `src/meta/knowledge_delta/execute.rs:415` and `:496` emit fetch-failure warnings with only a source id.
- `src/meta/knowledge_delta/execute.rs:328-337` computes `timestamp_capable_providers` and `:338-342` emits the cutoff-unverifiable warning unconditionally; `:1015-1035 cutoff_unverifiable_warning` returns `None` only when the timestamp list is nonempty.
- Tests: `tests/knowledge_delta_brief.rs:3033-3076 document_dated_deltas_are_not_retained_and_say_so` asserts the document-dates warning and empty index but not `skip_reasons`; `src/meta/knowledge_delta/execute/cutoff_warning_tests.rs:47-79` tests the warning helper directly with an empty provider list, not whether a live retrieval phase ran.
- Docs: `docs/config.md:830-860` lists skip reasons; `docs/agent-workflows.md:254` says document-dated deltas are never retained; `docs/knowledge-delta-cutoffs.md:150` and `architecture/research.md` describe the timestamp warning.

### A5 — why existing verification did not catch it

The document-dated integration test checked that the index stayed empty and that a warning appeared, but never asserted `retain.skipped_reasons` or `nothing_retained` text. The timestamp warning unit test called the helper with an empty list without an index-only integration case. The fetch-failure warning was asserted by id-presence only, and no test compared a failed fetch with a successful no-date fetch. The docs describe the intended outcomes but no guard connected warning text to retain fields.

## Objective

1. A document-dated delta carries the actual evidence cacheability. A cacheable document-dated delta is skipped with reason `document_date_source` (not `evidence_not_cacheable`) and is never written; an un-cacheable document-dated delta keeps `evidence_not_cacheable`. The document-dates warning and `nothing_retained` message agree with `skipped_reasons` and name the actual reason.
2. Every bounded source-fetch failure warning includes both the internal source id and the source URL. Update `BoundedSourceFetchFailed` action wording to match. `knowledge_brief_nothing_retained` distinguishes a bounded-fetch failure from a no-candidate outcome; when nothing was retained because the fetch failed, say so and keep `retain.skipped: 0` truthful rather than calling it no candidate.
3. Emit `knowledge_brief_cutoff_unverifiable_no_timestamp_providers` only when a live retrieval phase actually ran and its timestamp-capable provider set is empty. An index-only read (`retrieval_summary.source: "index"` with no live selected provider) emits no such warning. A live retrieval with zero timestamp-capable providers still emits it.

## Non-goals

- Do not write document-dated deltas to the index; never-retain remains.
- Do not change cacheability policy, retention admission, index schema, or declaration-source rules.
- Do not add new warning codes; reuse the existing typed warnings with truthful messages/actions.
- Do not change source selection, date extraction, or the document-dating classifier.
- Do not change the advertised surface.

## Invariants that cannot regress

- Document-dated deltas are never retained and the index still has no record for them.
- `document_date_source` and `evidence_not_cacheable` remain distinct skip reasons; a caller can tell why a delta was skipped.
- A bounded fetch failure still returns a successful `knowledge_brief` response with zero deltas and the existing failure warning code.
- The failed-fetch warning carries the id and URL; the URL is the same source URL the caller supplied or the fetch attempted.
- `nothing_retained` with `skipped > 0` still enumerates `skipped_reasons`; with a failed fetch and `skipped: 0` it names the fetch failure rather than no candidate; a genuine no-date/no-candidate run still says no candidate.
- Live retrieval with no timestamp-capable provider still warns; index-only reads never do.

## Options considered

- **Carry actual evidence cacheability into document-dated deltas and order the skip reason by cause (chosen).** States the true first cause while keeping the never-retain policy and existing skip-reason vocabulary.
- **Add a new `document_dated_skipped` skip reason (rejected).** `document_date_source` already exists and is the precise reason.
- **Add a new fetch-failure warning code (rejected).** Including the URL and distinguishing the message fixes the truth defect without expanding the warned vocabulary.
- **Suppress the timestamp warning whenever `selected_providers` is empty (rejected).** A live retrieval phase could legitimately select no provider; the predicate must test whether the live phase ran, not infer from an empty list alone.

## Expected production changes

- `src/meta/knowledge_delta/document_dating.rs` and `execute.rs`: preserve actual evidence cacheability on the document-dated delta; pass the retrieval phase/index-only fact into the timestamp-warning predicate; include the source URL in both fetch-failure warning sites.
- `src/meta/knowledge_delta/retain.rs`: order/evaluate skip reasons so a cacheable document-dated delta reports `document_date_source`; make `nothing_retained_reason` distinguish failed fetch from no candidate and agree with the warning.
- `src/core/warning.rs`: update `BoundedSourceFetchFailed` recommended action to match the warning's id+URL content without changing the code or severity.
- Tests: `tests/knowledge_delta_brief.rs` (document-dated skip reasons and message; failed-fetch warning URL/id and nothing_retained; successful no-date contrast; index-only no timestamp warning); `src/meta/knowledge_delta/execute/cutoff_warning_tests.rs` (live phase with empty vs non-empty providers and index-only predicate); any warning-message guard.
- Docs: `docs/config.md:830-860`; `docs/agent-workflows.md:254`; `docs/knowledge-delta-cutoffs.md:150`; `architecture/research.md`.

## Migration and compatibility

Response text and `skipped_reasons` values change for affected runs; schema, warning codes, and tool/argument surface do not. Callers that matched the old wrong reason must use `document_date_source`; callers parsing the fetch-failure warning can now find the URL. Existing retained records and index semantics do not change.

## Ordered work packages

1. **WP1 — Reproduce.** Add four failing integration fixtures: cacheable document-dated retain, failed bounded fetch with retain, successful no-date no-candidate contrast, and index-only related topic.
2. **WP2 — Retain cause.** Carry actual evidence cacheability into the document-dated delta and fix `skip_reason`/`nothing_retained_reason` agreement.
3. **WP3 — Fetch failure.** Add the source URL to both fetch-failure warning sites; update the warning action and the nothing_retained fetch-failed branch.
4. **WP4 — Timestamp predicate.** Emit the no-timestamp warning only for a live retrieval phase with no timestamp-capable provider; test index-only and live-empty cases.
5. **WP5 — Tests.** Assert skip reasons, warning text/fields, action, and unchanged never-written index.
6. **WP6 — Docs.** Update the four references.
7. **WP7 — Mutation.** Restore `!indexable` ordering or unconditional warning; observe the new tests fail; revert.
8. **WP8 — Verify and record.** Focused suites, `make check`, closure and registry/addendum rows under `~/eggsearch-evidence/2026-12-14/m065/`.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_brief
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib knowledge_delta
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_index
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `docs/config.md:830-860`; `docs/agent-workflows.md:254`; `docs/knowledge-delta-cutoffs.md:150`; `architecture/research.md`.
- `docs/test-inventory.md` when counts change; advertised-surface tests confirm zero byte movement.

## Acceptance criteria

1. A cacheable document-dated retain reports `retained: 0`, `skipped: 1`, `skipped_reasons: {"document_date_source": 1}`, names that reason in `nothing_retained`, and leaves the index without that record; an un-cacheable document-dated case still reports `evidence_not_cacheable`.
2. A failed bounded fetch with retain reports the source id and URL in its warning, `retained: 0`, `skipped: 0`, and a `nothing_retained` message that identifies the fetch failure instead of no candidate.
3. A successful no-date run with no failed fetch still reports a no-candidate message.
4. Index-only `knowledge_brief` reads emit no `knowledge_brief_cutoff_unverifiable_no_timestamp_providers` warning; a live retrieval with no timestamp-capable provider still emits it.
5. The `BoundedSourceFetchFailed` action matches the warning's content.
6. `make check` exits 0 and the advertised surface is unchanged.

## Stop conditions

- If a document-dated delta can be un-cacheable for an independent reason, preserve `evidence_not_cacheable` as the cause in that case and prove both cases in tests; do not collapse them.
- If the source URL is not available at one fetch-failure site, obtain it from the source card before emitting; if neither is available, include the best stable locator and record why the URL is absent rather than emitting a misleading retry instruction.
- If an index-only response still runs a live retrieval phase in some configuration, base the predicate on the actual executed phase and capture that phase in the test.

## Required closure evidence

- Before/after probe JSON for the four affected paths and the no-candidate contrast.
- Exact retain fields, warning messages/actions, index record counts, focused and `make check` logs under `~/eggsearch-evidence/2026-12-14/m065/`.
- Closure record `plans/closure/mcp-tool-surface/065-status.md` plus the registry and addendum rows.