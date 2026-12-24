# M092 — Brief text-clipping floor and warning-view preservation

Status: closed
Date: 2026-12-23
Owner: brief projection text-clipping floor and warning view preservation
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `53a31e3646abc1e5b6dfffe5eb6a1895a4af3982` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (corrective to M012, M014, M084, M085, M087, and M089, not reopened): M012 (`plans/implementation/mcp-tool-surface/012-fetch-truth-sitemap-read-truncation-and-character-budget.md`), M014 (`plans/implementation/mcp-tool-surface/014-aggregate-budget-floor-truth-and-field-accuracy.md`), M084 (`plans/implementation/mcp-tool-surface/084-agent-trial-r6-brief-projection-content-and-accounting-truth.md`), M085 (`plans/implementation/mcp-tool-surface/085-agent-trial-r7-brief-warning-view-parity-and-shape.md`), M087 (`plans/implementation/mcp-tool-surface/087-brief-grouped-search-budget-priority.md`), and M089 (`plans/implementation/mcp-tool-surface/089-brief-optional-pruning-truth-marker-retention.md`), all closed; their closure records are not reopened.
Registered by: the 2026-12-23 agent trial at `53a31e3`; trial report `~/eggsearch-evidence/2026-12-23/agent-trial/TRIAL.md`, compact probe `debug-ghsa-probes/ghsa_compact.json`, and brief probe `debug-ghsa-probes/ghsa_brief.json`.

Why ready and not proposed: `MIN_BRIEF_TEXT_CHARS` is 512 and the first retry branch already floors at it, but the trailing retry still halves below it when protected retained evidence alone keeps the response over budget. Blowing warning messages to `""` and collapsing two distinct `_system` warning views violates the documented warning contract; no policy choice is open. The fix is a floor, not a guarantee that this payload fits 8,000 characters, because the retained `vulnerabilities` evidence is required to stay.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M092.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: bounded output must not erase truth markers it chose to retain.
- `plans/001-terminology-and-domain-model.md` §§1 and 3: warning views, counts, and truncation markers keep their stated meanings.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, and 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. `project_brief` (`src/mcp/projection.rs:293`) clips text at `per_text_limit`, starting at `max_chars`. When protected evidence keeps the serialized brief over budget after optional pruning, primary-record omission, and the extreme-budget fallback, the trailing retry at `src/mcp/projection.rs:465-468` halves `per_text_limit` below `MIN_BRIEF_TEXT_CHARS` (512) down to 0. At 0, `clip_framed_text` empties every `message` field; `warning_views::deduplicate_warning_views` then treats distinct warnings as identical and removes one.

## Current implementation evidence at `53a31e3`

- `src/mcp/projection.rs:24` defines `MIN_BRIEF_TEXT_CHARS = 512`; `src/mcp/projection.rs:337-339` floors the first retry at 512, while `src/mcp/projection.rs:465-468` breaks only on `per_text_limit == 0` and then sets `per_text_limit = (per_text_limit / 2).min(per_text_limit.saturating_sub(1))`, so it walks 512, 256, 128, 64, 32, 16, 8, 4, 2, 1, 0.
- `clip_brief_strings` (`src/mcp/projection.rs:818-858`) clips `snippet`, `text`, `message`, and `error` strings through `clip_framed_text`, which returns `String::new()` at `max_chars == 0` (`src/mcp/projection.rs:877-880`). String `warnings` entries are reduced by `clip_warning_text` (`src/mcp/projection.rs:861-876`), while object warning views' `message` fields are clipped by the recursive `message` branch.
- `warning_views::warning_identity` (`src/mcp/projection/warning_views.rs:1-70`) keys objects by `(code, provider_ids, result_ids, source_ids, message)`; two `_system` warnings with different messages are distinct, but both become empty at limit 0 and one is dropped by `deduplicate_warning_views` (`src/mcp/projection.rs:192`, `warning_views.rs:127`).
- Live evidence: `ghsa_compact.json` (`security_search` compact projection) carries 3 `warnings` objects (deadline 233 chars `_system`, brave blocked 122 chars `brave`, generic context 100 chars `_system`), 3 `structured_warnings` (`request_deadline_exceeded`, `provider_failed`, `generic_context_untrusted`), 2 groups (21,877 chars), `security_context` 760 chars, and a 7,280-char `vulnerabilities` array (1 advisory with `vulnerable_versions` 6,503 chars). The retained `ghsa_brief.json` at budget 8,000 has `warnings` length 2 with `message: ""`, `structured_warnings` length 1 with `message: ""` (`generic_context_untrusted`), `groups: []`, `returned_count: 0`, `omitted_count: 2`, `output_truncated: true`, and the 7,280-char `vulnerabilities` array intact.

## Why original verification did not catch it

- The M012/M014 budget tests use payloads that fit after optional pruning or omit protected evidence, so they never reach the trailing retry with a size still over budget.
- `tests/mcp_projection.rs:3537,3623,3665` check warning views for payloads whose warnings are still longer than the final limit; they do not assert non-empty messages at the floor.
- No regression combined over-budget protected evidence with distinct `_system` warnings.

## Non-goals

- No change to `MIN_BRIEF_TEXT_CHARS`, the notice reserve, `brief_max_chars` bounds, optional-pruning order, protected keys, primary-record omission order, warning shape, warning text, warning codes, or the warning deduplication key.
- No attempt to make the GHSA brief fit 8,000 characters while retaining its evidence; no change to `vulnerabilities`, `security_context`, or the evidence contract.
- No change to `fetch`/`batch_fetch` item projection or to non-brief response details.
- No reopening of M012, M014, M084, M085, M087, or M089.

## Invariants that cannot regress

- `per_text_limit` never drops below `MIN_BRIEF_TEXT_CHARS` (512) after it starts at a value above 512; a caller budget below 512 still uses its own budget once.
- Warning messages are never reduced to empty by brief clipping; distinct warnings stay distinct; the typed `structured_warnings` codes and the `warnings` object view survive in the same response.
- Brief counts and truth markers (`output_truncated`, `returned_count`, `omitted_count`, `warnings`, `structured_warnings`, `routing_summary`, `suggested_fetches_omitted`, `next_actions_omitted`) stay as M085/M087/M089 delivered.
- Existing guarded brief payloads still fit their budgets and keep their current shapes; advertised bytes and schema pins stay unchanged.

## Expected production changes

1. `src/mcp/projection.rs`: guard the trailing retry at `project_brief` with the same floor used by the first retry:

        if brief_serialized_chars(&projected) <= max_chars
            || per_text_limit <= MIN_BRIEF_TEXT_CHARS
        {
            break;
        }
        per_text_limit = (per_text_limit / 2).max(MIN_BRIEF_TEXT_CHARS);

   The first retry branch and every other projection rule stay unchanged.
2. `tests/mcp_projection.rs`: add a self-contained regression that builds a synthetic `security_search` compact-shaped payload reproducing the path (two groups with long results/excerpts, one vulnerability with a large `vulnerable_versions` array so the protected evidence alone keeps the response over 8,000, `security_context`, three `warnings` objects with distinct `_system`/`_system`/`brave` messages, and three `structured_warnings` objects with codes `request_deadline_exceeded`, `provider_failed`, and `generic_context_untrusted`), project it with `project_with_budget("security_search", payload, ResponseDetail::Brief, 8_000)`, and assert: every `warnings` and `structured_warnings` message is non-empty; `warnings` has three entries with the two `_system` entries distinct; `structured_warnings` has all three codes with non-empty messages; `output_truncated == true`; `groups == []`; `returned_count == 0`; `omitted_count == 2`; and `vulnerabilities` still contains the advisory summary and version array. Do not assert `bytes(&brief) <= 8_000` because the retained evidence alone exceeds it.
3. `tests/mcp_projection.rs`: strengthen the existing tight-budget warning assertions where they only check that `message` is a string, so an empty message fails; keep their existing payloads and `<= 8_000` assertions unchanged where they currently hold.
4. Documentation: `docs/tool-matrix.md:185` states that a record is removed only once clipping is exhausted and that brief retains warning views; add that clipping stops at the 512-character floor so retained warning messages and views stay intact even when protected evidence still exceeds the budget. `docs/test-inventory.md` updates the suite counts.

## Work packages

1. **WP1 — Pre-fix regression.** Add the self-contained `security_search` brief regression and the strengthened non-empty warning assertions; run before the floor fix and retain the failure (expected empty warning messages and collapsed views at limit 0).
2. **WP2 — Floor fix.** Apply the trailing-retry guard and floor; verify the regression passes and the existing guarded brief payloads still meet their budgets.
3. **WP3 — Focused suites.** Run `mcp_projection`, `knowledge_delta_brief`, `mcp_tool_contract`, `mcp_schema_slimming`, `tool_surface_live`, `static_guards`, `comment_house_style`, `cargo fmt --check`, planning consistency, and the canonical gate.
4. **WP4 — Mutation.** Revert the floor guard, confirm the regression fails, restore byte-identically, and retain hashes and logs.
5. **WP5 — Docs, records, gate.** Update docs, `docs/test-inventory.md`, registry/addendum, write the closure record, commit implementation, then close and run the closing gate.
6. **WP6 — Live re-run.** Build the fixed binary and re-run `plan_debug_ghsa.json` (compact and brief `security_search` at budget 8,000) under `~/eggsearch-evidence/2026-12-23/m092/`; verify the brief has three distinct warning views with non-empty messages, three structured warnings with codes preserved, `output_truncated`, counts, groups emptied, and vulnerabilities intact; retain probe id, date, version, and egress class. Re-run the model-name matrix for parity.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_projection
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_brief
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_schema_slimming
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test tool_surface_live
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test comment_house_style
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo fmt --check
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `docs/tool-matrix.md:185`, `docs/test-inventory.md`, closure record `plans/closure/mcp-tool-surface/092-status.md`, registry row/control cell, and addendum status/date/Revised paragraph/table row.
- Advertised surface stays byte-identical; no schema pins move.

## Acceptance criteria

1. The trailing retry never clips below `MIN_BRIEF_TEXT_CHARS` (512); the live GHSA brief keeps three distinct warning views with non-empty messages, all three structured warning codes with non-empty messages, `output_truncated: true`, `groups: []`, `returned_count: 0`, `omitted_count: 2`, and the intact `vulnerabilities` evidence; existing guarded brief payloads still fit their budgets and keep their truth markers.
2. The self-contained regression fails before the fix (empty messages, collapsed warning views), passes after, and fails again under mutation; focused suites and `make check` exit 0; fresh live probes show the fixed brief and unchanged model-name parity and advertised surface.
3. Docs state the clipping floor and warning-view guarantee; `docs/test-inventory.md` matches measured counts; planning consistency prints `planning-consistency: ok`; closure evidence is retained under `~/eggsearch-evidence/2026-12-23/m092/`.

## Stop conditions

- If any existing guarded brief payload loses its fit or truth markers after the floor fix, stop and inspect before changing the test.
- If any warning message can still become empty after the floor fix, stop and find the other clipping path.
- If the fix would require dropping protected evidence or changing the warning shape/codes, stop and record the conflict.
- If a fresh live probe finds a new defect, register a separate corrective plan.

## Required closure evidence

- Pre-fix failing regression logs, mutation log with restored hashes, focused suite logs, canonical gate log ending `GATE_EXIT: 0`, measured test counts, `planning-consistency: ok`, and fresh live probes under `~/eggsearch-evidence/2026-12-23/m092/` carrying probe id, date, version, and egress class.
