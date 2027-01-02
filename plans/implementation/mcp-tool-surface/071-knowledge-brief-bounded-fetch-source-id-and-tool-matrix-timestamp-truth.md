# M071 — Bounded Fetch Failures Name the Source, and the Tool Matrix States the Timestamp Warning Scope

Status: closed
Date: 2026-12-15
Owner: `knowledge_brief` bounded-fetch reporting and documentation truth
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `ec59899` on `release/v0.4.5` (`eggsearch 0.4.5`), dirty working tree carrying the 15 uncommitted M005 files plus the delivered M062-M069 changes
Predecessor (closed, not reopened): M065 (`plans/closure/mcp-tool-surface/065-status.md`), knowledge-brief retain, fetch-failure, and index reporting truth. This plan preserves M065 retain skip causes, the fetch-failure `nothing_retained` distinction, the typed warning code and action, the live-only timestamp-warning predicate, and the never-retain and never-write rules while completing the M065 objective-2 source-id contract and the M065 objective-3 documentation truth.
Registered by: the 2026-12-15 post-closure review of M062-M069 on the working tree at `ec59899`; findings and current code evidence are recorded below.

Why ready and not proposed: the defect is visible from one wrong format argument, one missed documentation site, and the pinned fixture. M065 objective 2 already requires the internal source id and URL, and the code and fixture already carry both ids; no product policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M071.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: a warning names the actual condition reported and optimization never hides a truth claim.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a warning identifies the source it qualifies, and the documentation states the condition under which a claim is made.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. M065 made bounded source-fetch failures name a stable id and URL, but the dated-delta fetch arm names the `kdelta_...` delta id instead of the internal `src_...` source id, and the `knowledge_brief` row in `docs/tool-matrix.md` still describes the no-timestamp-provider warning as unconditional although the code restricts it to live retrieval.

## Current implementation evidence at `ec59899` plus M062-M069

### A1 — the dated-delta failure warning uses the delta id

- `src/meta/knowledge_delta/execute.rs:417-420` pushes `format!("bounded source fetch failed: {} ({url})", delta.id)` on `Ok(Err(_))` in the selected-delta fetch loop.
- The delta id is `kdelta_...`, built by `knowledge_delta_id` in `package_deltas` at `src/meta/knowledge_delta/execute.rs:1187-1192`; the internal source id is `card.stable_id` or `card.id`, copied into `source_ids: vec![source_id]` at `:1193-1198`, with the URL at `:1199`.
- The undated-candidate loop at `src/meta/knowledge_delta/execute.rs:499-505` already uses `card.id` and `card.url` in the same warning shape.
- `src/core/warning.rs:600` `BoundedSourceFetchFailed` has the action `Retry the bounded fetch using the source id and URL the delta cites, or read the returned delta without its fetched page.` The typed conversion strips the `bounded source fetch failed` prefix, so the dated-delta structured message currently reads `kdelta_... (url)` and contradicts that action.
- `tests/knowledge_delta_brief.rs:3472 failed_bounded_fetch_names_source_id_and_url_and_explains_retain` exercises only the undated arm. The pinned fixture `tests/fixtures/m010/published-only-responses.json` records `bounded source fetch failed: kdelta_34f556b49520114c (https://example.org/glm-coverage)` and `bounded source fetch failed: kdelta_b26c076cab613ba3 (https://example.org/glm-release)` in raw `warnings` and `bounded_source_fetch_failed` structured messages, while the corresponding deltas carry `source_ids: ["src_5406151489ce1b25"]` and `source_ids: ["src_347927156fd4ce77"]`. The replay test is `tests/knowledge_delta_brief.rs:2951 published_only_matches_the_pinned_response_body_bytes`; its regeneration environment variable is `EGGSEARCH_REGENERATE_M010_PUBLISHED_ONLY_FIXTURE` at `:3002`.
- `SelectedDelta` at `src/meta/knowledge_delta/execute.rs:61-84` carries `id`, `source_ids: Vec<String>`, and `urls`; the fetch loop reads `delta.urls.first()` at `:374`. The selected-delta builder currently produces one source id per delta.

### A2 — the tool matrix states the timestamp warning unconditionally

- `docs/tool-matrix.md:13` in the `knowledge_brief` row still says: `A resolved cutoff with no selected provider advertising result_timestamps emits knowledge_brief_cutoff_unverifiable_no_timestamp_providers: ...`, without the live-retrieval condition.
- `src/meta/knowledge_delta/execute.rs:338-343` passes `query.refresh.searches_live()` into `cutoff_unverifiable_warning`; the helper at `:1023-1044` returns `None` when `!live_retrieval`. An index-only read therefore emits no such warning.
- M065 updated `docs/config.md`, `docs/agent-workflows.md`, `docs/knowledge-delta-cutoffs.md`, and `architecture/research.md`, but missed `docs/tool-matrix.md`. M065 closure acceptance row 4 states the live-only behavior, and M065 objective 3 and acceptance criterion 4 require it; the tool-matrix sentence still denies the correction.

## Objective

1. Every bounded source-fetch failure warning on the dated-delta and undated-candidate arms names the internal source id and the source URL. Resolve the primary id as the first element of `delta.source_ids`; because `package_deltas` writes `card.stable_id` or `card.id` there, the reachable path always has one. If a future selected delta carries multiple source ids, name the first id and leave the list unchanged; if the list is empty, resolve the id from the selected card matching the fetched URL rather than substituting `delta.id`. Never emit a `kdelta_...` id as a source id.
2. Preserve the warning prefix, typed code, severity, recommended action, `fetch_failed` flag, `nothing_retained` branch, retain counts, and the undated arm with `card.id` and `card.url`. Do not change the `source fetch deadline interrupted`, truncation, or other delta-id warnings, which are outside this bounded-fetch-failure contract.
3. Correct `docs/tool-matrix.md:13` so the `knowledge_brief` row says the no-timestamp-provider warning is emitted only when a live retrieval phase ran with a resolved cutoff and no selected provider advertising `result_timestamps`, and that an index-only read emits none. Audit every other documentation mention of `knowledge_brief_cutoff_unverifiable_no_timestamp_providers` for the same condition.
4. Update the pinned published-only fixture and add regression coverage for the dated-delta failure arm and the live-vs-index documentation qualification, so a future return to the delta id or the unconditional sentence fails a test.
5. Under the M008, M022, and M047 precedent, correct the M065 closure record statements that imply both failure arms already named the internal source id; the record stays `closed`.

## Non-goals

- Do not change retain admission, skip reasons, `nothing_retained` wording, index schema, or never-retain rules.
- Do not add or remove a warning code, change `BoundedSourceFetchFailed` severity or action text, or change the raw warning channel shape.
- Do not change source selection, document dating, cutoff resolution, live-vs-index retrieval behavior, or the advertised tool surface.
- Do not rename the `kdelta_...` delta id or alter FNV-1a id semantics anywhere in responses.
- Do not broaden the warning-id fix to `source fetch deadline interrupted: <delta.id>` or `source excerpt was fetched with truncation: <delta.id>`; record those unchanged uses explicitly.

## Invariants that cannot regress

- A failed bounded fetch still returns the successful `knowledge_brief` envelope with zero deltas, `fetch_failed` true, and the existing `bounded_source_fetch_failed` structured code.
- Both bounded fetch failure arms include the source URL; the dated-delta arm includes the internal `src_...` id from `source_ids` and never the `kdelta_...` delta id.
- `nothing_retained` with `skipped > 0` still enumerates `skipped_reasons`; a failed fetch with `skipped: 0` still names the fetch failure; a clean no-candidate run still says no candidate.
- Index-only `knowledge_brief` reads emit no `knowledge_brief_cutoff_unverifiable_no_timestamp_providers`; a live retrieval with a resolved cutoff and no timestamp-capable provider still emits it.
- Raw warnings remain the original producer strings; structured warnings strip only the typed prefix and keep the id and URL; raw and structured warning order stays deterministic.
- The advertised tool list is byte-identical.

## Expected production changes

- `src/meta/knowledge_delta/execute.rs`: replace `delta.id` in the dated-delta bounded-fetch failure warning with the primary internal source id resolved from `delta.source_ids` / the matching selected card; add the small shared helper for primary source-id resolution if it keeps both fetch loops consistent; no change to the undated arm output.
- `tests/knowledge_delta_brief.rs`: add a dated-delta failed bounded-fetch regression asserting raw and structured warning ids and URLs; keep the undated test; add helper-level cases for one, multiple, and empty `source_ids` if the helper is exposed within the module.
- `tests/fixtures/m010/published-only-responses.json`: replace the two expected `kdelta_...` ids in `warnings` and `structured_warnings` with `src_5406151489ce1b25` and `src_347927156fd4ce77`; regenerate with `EGGSEARCH_REGENERATE_M010_PUBLISHED_ONLY_FIXTURE`, verify the diff touches only those warning ids, and replay without the environment variable.
- `docs/tool-matrix.md:13`: qualify the timestamp warning with live retrieval and state index-only emits none; audit other docs for the prefix.
- `tests/static_guards.rs`: add a documentation guard that extracts the `knowledge_brief` row from `docs/tool-matrix.md`, requires the live-retrieval qualification, and rejects the unqualified sentence.
- Record reconciliation: correct the M065 closure record `plans/closure/mcp-tool-surface/065-status.md` where it says both bounded fetch failure arms carried the internal source id; note that M065 added the URL to both arms and the internal source id to the undated arm while the dated-delta arm used the delta id, and M071 closes that gap. Keep status `closed`.
- Tests and docs: update `docs/test-inventory.md` and `architecture/testing.md` when suite counts or coverage text change.

## Migration and compatibility

Response text only. A dated-delta bounded-fetch failure raw warning changes from `bounded source fetch failed: kdelta_... (url)` to `bounded source fetch failed: src_... (url)`, and its `bounded_source_fetch_failed` structured message changes to `src_... (url)`. The code, severity, action, retain result, and response shape are unchanged. The `kdelta_...` id remains available in the delta object and is not renamed. Documentation states the live-retrieval condition already enforced by code. No tool, argument, alias, preset, or advertised-surface change.

## Ordered work packages

1. **WP1 — Regress.** Add a dated-delta bounded-fetch failure test that asserts raw and structured warnings name the `src_...` id and URL and never the `kdelta_...` id; confirm it fails against the current line before editing.
2. **WP2 — Source id.** Add the primary-source-id helper for `SelectedDelta` and use it on the dated-delta failure arm; keep the undated arm and warning prefix unchanged; pin one, multiple, and empty list behavior.
3. **WP3 — Fixture.** Update the published-only fixture expected warning ids and replay it byte-for-byte without regeneration enabled.
4. **WP4 — Docs and guard.** Correct `docs/tool-matrix.md:13`, audit remaining docs, and add the static guard for the knowledge-brief row qualification.
5. **WP5 — Record.** Reconcile the M065 closure statements under the established record-correction precedent without changing status.
6. **WP6 — Mutation.** Restore `delta.id` at the dated-delta warning and separately remove the live-retrieval qualification from the tool-matrix row; observe the new test and guard fail; revert byte-identically and retain the log.
7. **WP7 — Verify and record.** Run focused suites and `make check`; write closure record `plans/closure/mcp-tool-surface/071-status.md`; update registry and addendum rows; retain evidence under `~/eggsearch-evidence/2026-12-15/m071/`.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_brief
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib knowledge_delta
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_index
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `docs/tool-matrix.md:13` (knowledge-brief timestamp warning qualification).
- Audit `docs/config.md`, `docs/agent-workflows.md`, `docs/knowledge-delta-cutoffs.md`, and `architecture/research.md` for the warning-prefix sentence; update only inaccurate wording.
- Static guard in `tests/static_guards.rs` for the `knowledge_brief` tool-matrix row.
- `docs/test-inventory.md` and `architecture/testing.md` when suite counts or coverage text change.
- Advertised-surface tests must confirm zero byte change.
- M065 closure record correction under the M008/M022/M047 precedent; status remains `closed`.

## Acceptance criteria

1. A dated-delta bounded source-fetch failure reports the internal `src_...` id and the fetched URL in both raw `warnings` and the structured `bounded_source_fetch_failed` message, with no `kdelta_...` id in either warning; the undated arm remains `card.id` plus `card.url`.
2. The warning keeps the `bounded source fetch failed` prefix in raw warnings, the `bounded_source_fetch_failed` code, warning severity, the existing recommended action, `fetch_failed` behavior, `nothing_retained` fetch-failure wording, and unchanged retain counts; multiple- and empty-`source_ids` helper behavior is pinned and no failure warning substitutes the delta id.
3. `tests/fixtures/m010/published-only-responses.json` expects `src_5406151489ce1b25` and `src_347927156fd4ce77` in raw and structured warnings, the replay test passes without regeneration, and the fixture diff is limited to those warning ids.
4. `docs/tool-matrix.md` states that `knowledge_brief` emits `knowledge_brief_cutoff_unverifiable_no_timestamp_providers` only after a live retrieval with a resolved cutoff and no selected timestamp-capable provider, and that an index-only read emits none; no documentation mentions the warning as unconditional; the static guard fails if the qualification is removed.
5. The M065 closure record is corrected with its status still `closed`; the change is noted in the M071 closure record.
6. The advertised surface is byte-identical, the focused suites pass, and `make check` exits 0.

## Stop conditions

- If a reachable bounded-fetch failure arm lacks both a source id and a URL, resolve the missing value from the selected source card before emitting; if neither is available, stop and record why rather than substituting `delta.id` or emitting a retry action that names no source.
- If fixture regeneration changes bytes outside the two expected warning ids, do not accept the regenerated file; isolate the unexpected change and update only the expected ids.
- If a documentation guard cannot isolate the `knowledge_brief` table row reliably, fix the extraction to fail closed rather than loosening the phrase check or allowing a second unqualified sentence.
- If a new warning code seems necessary to fix this reporting mismatch, stop: M065 already provides the code and action, and the addendum forbids adding a `WarningCode` in this corrective.

## Required closure evidence

- Before/after `knowledge_brief` probe JSON, including a dated-delta bounded-fetch failure with retain, showing raw warnings, structured warnings, retain report, and `nothing_retained` before and after.
- Fixture diff and byte-for-byte replay log proving only the warning ids changed; helper test output for one, multiple, and empty source ids.
- Documentation diff for `docs/tool-matrix.md` and the static-guard failure when the qualification is removed.
- Mutation output for the `delta.id` restore and the documentation qualification removal, with byte-identical restore hashes; focused and `make check` logs under `~/eggsearch-evidence/2026-12-15/m071/`.
- Closure record `plans/closure/mcp-tool-surface/071-status.md`, the corrected M065 closure record, and the registry and addendum rows.
