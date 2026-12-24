# M075 — Primary Source Id Contract for Mixed Source Lists and M071 Record Truth

Status: closed
Date: 2026-12-15
Owner: `knowledge_brief` bounded-fetch source-id resolution and closure-record truth
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `ec59899` on `release/v0.4.5` (`eggsearch 0.4.5`), dirty working tree carrying the 15 uncommitted M005 files plus the delivered M062-M073 changes
Predecessor (closed, not reopened): M071 (`plans/closure/mcp-tool-surface/071-status.md`), bounded-fetch source id and tool-matrix timestamp truth; M065 (`plans/closure/mcp-tool-surface/065-status.md`), bounded-fetch failure and timestamp-warning truth. This plan preserves M071's warning text and fixture changes, the undated arm, and M065's warning contract while closing the mixed-entry helper contract and record mismatch left by M071.
Registered by: the 2026-12-15 post-closure review of M070-M073 on the working tree at `ec59899`; findings and current code evidence are recorded below and in `~/eggsearch-evidence/2026-12-15/review/`.

Why ready and not proposed: the code and closure record state different contracts, and the current production constructors always emit one source id. Choosing the first usable entry in `delta.source_ids` with card fallback matches the closure's stated contract and cannot emit a `kdelta_` or empty id; no product policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M075.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: a warning names the actual source it reports, and optimization never hides a truth claim.
- `plans/001-terminology-and-domain-model.md` §§1, 3: an identifier names the entity it belongs to; a closure claim must be truthful.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. M071 added `primary_source_id(delta, url, selected)` and its closure record says it returns the first `delta.source_ids` entry that is non-empty and not a `kdelta_` id, falling back to the matching selected card only if none is usable. The implementation checks only `delta.source_ids.first()`; for mixed lists such as `["", "src_valid"]` or `["kdelta_bad", "src_valid"]` it skips the usable later entry and falls back to the selected card. The fallback also uses `stable_id.or(Some(card.id))`, so an empty or `kdelta_` `stable_id` masks a valid `card.id`. Current production constructors emit a single source id, so no reachable warning is wrong today, but the helper contract, tests, and closure truth are incomplete.

## Current implementation evidence at `ec59899` plus M062-M073

### A1 — the helper checks only the first entry and can mask a valid card id

- `src/meta/knowledge_delta/execute.rs:880-895` implements `primary_source_id`: `delta.source_ids.first().and_then(|id| acceptable(id))` returns early; only when the first entry is missing or unacceptable does it search `selected` for a card matching the URL directly or canonically. The fallback is `card.stable_id.as_deref().or(Some(card.id.as_str())).and_then(acceptable)`.
- With `source_ids: ["", "src_valid"]` or `["kdelta_bad", "src_valid"]` the helper returns the matching card's id or `None` instead of `src_valid`. With a matching card whose `stable_id` is `Some("")` or `Some("kdelta_bad")` and whose `id` is `"src_fallback"`, `.or(Some(card.id))` chooses the rejected `stable_id` and returns `None` instead of `src_fallback`.
- `plans/closure/mcp-tool-surface/071-status.md:28` states the helper returns the first `delta.source_ids` entry that is non-empty and not a `kdelta_` id and falls back only if none is usable; the implementation does not satisfy that statement for mixed lists. Current constructors emit one id (`src/meta/knowledge_delta/execute.rs:1221`, `:1325`; `src/meta/knowledge_delta/document_dating.rs:209`), so the dated-delta warning and the pinned `published-only-responses.json` fixture are correct in shipped flows.

### A2 — why M071 verification did not catch it

- `src/meta/knowledge_delta/execute/source_id_tests.rs:44-117` pins a single valid id, two valid ids (first returned), an empty list falling back to the exact-URL card, and a delta-only singleton (`["kdelta_bad"]`) falling back to the card. No test combines a leading empty or `kdelta_` entry with a later usable entry, exercises canonical URL fallback, or gives the matching card a rejected `stable_id` plus a valid `id`.
- `plans/implementation/mcp-tool-surface/071-knowledge-brief-bounded-fetch-source-id-and-tool-matrix-timestamp-truth.md:51` says to resolve the first element and name the first id when multiple arrive, while the closure wording says first usable; the tests treated multi-entry lists only when all entries were valid and invalid entries only as singletons, so the first-entry implementation passed both checks.
- `tests/knowledge_delta_brief.rs` end-to-end coverage uses production constructors that always emit one source id, so the helper's mixed-list branch is not reachable from a live or loopback probe with current constructors.

## Objective

1. Make `primary_source_id` return the first non-empty, non-`kdelta_` entry across the full `delta.source_ids` list in order, leaving the list unchanged. If no entry is usable (including an empty list), find the selected card matching `url` directly, then canonically, and return its first usable value from `stable_id` then `id`; if neither is usable or no card matches, return `None`. Never emit an empty or `kdelta_` id.
2. Preserve the bounded-fetch warning contract: raw prefix `bounded source fetch failed`, structured code `bounded_source_fetch_failed`, severity, recommended action, `fetch_failed` and `nothing_retained` behavior, retain counts, the undated-candidate arm, and unchanged deadline-interrupted and truncation warnings using `delta.id`. Do not change `tests/fixtures/m010/published-only-responses.json`.
3. Add unit coverage for mixed source lists, unusable-only lists, canonical URL matching, rejected/empty card `stable_id` falling back to a valid `card.id`, and no-match `None`, while keeping the existing helper tests and dated/undated brief coverage.
4. Reconcile `plans/closure/mcp-tool-surface/071-status.md` under the M008/M022/M047 precedent with a `## Record reconciliation (M075)` note stating that M071's delivered helper checked only the first entry and that M075 closes the mixed-list/card-fallback gaps; the record stays `closed` and its measured figures stay unchanged.

## Non-goals

- Do not change source selection, document dating, cutoff resolution, live-vs-index behavior, retain admission, skip reasons, index schema, or never-retain rules.
- Do not add or remove a `WarningCode`, change warning severity/action text, or change raw warning channel shape; no tool, alias, argument, preset, provider, or config-key change.
- Do not change `SelectedDelta` fields or production constructors to emit multiple source ids; do not rename `kdelta_...` or alter FNV-1a id semantics.
- Do not broaden the fix to other delta-id warnings (`source fetch deadline interrupted: <delta.id>`, `source excerpt was fetched with truncation: <delta.id>`), which M071 intentionally left unchanged.
- Do not reopen M071 or alter the M065 reconciliation; only add the M071 closure reconciliation.

## Invariants that cannot regress

- Every bounded source-fetch failure warning that names a source id names a non-empty `src_...`/card id and the fetched URL; no warning names an empty or `kdelta_` id.
- `primary_source_id` returns the first usable entry in list order before any card fallback; fallback prefers a usable `stable_id`, then a usable `card.id`, never masking the latter with a rejected former value.
- The published-only fixture replays byte-for-byte with its existing `src_5406151489ce1b25` and `src_347927156fd4ce77` ids and exactly unchanged bytes; undated-arm, retain, and warning-code behavior stay unchanged.
- All existing helper tests keep passing; focused suites and `make check` exit 0; the advertised surface is byte-identical.

## Expected production changes

- `src/meta/knowledge_delta/execute.rs`: update `primary_source_id` to iterate `delta.source_ids` for the first acceptable entry, then resolve the directly or canonically matched selected card with acceptable `stable_id` fallback to acceptable `card.id`; keep the dated-delta call site and all warning text unchanged.
- `src/meta/knowledge_delta/execute/source_id_tests.rs`: add focused tests for mixed leading empty/`kdelta_` lists, multiple-list ordering, all-unusable lists, canonical URL match, rejected/empty `stable_id` fallback to `card.id`, and unmatched URL `None`.
- `plans/closure/mcp-tool-surface/071-status.md`: add `## Record reconciliation (M075)` and qualify change item 1/acceptance row 2 if needed so the record truthfully describes pre-M075 and post-M075 behavior; keep status `closed` and measured figures unchanged.
- Tests and docs: update `docs/test-inventory.md` and `architecture/testing.md` when adding helper tests moves measured counts; no other production file change is expected.

## Migration and compatibility

Response behavior for every shipped constructor stays byte-identical because each emits one `source_ids` entry; the change affects only malformed or future multi-entry `SelectedDelta` values, making the helper satisfy the closure contract. No warning code, schema, fixture byte, tool surface, or advertised description changes.

## Ordered work packages

1. **WP1 — Regress.** Add failing helper tests for `["", "src_valid"]`, `["kdelta_bad", "src_valid"]`, `["", "kdelta_bad", "src_ok", "src_later"]`, rejected `stable_id` with valid `card.id`, canonical URL fallback, and all-unusable/no-match cases; confirm the current `.first()` helper fails the mixed-list and rejected-`stable_id` cases.
2. **WP2 — Helper.** Scan `delta.source_ids` in order for the first acceptable id; fall back to the matching selected card's acceptable `stable_id` then acceptable `card.id`; preserve `None` behavior and all warning call sites.
3. **WP3 — Record and inventory.** Add the M071 closure reconciliation note, keep status `closed`, and update measured test counts in `docs/test-inventory.md` and `architecture/testing.md` when the suite inventory moves.
4. **WP4 — Mutation.** Restore `.first()`-only lookup and the masking `stable_id.or(...)` fallback separately; observe the new tests fail; revert byte-identically and retain the log.
5. **WP5 — Verify and record.** Run focused suites and `make check`; write `plans/closure/mcp-tool-surface/075-status.md`; update registry and addendum rows; retain evidence under `~/eggsearch-evidence/2026-12-15/m075/`.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib knowledge_delta
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_brief
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_index
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `src/meta/knowledge_delta/execute/source_id_tests.rs` helper tests and `tests/knowledge_delta_brief.rs` existing dated/undated regressions.
- `plans/closure/mcp-tool-surface/071-status.md` record reconciliation, status stays `closed`.
- `docs/test-inventory.md` and `architecture/testing.md` when test counts or coverage text move.
- Advertised-surface tests must confirm zero byte change (`full_preset_advertisement_is_byte_identical_to_the_pinned_surface`, `advertised_surface_figures_have_one_source_of_truth`).
- No changes to `docs/tool-matrix.md`, `tests/static_guards.rs` tool-matrix guard, or the published-only fixture are expected.

## Acceptance criteria

1. `primary_source_id` returns the first non-empty, non-`kdelta_` entry across the full `delta.source_ids` order for single and mixed lists and never returns an empty or `kdelta_` id; the list is unchanged.
2. When no list entry is usable (empty or all empty/`kdelta_`), it resolves the selected card matching `url` directly or canonically and returns a usable `stable_id` if present, else a usable `card.id`, else `None`; a rejected `stable_id` does not mask a valid `card.id`; an unmatched URL returns `None`.
3. The bounded-fetch warning prefix, structured code, severity, action, `fetch_failed`/`nothing_retained` behavior, retain counts, undated arm, and `tests/fixtures/m010/published-only-responses.json` bytes are unchanged; the fixture replays without regeneration.
4. Existing helper tests and dated/undated regression tests pass; new tests cover mixed lists, all-unusable lists, canonical URL fallback, rejected `stable_id` fallback, and no match; the mutation restoring the old branches fails the new tests.
5. `plans/closure/mcp-tool-surface/071-status.md` remains `closed`, carries the M075 reconciliation, and its earlier change-item claim is qualified truthfully; `docs/test-inventory.md` and `architecture/testing.md` reflect measured counts; the advertised surface is byte-identical; `make check` exits 0.

## Stop conditions

- If any shipped constructor can emit an empty or `kdelta_` source id, stop and fix the producer first with recorded evidence rather than patching only the warning helper.
- If canonical URL matching changes which selected card is used or changes any existing warning output in a probe, isolate and record the case before changing the fallback.
- If the published-only fixture bytes change, stop and inspect the diff; M075 should leave the fixture byte-identical.
- If the fix requires a new warning code, warning text, tool, argument, or schema field, stop: the existing code and contract already cover the case.

## Required closure evidence

- Failing-before/passing-after output for the mixed-list, all-unusable, canonical-match, and rejected-`stable_id` helper tests, plus existing helper and brief test logs.
- Fixture SHA-256 and byte-for-byte replay log proving `tests/fixtures/m010/published-only-responses.json` is unchanged; code diff for `primary_source_id`; mutation log with byte-identical restore hashes.
- Corrected `plans/closure/mcp-tool-surface/071-status.md` with status still `closed`, updated test counts, advertised-surface zero-byte proof, and the canonical gate log ending `GATE_EXIT: 0`, all retained under `~/eggsearch-evidence/2026-12-15/m075/`.
- Closure record `plans/closure/mcp-tool-surface/075-status.md` and the registry and addendum rows.
