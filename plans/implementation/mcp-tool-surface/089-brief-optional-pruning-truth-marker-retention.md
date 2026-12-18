# M089 — Brief optional-pruning protected truth-marker retention

Status: closed
Date: 2026-12-18
Owner: brief optional-pruning key classification and protected truth markers
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `14f7aacbf0ecc03ca935818272e42d0881c9ac3d` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (corrective to M087, M084, and M085, not reopened): M087 (`plans/implementation/mcp-tool-surface/087-brief-grouped-search-budget-priority.md`; closure `plans/closure/mcp-tool-surface/087-status.md`), M084 (`plans/implementation/mcp-tool-surface/084-agent-trial-r6-brief-projection-content-and-accounting-truth.md`; closure `plans/closure/mcp-tool-surface/084-status.md`), and M085 (`plans/implementation/mcp-tool-surface/085-agent-trial-r7-brief-warning-view-parity-and-shape.md`; closure `plans/closure/mcp-tool-surface/085-status.md`).
Registered by: the 2026-12-18 post-closure audit of M086, M087, and M088 against `14f7aac`; retained audit evidence is under `~/eggsearch-evidence/2026-12-18/audit-m086-m088/`, with the r9 baseline at `~/eggsearch-evidence/2026-12-18/agent-trial-r9/` and the r10 trial at `~/eggsearch-evidence/2026-12-18/agent-trial-r10/`.

Why ready and not proposed: `docs/features.md:43-51`, `docs/tool-matrix.md:200`, and `architecture/mcp.md:457` state brief retains the compact projection's nested truth markers, including `routing_summary`; M084's plan, acceptance criteria, and closure record list `routing_summary`, `suggested_fetches_omitted`, and `next_actions_omitted` as retained routing and action-omission truth markers. No policy choice is open: the fix restores the retained-truth contract and removes the contradictory optional-key prose.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M089.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: an agent must receive the evidence the request asked for, and each field states its actual meaning.
- `plans/001-terminology-and-domain-model.md` §§1, 3: `warnings`, `structured_warnings`, `routing_summary`, `continuation markers`, `returned_count`, `omitted_count`, `output_truncated`, and `response_detail: brief` keep their stated meanings across tools.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. M087's new optional-guidance pruning treats protected compact truth markers as optional guidance, so an over-budget brief drops routing truth and action-omission markers before primary records even when those records are retained, and drops them entirely when no primary record is omitted.

## Current implementation evidence at `14f7aac`

- `src/mcp/projection/brief_budget.rs:1-11` lists `routing_summary` (line 6), `suggested_fetches_omitted` (line 9), and `next_actions_omitted` (line 10) in `OPTIONAL_KEYS`; `prune_optional_key` removes the first present key, and `src/mcp/projection.rs:348-354` calls it in the new pre-primary pruning loop while the serialized response exceeds `max_chars`.
- The 2026-12-18 r10 live trial shows the regression: `scenario-base/scn3_security_search.json` omits 1 primary group and lacks `routing_summary`, while the r9 `scenario-base/scn3_security_search.json` had `routing_summary` and the r10 `compact-probes/csec_compact.json` still publishes it; `fixes-probes/fix_research_search_brief_8k.json` reports `omitted_count: 0`, `output_truncated: true`, no budget warning, and no `routing_summary`; and r10 `scenario-base/scn2_repo_search.json` lacks `suggested_fetches_omitted` that r9 `scenario-base/scn2_repo_search.json` retained.
- The M087 regression `tests/mcp_projection.rs:3889` (`brief_grouped_search_omits_primary_records_only_after_optional_guidance`) asserts at line 3924 that `routing_summary` is absent, encoding the defect; the M084 regression `tests/mcp_projection.rs:3263` checks `routing_summary` and the omission markers only on a small payload where optional pruning never triggers.
- Documentation contradicts the retained-truth contract: `architecture/mcp.md:457` and `docs/tool-matrix.md:200` list `routing_summary` as a retained compact truth marker and also as an optional key dropped before primary records; `docs/features.md:43-51` lists `routing_summary` as retained; `docs/test-inventory.md:238` says nested truth markers are retained while describing the optional-pruning order.
- Record accuracy: `plans/closure/mcp-tool-surface/087-status.md:28` records `tests/mcp_projection.rs` SHA-256 `d33249f13e3d596fc831f6981949e94b05fa262f602d3cac9b448cd420022a61`, while the committed file at `14f7aac` hashes `f3fce23eafe2b765285b53ea1f5b6210fc005245f05374cf1ad1fb2e11f4680b`; `~/eggsearch-evidence/2026-12-18/m087/fix-hashes.txt:3` and `restored-hashes.txt:3` repeat the stale hash; the M087 closure also states that protected M084 truth markers and structured evidence arrays are unchanged, which the live probes contradict.

## Why original verification did not catch it

The r9 baseline predates M087; the r10 audit script (`~/eggsearch-evidence/2026-12-18/agent-trial-r10/audit_r10.py:168-191`) checks only `links`, `site_map`, `entries`, and knowledge-brief empty-state truth, not nested routing or action-omission markers; M087's regression fixture inserted `routing_summary` directly and asserted its removal instead of checking M084's retained list; and M084's retained-marker test never combined truth markers with an over-budget payload.

## Non-goals

- No change to the optional-pruning order for true optional guidance and telemetry, to primary-record clipping/omission order, to the 512-character notice reserve, to warning-row/view priority, or to `returned_count`/`omitted_count` accounting.
- No change to M084/M085 retained structured content or evidence arrays (`claims`, `vulnerabilities`, `evidence_gaps`, `applicability`, `providers_failed`, `structured_warnings`, complete `trust_markers`, `retrieval_status`, `capability_summary`, `projection_excerpts_trimmed`, `projection_entries_truncated`, `derived_intent`, `resolved_hints_summary`, `routing_summary`, `suggested_fetches_omitted`, `next_actions_omitted`), to the M036 readable-text measure, or to warning shape.
- No change to compact, standard, or diagnostic projections, config keys, schemas, tool surface, provider behavior, or advertised bytes.
- The pre-existing post-recompute extreme-budget fallback at `src/mcp/projection.rs:538-589` remains unchanged; it is the only existing fallback that may remove truth markers after warning publication and recomputation, and the docs state that limitation truthfully rather than treating it as the optional-pruning contract.
- Do not reopen M084, M085, or M087; corrective records are corrected in place only where this plan records a discrepancy.

## Invariants that cannot regress

- Brief optional pruning removes only true optional guidance/telemetry keys (`excerpt_economy`, `suggested_fetches`, `next_actions`, `providers_queried`, `workflow_coverage`, `capability_enforcement`, `query`) and never removes protected compact truth markers or retained structured evidence.
- Dense grouped repo, research, and security briefs at the default 8,000-character budget keep their primary `groups` and protected truth markers, drop optional guidance first, set `output_truncated: true`, and emit no omission warning when optional pruning fits.
- When retained primary records and protected truth markers still exceed the budget, primary records are omitted only from the tail after optional guidance is gone; `returned_count`/`omitted_count` agree, the tool-shaped budget warning and typed `fetch_content_truncated` entry carry the same message within budget, and protected truth markers stay present.
- M084/M085 retained content, warning shape, counts, compact/standard/diagnostic behavior, and advertised bytes stay unchanged.

## Expected production changes

1. `src/mcp/projection/brief_budget.rs`: remove `routing_summary`, `suggested_fetches_omitted`, and `next_actions_omitted` from `OPTIONAL_KEYS`; keep `prune_optional_key` and `optional_keys()`; add a protected-key list or unit guard asserting the optional list is disjoint from the documented compact truth markers and retained evidence arrays.
2. `src/mcp/projection.rs` `project_brief`: the pre-primary optional-pruning loop and notice-fallback loop continue to use `brief_budget::optional_keys()` so protected truth markers survive; leave the post-recompute extreme fallback unchanged.
3. `tests/mcp_projection.rs`: update both M087 regressions to assert protected truth markers (`routing_summary`, `suggested_fetches_omitted`, `next_actions_omitted`) are retained in both the optional-pruning-only case and the primary-omission case, and include a payload whose compact projection derives `routing_summary` from `routing_decision` rather than inserting it only in the fixture; keep `trust_markers`, warning pair/shape, count, and structured-evidence assertions.
4. Documentation: `architecture/mcp.md:457`, `docs/tool-matrix.md:200`, and `docs/features.md:43-51` list protected truth markers as retained, remove them from the optional-pruning order, list the remaining optional order, and state the existing extreme-budget fallback exception truthfully; `docs/test-inventory.md` updates measured test counts and the brief-projection description.
5. Record reconciliation: correct `plans/closure/mcp-tool-surface/087-status.md` in place (M022 precedent) to record the accurate `tests/mcp_projection.rs` hash, the actual optional-pruning truth-marker regression fixed by M089, and the stale hash in `m087/fix-hashes.txt`/`restored-hashes.txt`; retain a correction note and actual hashes under `~/eggsearch-evidence/2026-12-18/m089/` without rewriting historical mutation logs.

## Work packages

1. **WP1 — Pre-fix regression.** Add a focused test in `tests/mcp_projection.rs` for over-budget grouped briefs retaining `routing_summary`, `suggested_fetches_omitted`, and `next_actions_omitted` while dropping optional guidance; run before the fix and retain the failure.
2. **WP2 — Key separation.** Remove the protected truth markers from `OPTIONAL_KEYS` and add the disjointness guard; run the M087 grouped subset and M084/M085 projection tests.
3. **WP3 — Existing test reconciliation.** If a tight M085 fixture now fits without omission or cannot fit the warning pair, re-derive a deterministic tighter fixture; never weaken assertions or restore truth-marker deletion.
4. **WP4 — Mutation.** Reintroduce each protected key into `OPTIONAL_KEYS` in turn, confirm the matching regression fails, restore byte-identically, and retain hashes and logs.
5. **WP5 — Docs, inventory, gate, records.** Update docs, `docs/test-inventory.md`, closure record and registry/addendum; run focused suites, `cargo fmt --check`, `python3 packaging/check-planning-consistency.py`, and the canonical gate; commit implementation, then close and run the closing gate on the closed tree.
6. **WP6 — Live re-run.** Build the fixed binary and run a fresh r11 probe set under `~/eggsearch-evidence/2026-12-18/agent-trial-r11/` (or a named audit directory) exercising grouped repo/research/security briefs at the default 8,000 budget plus the search-to-bundle chain; verify `routing_summary` and action-omission markers are retained, optional guidance is dropped, counts and warning views agree, and the audit's truth-key check covers nested truth markers. Retain one JSON file per probe with probe id, date, version, and egress class.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_projection
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test batch_fetch_retrieval
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tools
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_schema_slimming
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_tool_names
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo fmt --check
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `architecture/mcp.md:457`, `docs/tool-matrix.md:200`, `docs/features.md:43-51`, and `docs/test-inventory.md`.
- Module ceilings: `src/mcp/projection.rs` stays at or below 1,600 lines/80 KB; `src/mcp/projection/brief_budget.rs` stays small; test files are not source ceilings.
- Closure record `plans/closure/mcp-tool-surface/089-status.md`, the M087 closure correction, registry/addendum rows and statuses.

## Acceptance criteria

1. `brief_budget::optional_keys()` excludes `routing_summary`, `suggested_fetches_omitted`, and `next_actions_omitted`, and an over-budget grouped repo/research/security brief retains primary groups and all three protected truth markers while dropping true optional guidance; `output_truncated: true` and no omission warning are emitted when optional pruning fits.
2. When primary records must still be omitted, protected truth markers remain beside retained evidence arrays, `returned_count`/`omitted_count` agree, and both warning views carry the same message within budget; M084/M085 tests pass without weakened assertions.
3. Pre-fix regressions fail, post-fix focused suites and `make check` exit 0, each mutation fails and restores byte-identically, fresh live probes show the truth markers retained with the search-to-bundle chain succeeding, docs are consistent, and the M087 closure record's hash and truth claims are corrected.

## Stop conditions

- If a protected truth key is required to be pruned to keep the default 8,000-character grouped brief within budget, stop and record the residual rather than widening the budget or weakening truth retention.
- If an M085 tight-budget test can only pass by weakening its warning assertions or by continuing to remove protected truth markers, stop and re-derive a deterministic fixture.
- If optional pruning would remove an M084 protected structured evidence array, stop and reconcile the key lists before proceeding.
- If any fresh live probe finds a new defect, register a separate corrective plan.

## Required closure evidence

- Pre-fix failing regression logs, mutation logs with restored hashes, focused suite logs, canonical gate log ending `GATE_EXIT: 0`, measured test counts and module line counts, docs/record updates, planning-consistency log, and fresh r11 probes under `~/eggsearch-evidence/2026-12-18/` carrying probe id, date, version, and egress class.
