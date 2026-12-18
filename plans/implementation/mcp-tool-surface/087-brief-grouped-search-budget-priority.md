# M087 — Brief grouped-search budget priority

Status: closed
Date: 2026-12-18
Owner: brief grouped-search budget retention order and primary-record priority
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `b67c590` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (corrective to M084 and M085, not reopened): M084 (`plans/implementation/mcp-tool-surface/084-agent-trial-r6-brief-projection-content-and-accounting-truth.md`) and M085 (`plans/implementation/mcp-tool-surface/085-agent-trial-r7-brief-warning-view-parity-and-shape.md`), plus closed M012/M014 (brief projection, omission notice, and 512-character notice reserve), closed M008/M052/M056/M079/M082 (warning views, structured warning identity and typed classification), and closed M010/M036 (explicit request fidelity and readable-text measure).
Registered by: the 2026-12-18 agent trial r9 audit against `b67c590`; retained evidence is under `~/eggsearch-evidence/2026-12-18/agent-trial-r9/` and the audit summary is `~/eggsearch-evidence/2026-12-18/agent-trial-r9/audit-r9.txt`.

Why ready and not proposed: `docs/tool-matrix.md:198` and `architecture/mcp.md:457` state that brief is a lossy view, never a filter, that requested structured content is retained and strings clip before complete result records are omitted, and that optional guidance/telemetry yields to the omission warning and typed `fetch_content_truncated` entry. The archived brief-budget contract (`plans/archive/implementation/standalone-mcp-local-inference/002-brief-evidence-and-output-budgets.md:43`) requires reserved space for status and critical warnings ahead of optional next actions and telemetry. No policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M087.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: an agent must receive the evidence the request asked for, and each count must state its actual meaning.
- `plans/001-terminology-and-domain-model.md` §§1, 3: `warnings`, `structured_warnings`, `returned_count`, `omitted_count`, `output_truncated`, and `response_detail: brief` keep their stated meanings across tools.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. A grouped-search brief drops every primary `groups` record while retaining bulky optional guidance and telemetry, so the caller loses the evidence the request asked for and downstream handoff fails.

## Current implementation evidence at `b67c590`

- Probe `scenario-base/scn2_repo_search.json` (brief, default 8,000-character budget) returned `groups: []`, `returned_count: 0`, `omitted_count: 5`, `output_truncated: true`, 5,440 serialized characters, while retaining `next_actions` (2,392 characters) and the budget warning. The comparison at 32,000 characters (`brief32-probes/brepo32_repo_search.json`) returned five groups and 19,059 characters, proving the groups existed.
- Probe `scenario-base/scn3_security_search.json` returned `groups: []`, `returned_count: 0`, `omitted_count: 2`, 7,302 characters, while retaining `vulnerabilities` (2,547), `suggested_fetches` (1,180), `next_actions` (1,353), and `excerpt_economy` (177). The 32,000 comparison returned two groups and 18,003 characters.
- Probe `scenario-base/scn_research_brief.json` returned `groups: []`, `returned_count: 0`, `omitted_count: 1`, 7,168 characters, while retaining `next_actions` (2,513), `evidence_gaps` (2,470), `suggested_fetches` (337), and `excerpt_economy` (175). The 32,000 comparison returned three groups and 18,893 characters.
- Consequence: `scenario-base/scn2_bundle.json` and `scn3_bundle.json` failed validation with `at least one source or fetch input is required to build an evidence bundle` because the brief search returned zero sources.
- Source cause: `src/mcp/projection.rs:341-468` computes the removal target (`max_chars - 512` when over budget) and removes complete primary records from the tail until the target is reached; optional guidance/telemetry is removed only after the omission warning is inserted (`:492-531`) or in the final fallback (`:556-590`). Grouped-search payloads with several large groups therefore drop all groups first while `next_actions`, `suggested_fetches`, and `excerpt_economy` remain.
- Existing coverage: M085 regressions (`tests/mcp_projection.rs:3398-3715`) pin the typed warning pair and object shape but not the retention of primary groups ahead of optional guidance; no test reproduces a real dense grouped payload at the default 8,000-character budget.

## Non-goals

- No change to compact, standard, or diagnostic projections or to the `brief_max_chars` default or validation bounds.
- No change to warning codes, warning shape, warning text, warning views, or the typed `fetch_content_truncated` entry; M085 parity stays intact.
- No change to primary-collection accounting (`returned_count`/`omitted_count` count `results`/`groups`/`entries`), to retained evidence arrays (`claims`, `vulnerabilities`, `evidence_gaps`, `applicability`, `providers_failed`, `structured_warnings`, `trust_markers`), or to stable IDs and order.
- No new tool, argument, config key, warning code, or advertised byte.

## Invariants that cannot regress

- A brief response stays within `brief_max_chars` serialized characters and clips strings before removing records.
- Protected truth markers and structured evidence arrays stay present unless the existing final extreme-budget fallback is reached; optional guidance/telemetry is removed before any primary record is omitted when the response is over budget.
- When a primary record is omitted, `returned_count`/`omitted_count` agree, `output_truncated` is true, and both the tool-shaped budget warning and the typed `fetch_content_truncated` entry carry the same message within budget.
- Existing M084/M085 projections and tests for fetch, repo_map, research, and security warnings stay unchanged except where they assumed primary records are omitted before optional guidance.

## Expected production changes

1. `src/mcp/projection/brief_budget.rs` (new small module): own the curated optional guidance/telemetry key order (`excerpt_economy`, `suggested_fetches`, `next_actions`, `providers_queried`, `routing_summary`, `workflow_coverage`, `capability_enforcement`, `suggested_fetches_omitted`, `next_actions_omitted`, `query`) and a prune helper that removes the first present key and reports whether it removed one.
2. `src/mcp/projection.rs` `project_brief` removal phase: after string clipping, while the response exceeds `max_chars`, prune optional guidance/telemetry keys first and mark `clipped`; only if the response still exceeds `max_chars` compute `max_chars - 512` and omit primary records from the tail; notice insertion and the final fallback keep the M085 typed-pair priority and shared key order. Keep `projection.rs` at or below 1,600 lines.
3. Tests in `tests/mcp_projection.rs` reproducing dense grouped repo/research/security briefs at the default 8,000 budget (groups retained, optional guidance dropped, no primary omission when optional pruning brings the response within budget), plus a dense case where primary records still must be omitted and both warning views remain.
4. Docs `architecture/mcp.md:457`, `docs/tool-matrix.md:198`, and `docs/features.md:47-51` state the optional-guidance-first order and revised count semantics.

## Work packages

1. **WP1 — Pre-fix regression.** Add `brief_grouped_search_drops_optional_guidance_before_primary_groups` and `brief_grouped_search_omits_primary_records_only_after_optional_guidance` in `tests/mcp_projection.rs`; run them before the fix and retain failures (expect `groups: []` / `returned_count: 0` on the dense repo, research, and security payloads).
2. **WP2 — Budget order.** Add `brief_budget.rs`, wire optional pruning before the primary-removal loop, and reuse its key order in the notice fallback; keep line ceiling and existing M085 warning behavior.
3. **WP3 — Existing tests reconciliation.** Run `mcp_projection`; if an M085 tight-budget fixture now fits without omission, tighten its budget or dense payload so it still exercises the warning pair, and never weaken its assertions.
4. **WP4 — Mutation.** Revert optional-pruning order in turn, confirm the new regression fails, restore byte-identically, and retain hashes and logs.
5. **WP5 — Docs, inventory, gate.** Update docs and `docs/test-inventory.md` counts; run focused suites, `cargo fmt --check`, `python3 packaging/check-planning-consistency.py`, and the canonical gate; commit implementation, then close and run the closing gate on the closed tree.
6. **WP6 — Live re-run.** Build the fixed binary and re-run the r9 scenario and brief probes under `~/eggsearch-evidence/2026-12-18/agent-trial-r10/`; verify grouped briefs keep primary groups and allow the search-to-bundle chain, audit warnings/parity/char counts, and record any new defect separately.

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

- `docs/tool-matrix.md:198`, `architecture/mcp.md:457`, and `docs/features.md:47-51`.
- `docs/test-inventory.md` suite counts; closure record, registry, addendum.
- Module ceilings: `src/mcp/projection.rs` stays at or below 1,600 lines/80 KB; the new module stays small; test files are not source ceilings.

## Acceptance criteria

1. For a dense grouped repo/research/security brief at the default 8,000-character budget where optional guidance alone pushes the response over budget, the response retains its primary `groups` (non-empty `returned_count`), removes optional guidance/telemetry first, sets `output_truncated: true`, and stays within budget.
2. When retained primary groups and protected truth arrays still exceed the budget, primary records are omitted only from the tail after optional guidance is gone, `returned_count`/`omitted_count` agree, and both the tool-shaped warning and typed `fetch_content_truncated` entry carry the same message within budget.
3. M084/M085 retained content, warning shape, counts, compact/standard/diagnostic behavior, and advertised bytes stay unchanged; pre-fix regressions fail, post-fix focused suites and `make check` exit 0, mutation fails its regression and restores byte-identically, and fresh r10 live probes show grouped briefs retain sources and the search-to-bundle chain succeeds.

## Stop conditions

- If optional pruning removes a protected M084 truth marker or structured evidence array, stop and reconcile the key order before proceeding.
- If the warning pair cannot fit after optional pruning and primary omission at the default budget, stop and record the residual rather than widening the budget or weakening the notice.
- If an existing M085 test can only pass by weakening its assertions, stop and re-derive a deterministic tighter fixture instead.
- If the fresh r10 trial finds a new defect, register a separate corrective plan.

## Required closure evidence

- Pre-fix failing regression logs, mutation logs with restored hashes, focused suite logs, canonical gate log ending `GATE_EXIT: 0`, measured test counts and module line counts, closure record, registry/addendum updates, planning-consistency log, and fresh r10 scenario/base/brief probes under `~/eggsearch-evidence/2026-12-18/agent-trial-r10/` carrying probe id, date, version, and egress class.
