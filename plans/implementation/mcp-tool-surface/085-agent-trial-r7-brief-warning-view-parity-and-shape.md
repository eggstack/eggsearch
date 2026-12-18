# M085 — Agent-trial r7 brief budget warning view parity and search-tool warning shape

Status: closed
Date: 2026-12-17
Owner: brief omission warning view agreement, warning headroom priority, and search-tool warning shape
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `fed6587` on `release/v0.4.5` (`eggsearch 0.4.5`), M084 implementation landed, working tree clean
Predecessor (corrective to M084, closure recorded in the same pass as `plans/closure/mcp-tool-surface/084-status.md`): M084 (`plans/implementation/mcp-tool-surface/084-agent-trial-r6-brief-projection-content-and-accounting-truth.md`), plus closed M012/M014 (brief projection, omission notice, and 512-character notice reserve), closed M008/M052/M056/M079/M082 (warning views, structured warning identity and typed classification), and closed M010/M036 (explicit request fidelity and readable-text measure). Registered from the r7 live audit run during M084 WP6.
Registered by: the 2026-12-17 agent trial r7 audit against `fed6587`; retained evidence is under `~/eggsearch-evidence/2026-12-17/agent-trial-r7/` and the audit summary is `~/eggsearch-evidence/2026-12-17/m084/live-r7-audit.txt`.

Why ready and not proposed: all findings are fixed by already documented contracts. `architecture/mcp.md:453` states that the `warnings` and `structured_warnings` views name the same facts, and the four search tools plus `repo_map` publish top-level `warnings` as `{provider_id, message}` objects with `_system` for tool-generated warnings; `docs/tool-matrix.md:176` repeats the object shape and the `fetch`-family string shape; `docs/tool-matrix.md:198` and `architecture/mcp.md:457` state that an omission warning stays inside the brief budget; `CHANGELOG.md:116` records the 512-character notice reserve and the typed `fetch_content_truncated` entry; and the archived brief-budget contract (`plans/archive/implementation/standalone-mcp-local-inference/002-brief-evidence-and-output-budgets.md:43`) requires reserved space for status and critical warnings ahead of optional next actions and telemetry. No policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M085.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: an agent must receive the evidence the request asked for, and each flag and count must state its actual meaning.
- `plans/001-terminology-and-domain-model.md` §§1, 3: `warnings`, `structured_warnings`, `returned_count`, `omitted_count`, `output_truncated`, and `response_detail: brief` keep their stated meanings across tools.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. Brief budget omission warnings no longer publish the same fact on both warning views when retained structured evidence leaves tight headroom, and brief budget warnings for the search tools and `repo_map` violate the documented warning-object shape.

## Current implementation evidence at `fed6587`

### D1 — over-budget grouped-search brief drops the typed `fetch_content_truncated` twin

- In the r7 audit, three of five over-budget grouped-search brief probes keep the string `brief budget ...` warning in `warnings` but lack the typed `fetch_content_truncated` entry in `structured_warnings`:
  - `~/eggsearch-evidence/2026-12-17/agent-trial-r7/edge-brief-all-probes/security_search_brief.json`: response 7,799 chars against the 8,000-char budget, `returned_count: 0`, `omitted_count: 2`, `output_truncated: true`, string warning `brief budget 8000 chars omitted 2 item(s) after clipping; first: General Context`, structured codes only `request_deadline_exceeded`, `provider_failed`, `generic_context_untrusted`.
  - `~/eggsearch-evidence/2026-12-17/agent-trial-r7/edge-brief-rs-probes/research_search_brief_claims.json`: response 7,944 chars, `returned_count: 0`, `omitted_count: 3`, `output_truncated: true`, string warning `brief budget 8000 omitted 3`, structured codes only `provider_failed`, `request_deadline_exceeded`, `generic_context_untrusted`.
  - `~/eggsearch-evidence/2026-12-17/agent-trial-r7/edge-brief-search-probes/repo_search_brief.json`: response 7,875 chars, `returned_count: 0`, `omitted_count: 4`, `output_truncated: true`, string warning `brief budget 8000 chars omitted 4 item(s) after clipping; first: Other`, structured codes only the seven producer facts and no `fetch_content_truncated`.
- The r6 baseline probes for the same three requests each carried `fetch_content_truncated` in `structured_warnings` (`~/eggsearch-evidence/2026-12-17/agent-trial-r6/edge-brief-all-probes/security_search_brief.json`, `edge-brief-rs-probes/research_search_brief_claims.json`, and `edge-brief-search-probes/repo_search_brief.json`). The two r7 grouped brief probes with more headroom (`edge-brief-search-probes/research_search_brief.json` at 7,495 chars and `edge-brief-rs-probes/security_search_brief_kev.json` at 7,826 chars) still carry the typed entry.
- `src/mcp/projection.rs:663-708` `push_brief_warning` pushes the string warning when it fits, then measures the serialized structured warning entry and skips it when `brief_serialized_chars(value) + cost + 1 > max_chars`. `project_brief` (`src/mcp/projection.rs:330-490`) computes the omission notice only after the removal loop, which stops at the 512-character reserve target only while a removable primary record remains; once M084 retains top-level `claims` or `vulnerabilities` beside the emptied `groups` array, the removal loop has nothing left to remove, the response sits between `max_chars - 512` and `max_chars`, and the typed entry no longer fits while the shorter string still does. The response keeps large optional `next_actions`, `suggested_fetches`, and `excerpt_economy` keys while the warning loses its machine-readable twin.
- `tests/mcp_projection.rs:2010-2055` asserts the typed `fetch_content_truncated` entry only for a 40-item fetch envelope where the 512-character reserve is reachable, and `brief_repo_map_preserves_entries_identity_and_counts` (`tests/mcp_projection.rs:2990-3090`) asserts it only when the removable `entries` array is present. No test covers a grouped-search brief where retained non-removable evidence arrays exhaust the reserve headroom.

### D2 — search-tool and `repo_map` brief budget warnings use the wrong warning shape

- All five r7 grouped brief probes append the budget warning as a bare JSON string to `warnings` beside object entries; for example `edge-brief-all-probes/security_search_brief.json` has `warnings: [{"message":"...","provider_id":"_system"}, ..., "brief budget 8000 chars omitted 2 item(s) after clipping; first: General Context"]`. The r6 probes had the same mixed shape.
- `architecture/mcp.md:453` and `docs/tool-matrix.md:176` state that `web_search`, `repo_search`, `research_search`, `security_search`, and `repo_map` publish top-level `warnings` as `{provider_id, message}` objects, with `_system` for tool-generated warnings, while the `fetch` family keeps string warnings. `push_brief_warning` unconditionally pushes `serde_json::Value::String(message)`, so brief omission warnings on grouped search tools and `repo_map` break the documented shape and mix strings into an object array.
- Existing brief-budget tests assert the budget warning as a string only on the `fetch` family (`tests/mcp_projection.rs:2035`), so the search-side shape gap was never exercised.

### D3 — why earlier verification did not catch D1 and D2

- M084's live probes and regressions verified the newly retained structured content and typed warning presence only where the response had ample headroom (fetch, repo_map, and the two larger-headroom grouped probes); the three tight grouped probes lost the typed twin because M084 enlarged the retained evidence within a fixed budget.
- The r6/r7 parity script compared `is_error` and `model_resolution`, not warning-view agreement or warning shape, so D1 and D2 survived the M084 parity gate.
- Warning-shape tests cover producer warnings on search tools and fetch-family brief warnings; none asserted the shape of a brief-budget warning on a search tool or `repo_map`.

### Reviewed observation — grouped brief `returned_count` counts the primary collection

- r7 grouped briefs report `returned_count: 0` with `omitted_count: 2-3` while retaining two `claims` or `vulnerabilities` records. The r6 baseline already counted only the primary collection (`groups`) while retaining two `vulnerabilities` beside a retained group (`returned_count: 1` at `agent-trial-r6/edge-brief-all-probes/security_search_brief.json`), and M084 explicitly excludes changing omission accounting order for existing primary arrays. This is existing primary-collection accounting, not a new defect; M085 documents the primary-collection meaning in `docs/tool-matrix.md` and `architecture/mcp.md` without changing the count values or which array is removed.

## Objective

1. Give `push_brief_warning` a tool-aware warning shape: for `web_search`, `repo_search`, `research_search`, `security_search`, and `repo_map` the budget warning is appended to `warnings` as `{"provider_id":"_system","message":<message>}`; for `fetch` and `batch_fetch` it stays a string. The typed `fetch_content_truncated` entry and the existing warning dedupe behavior stay unchanged.
2. Prioritize the omission notice headroom over optional guidance and telemetry so both warning views carry the omission fact within `brief_max_chars`: when an omission warning is due, try the full notice and its typed twin; if the pair does not fit, shorten the notice message and, if still too large, remove optional keys from a bounded least-critical list (`excerpt_economy`, `suggested_fetches`, `next_actions`, then the existing optional list) until the string warning and typed `fetch_content_truncated` entry fit, marking `output_truncated: true`. A string-only notice remains a last-resort fallback only when no optional key remains and the pair still cannot fit at an extremely small configured budget.
3. Keep the response within `brief_max_chars`, keep every M084 retained brief field and truth marker (never remove `capability_summary`, `projection_excerpts_trimmed`, `derived_intent`, `resolved_hints_summary`, `trust_markers`, `retrieval_status`, or structured evidence arrays ahead of the notice), and keep `returned_count`/`omitted_count` primary-collection accounting unchanged.
4. Document in `docs/tool-matrix.md` and `architecture/mcp.md` that search-tool and `repo_map` brief budget warnings use the `{provider_id: "_system", message}` shape, that warnings are prioritized over optional guidance, and that brief `returned_count`/`omitted_count` count the primary record collection (`results`, `groups`, or `entries`) while retained evidence arrays are reported separately.

## Non-goals

- Do not change tool names, aliases, request/response schemas, advertised descriptions, providers, warning codes, config keys, default budgets, or the diagnostic/compact/standard projections; no advertised-surface re-pin is expected.
- Do not change primary-array selection, omission-accounting order, `returned_count`/`omitted_count` values, or which array is removed for existing tools.
- Do not remove M084-retained content or truth markers to make room for the warning; optional removal is limited to the existing optional guidance/telemetry keys and only when the notice pair needs the room.
- Do not change the `fetch` family string warning shape, its typed warning conversion, the omission warning wording, or M012/M014's 512-character reserve behavior beyond using it correctly.
- Do not add a fixture, warning code, tool, alias, provider, config key, or dependency; do not edit closed plans or closure records.

## Invariants that cannot regress

- Whenever a brief response counts an omitted record and emits a `brief budget ...` warning, a `fetch_content_truncated` entry is present in `structured_warnings` unless no optional guidance remains and the typed entry still cannot fit within the configured budget; the string and typed warning carry the same message. In the ordinary default-budget grouped-search case where `next_actions`/`suggested_fetches`/`excerpt_economy` exist, both views are present.
- For `web_search`, `repo_search`, `research_search`, `security_search`, and `repo_map`, every `warnings` entry including the brief budget warning is a `{provider_id, message}` object; for `fetch`/`batch_fetch`, budget warnings stay strings.
- The response serialized character count stays at or below `brief_max_chars` (except the pre-existing bounded floor behavior when even an empty payload cannot fit), and `output_truncated: true` accompanies any optional removal or notice shortening.
- M084-retained fields and markers stay present in the r7/r8 brief probes unless the response cannot fit them before the optional list (§Non-goals); fetch char/telemetry accounting, repo_map entry accounting, research/security evidence, document handling, and warning dedupe stay unchanged.
- Compact/standard/diagnostic bytes and all existing projection tests stay unchanged; `cargo fmt --check`, focused suites, and `make check` exit 0; edited source files stay at or below 1,600 lines and 80 KB.

## Expected production changes

- `src/mcp/projection.rs`: tool-aware budget-warning shape in `push_brief_warning`; notice fitting helper that computes the string+typed cost, tries full then short notice, and drops optional keys from a bounded list until the pair fits; thread the tool name into the notice path; keep counts and `output_truncated` recomputation accurate.
- `tests/mcp_projection.rs`: pre-fix regressions for grouped research/security/repo brief tight-budget warning view parity and shape, repo_map budget warning object shape, fetch-family string shape unchanged, and optional-key removal before dropping the typed warning.
- `docs/tool-matrix.md`, `architecture/mcp.md`: document the search/repo_map budget-warning object shape, warning priority over optional guidance, and primary-collection count meaning for grouped briefs.
- `docs/test-inventory.md`, `plans/closure/mcp-tool-surface/085-status.md`, `plans/closure/mcp-tool-surface/084-status.md`, `plans/registry.md`, `plans/subsystems/mcp-tool-surface-corrective-addendum.md`.

## Migration and compatibility

No request or response schema changes, no advertised bytes change. Brief budget warnings on search tools and `repo_map` change from bare strings to the already documented `{provider_id, message}` objects; string-warning consumers of those tools already read `warnings[].message` per `docs/tool-matrix.md:176`. Tight-budget grouped briefs may drop optional `excerpt_economy`/`suggested_fetches`/`next_actions` before dropping the typed `fetch_content_truncated` entry, staying within budget and preserving both warning views. Counts and retained evidence are unchanged in value. No config migration, provider change, or new fixture is needed.

## Ordered work packages

1. **WP1 — Regress.** Add the M085 regression tests; on the pre-fix tree confirm each fails for the recorded reason and retain logs under `~/eggsearch-evidence/2026-12-17/m085/`.
2. **WP2 — Warning shape and headroom.** Implement tool-aware `push_brief_warning` shape and notice-headroom fitting/optional-key priority in `src/mcp/projection.rs`.
3. **WP3 — Docs.** Update `docs/tool-matrix.md` and `architecture/mcp.md` for warning shape, warning priority, and primary-collection counts.
4. **WP4 — Focused suites.** Run `mcp_projection`, `mcp_tools`, `static_guards`, `mcp_tool_contract`, `mcp_schema_slimming`, `docs_tool_names`, `batch_fetch_retrieval`, and `cargo fmt --check`.
5. **WP5 — Mutation.** Revert each fix category in turn (warning object shape, notice typed twin/optional-key priority, message downgrade), confirm the matching regression fails, restore byte-identically, and retain hashes and logs.
6. **WP6 — Live re-run.** Build the fixed binary and run the fresh r8 base trial, operator trial, and supplementary brief probes under `~/eggsearch-evidence/2026-12-17/agent-trial-r8/`; verify M084 fixes and M085 warning shape/parity live, r6/r7 baseline parity for probe errors and `model_resolution`, and no new live defect; audit the r8 brief matrix.
7. **WP7 — Verify, document, record.** Update docs/test inventory, run the canonical gate, write the closure records for M084 and M085, flip plan/registry/addendum statuses, verify planning consistency, commit as work progresses, and run a closing gate on the closed tree.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_projection
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test batch_fetch_retrieval
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tools
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_schema_slimming
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_tool_names
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo fmt --check
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `docs/tool-matrix.md:176` warning shape note and `:198` brief paragraph; `architecture/mcp.md:453-465` warning views and brief bullet.
- `docs/test-inventory.md` suite counts, focus sentences, and measured totals; closure records, registry, addendum.
- Module ratchets: `src/mcp/projection.rs` stays at or below 1,600 lines and 80 KB; test files are not source ceilings.

## Acceptance criteria

1. On a tight-budget grouped research, security, or repo brief where retained evidence arrays leave the response between `brief_max_chars - 512` and `brief_max_chars`, an omission warning is published with both the string `brief budget ...` entry and a matching typed `fetch_content_truncated` entry in `structured_warnings`, within budget, with `output_truncated: true` and unchanged counts; optional guidance/telemetry is removed ahead of the typed warning.
2. The budget warning on `web_search`, `repo_search`, `research_search`, `security_search`, and `repo_map` is a `{provider_id: "_system", message}` object; on `fetch`/`batch_fetch` it remains a string; warning dedupe and structured warning conversion are unchanged.
3. M084-retained structured content and truth markers stay present in the r8 live brief probes; `returned_count`/`omitted_count` keep primary-collection semantics and the docs state it; compact/standard/diagnostic behavior and existing projection tests stay unchanged.
4. Pre-fix regressions fail, post-fix focused suites and `make check` exit 0, each mutation fails its regression and restores byte-identically, and fresh r8 base/operator/supplementary brief trials show the M084 and M085 fixes live with r6/r7 error and model-resolution parity and no new live defect.

## Stop conditions

- If optional-key removal for notice headroom drops a retained M084 truth marker or structured evidence array, stop and reconcile the removal order before proceeding.
- If the warning pair cannot fit even after shortening and optional removal at the default budget, stop and record the residual rather than widening `brief_max_chars` silently.
- If warning-shape changes alter compact/standard/diagnostic bytes or any existing warning-view test beyond expected brief output, stop and record the conflict.
- If the r8 live audit finds a new defect, register it as a separate corrective plan rather than folding it into M085.

## Required closure evidence

- Pre-fix failing regression logs, mutation logs with restored file hashes, focused suite logs, canonical gate log ending in `GATE_EXIT: 0`, measured test counts, closure records for M084 and M085, registry/addendum updates, planning consistency log.
- Fresh post-fix r8 base, operator, and supplementary brief trials under `~/eggsearch-evidence/2026-12-17/agent-trial-r8/`, each probe JSON carrying probe id, date, version, and egress class, with r6/r7 baselines retained unchanged, plus an r6/r7/r8 parity and fix verification summary.
