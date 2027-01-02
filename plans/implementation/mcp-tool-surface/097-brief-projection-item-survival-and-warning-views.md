# M097 — Brief projection item survival, omission-warning creation, and warning clipping parity

Status: closed
Date: 2026-12-24
Owner: brief projection budget accounting, omission warning creation, and warning-view clipping parity
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `dd660e0` on `release/v0.4.5` (`eggsearch 0.4.5`)
Predecessor (corrective to M084, M085, M087, M089, and M092, not reopened): their brief fidelity, warning-shape, optional-pruning, and text-floor contracts remain in force.

Why ready and not proposed: the 2026-12-24 agent-trial focused fetch probes showed (a) a sole successful item with document.outline dropped by a second brief projection, (b) a brief budget omission warning silently lost when the fetch response had no pre-existing warnings arrays, and (c) `clip_warning_text` splitting a free-form budget notice at a colon and breaking warning-view message equality. No policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M097.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: a bounded result states its bound and keeps its warning truth; an item that fits after clipping must not be dropped by accounting overhead.
- `plans/001-terminology-and-domain-model.md` §§1 and 3: warning views, returned/omitted counts, and truncation markers keep their stated meanings.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, and 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. `project_brief` (`src/mcp/projection.rs:293-632`) measures size before inserting `returned_count`/`omitted_count`/`output_truncated`, then recomputes removal target as `max_chars - BRIEF_NOTICE_RESERVE` only when over budget; a 15-character overshoot after final count insertion causes the next projection to drop the sole successful item. `brief_warning::try_push_brief_warning_pair`/`push_brief_warning` (`src/mcp/projection/brief_warning.rs:26-121`) return early unless `warnings` and `structured_warnings` arrays already exist, but `BatchFetchResponse` serialization skips empty vectors (`src/core/batch_fetch.rs:282`), so the first projection can omit the warning entirely. `clip_warning_text` (`src/mcp/projection.rs:869-882`) splits every string warning at the first `:` as if it were a `code: message` pair, mangling free-form notices and diverging from the typed warning message on reprojection.

## Current implementation evidence at `dd660e0`

- `~/eggsearch-evidence/2026-12-24/agent-trial/focus-diag/diag_focus2.json` (focus "history Rust language", `focus_max_chunks: 2`, diagnostic): the Wikipedia item response is ~77.5 KB; `document.outline` has 54 entries / 4,431 serialized chars, `document.blocks` 457 entries / 66,300 chars, `document.chunks` 1 / 2,231 chars, `focus` 775 chars, `text` 1,107 chars. `diag_focus1.json` (one chunk) has the same outline and structure.
- With `project_with_budget("batch_fetch", raw, Brief, 8000)`, `diag_focus2` returns size 8,015 with the item retained; a second projection of that response at 8,000 sees > budget, uses removal target 7,488, and removes the item, producing `results: []`, `omitted_count: 1`, `output_truncated: true`. `diag_focus1` removes the item in the first projection at size ~8,044 before warning creation, producing 307 chars with no warning arrays.
- Live `followup1/fetch_focus_brief_small.json` matches: 346 chars, `results: []`, `omitted_count: 1`, `output_truncated: true`, `warnings: []`, no warning. `fetch_focus_compact.json` shows the outlined item also triggering compact budget degradation warnings (covered by M098).
- `src/core/batch_fetch.rs` `BatchFetchResponse` omits empty `warnings` and `structured_warnings` at serialization (`skip_serializing_if = "Vec::is_empty"`), so raw focused-fetch payloads have neither key; `try_push_brief_warning_pair` requires `warnings` to be an array and returns false when it is missing, and `push_brief_warning` returns early the same way. `enforce_projected_batch_total_budget` inserts empty arrays between the two `project_with_budget` calls (`src/mcp/tools/batch_fetch.rs:1019-1036`, `src/mcp/tools/batch_fetch_budget.rs:184-197`), which is why a 2-chunk fetch sometimes gains a second-pass warning while a 1-chunk fetch loses it.
- `clip_warning_text` takes `text.split_once(':')` unconditionally; for `"brief budget 8000 chars omitted 1 item(s) after clipping; first: URL"` longer than the 96-char warning clamp, it returns the prefix before `first`, while the typed warning's `message` remains full or clipped at a different limit, violating the warning-view same-message contract in `architecture/mcp.md:453` and failing reprojection equality.
- M084/M085/M092 tests cover single-projection fetch briefs, tight grouped search briefs, and the 512-character floor; none reprojects a focused fetch with `document.outline` dominating the payload or a raw payload lacking warning arrays.

## Why original verification did not catch it

- `tests/mcp_projection.rs` fetch-envelope fixtures always provide `warnings: []` and `structured_warnings: []`, so warning-pair creation never faces missing arrays.
- Existing budget tests keep small or fixed-shape items; none combines a sole focused item with a 4.4 KB `document.outline` and a budget just below the post-count size.
- `brief_warning_code_normalization_is_not_output_truncation` only covers a code-prefixed per-item warning and a colon-free string, not a free-form notice containing a colon.

## Non-goals

- No change to `MIN_BRIEF_TEXT_CHARS` (512), the notice reserve (512), `brief_max_chars` bounds, optional-pruning order, protected keys, warning shape, warning text/codes except the clipping fix, or the warning deduplication key.
- No change to `fetch`/`batch_fetch` fetch-time budget degradation (M098 owns batch budget notices) or to non-brief response details.
- No change to M084/M085/M087/M089/M092 invariants; no reopening of those milestones.
- No schema or advertised-surface byte change.

## Invariants that cannot regress

- A sole successful primary record survives brief clipping when its retained content (text at the 512 floor plus focus/metadata/document fields) can fit budget by trimming `document.outline` tail entries; `document.outline` stays intact when the response fits without trimming.
- When an omission occurs, the budget warning pair is emitted, both views carry the same message, the structured warning code is `fetch_content_truncated`, and the final serialized response respects `max_chars` (or leaves only protected evidence over budget as M092 allows).
- Warning-pair creation works when `warnings` and/or `structured_warnings` are absent on the raw payload, and a second projection does not lose or duplicate the pair.
- `clip_warning_text` only reduces a `code: message` string to its code prefix when the prefix is a code-like token (no whitespace); free-form notices are truncated as text when longer than the limit and mark `output_truncated` when actually cut. Top-level string warnings and their typed structured warning messages stay aligned across reprojection.
- Final `returned_count`, `omitted_count`, and `output_truncated` are included when measuring budget compliance, so count fields alone cannot push a response past the removal threshold and trigger a spurious second-projection omission.
- Existing `brief_clips_an_oversized_item_instead_of_dropping_it`, `brief_reports_omissions_with_a_warning_and_an_exact_count`, `brief_survives_reprojection_without_resetting_its_omission_count`, M084/M085/M087/M089/M092 tests, and all advertised pins stay green.

## Work packages

1. **WP1 — Warning creation without pre-existing arrays.** Update `brief_warning.rs` so both pair-push helpers create missing `warnings`/`structured_warnings` arrays, push both views, roll back both when the encoded response would exceed `max_chars`, and never leave the top-level view without the typed entry when there is headroom (keep the extreme fallback where only the top-level view fits). Preserve tool-aware shapes.
2. **WP2 — Warning clipping parity.** Replace the unconditional colon split in `clip_warning_text` with code-prefix detection (a leading ASCII identifier token of lowercase letters/digits/underscore/hyphen followed by ": "), falling back to truncating the whole string to the limit and reporting truncation only when the text is cut. When clipping a top-level string-warning pair, apply the same clipped message to the matching structured warning entry so both views report the same message after reprojection; keep object warning views and per-item warnings unchanged apart from the same rule.
3. **WP3 — Brief budget accounting and outline survival.** Measure brief size with the final count fields already included before deciding removals, and make the removal target reserve notice space only when a removal will actually occur. When a response is still over `max_chars` after text clipping at the floor and optional pruning, trim tail entries from retained items' `document.outline` arrays (marking `output_truncated` true) before omitting any primary record; continue until the response fits or the outline is empty. Recompute fetch character counts and counts after trimming/warning publication so final output respects `max_chars` whenever retained content can fit; only then omit records from the tail.
4. **WP4 — Regressions.** Add `tests/mcp_projection.rs` tests using synthetic payloads modeled on the retained focused Wikipedia fetch (no network): (a) a raw brief response with no `warnings`/`structured_warnings` keys and an item forced over budget after counts emits both warning views with the same message and `fetch_content_truncated`; (b) reprojecting a focused sole-item response whose outline dominates retains the item, trims `document.outline` tail only as far as needed, stays <= `brief_max_chars`, sets `output_truncated: true`, and preserves `returned_count: 1`, `omitted_count: 0`, text floor, focus, metadata; (c) reprojecting a budget omission warning with a colon-containing free-form notice and long label preserves both warning views' message equality and does not split the notice; (d) an item that fits without trimming keeps its complete outline; (e) existing fetch omission-warning test still passes. Add a batch-fetch retrieval regression if needed to cover the between-projection empty-array path.
5. **WP5 — Docs and records.** Update `architecture/mcp.md:457`, `docs/features.md` brief-fidelity section, `docs/tool-matrix.md` brief wording (outline trimmed from the tail before record omission; warning clipping code-prefix rule), `docs/test-inventory.md` / `architecture/test-inventory.md` counts, `CHANGELOG.md`, registry/addendum, and `plans/closure/mcp-tool-surface/097-status.md`.
6. **WP6 — Live re-probe.** Rebuild `target/debug/eggsearch` and re-run `plan_focus_diag.json` plus `followup1/fetch_focus_brief_small.json` scenarios under `~/eggsearch-evidence/2026-12-24/m097/` with `manifest.json`; verify the focused fetch brief retains its item (or documents the exact remaining budget path), warning arrays/views on any omission are complete and aligned, and reprojection holds. Retain `probe_id`, `date`, `version`, `egress_class`.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_projection
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test batch_fetch_retrieval
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test comment_house_style
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test tool_surface_live
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check
python3 packaging/check-planning-consistency.py
```

## Acceptance criteria

1. Raw fetch responses lacking warning arrays receive the omission warning pair when brief omits a record; both views carry the same message and code; reprojection neither loses nor duplicates them.
2. `clip_warning_text` leaves free-form warnings with colons intact up to the limit, only collapses code-prefixed warnings to their code, and both warning views stay aligned after clipping/reprojection.
3. A sole focused item with a large `document.outline` survives brief projection; outline tail entries are trimmed only when needed and only before primary-record omission; final output respects `brief_max_chars` when retained content fits, and `output_truncated` is true when anything was clipped/trimmed.
4. Existing M084/M085/M087/M089/M092 tests and all advertised pins pass; `make check` is green and `planning-consistency` passes.
5. Live focused-fetch re-probes demonstrate the corrected behavior with retained evidence.
