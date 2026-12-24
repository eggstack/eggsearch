# M036 — Advertised-Property Coverage for Every Tool and a Self-Extending Cutoff-Basis Guard

Status: closed
Date: 2026-12-09
Owner: the advertised output-property contract for `fetch` and `web_search`, the `cutoff_basis` value-set guard, the shared 404 sentence pin, and the M035 criterion-3 scope sentence
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `2633354f580f2f0fad7f149d123afe48501a7db7` on `release/v0.4.5` (`eggsearch 0.4.5`) plus the uncommitted M035 corrective working tree (14 modified files, 2 untracked). Re-anchor to the M035 commit when it lands; the audited tree is the one the M035 closure record names.
Predecessor (closed, not reopened): M035 (closed 2026-12-09) in this subsystem. This plan corrects the residuals the 2026-12-09 audit of the M035 tree found; it does not reopen M035 or the milestones M035 corrected.
Registered by the 2026-12-09 audit of the M035 working tree, which re-read the gate decomposition in `~/eggsearch-evidence/2026-12-09/gate-closing-m035.log`, the live probe pair in `~/eggsearch-evidence/2026-12-09/m035/`, every M035 test body, and the M035 closure record.

Why `ready`: three bounded test or record changes and no product behavior. One adds two handler fixtures to an existing test, one derives an existing guard from source, and one strengthens two assertions. No product decision is outstanding, and the advertised surface must not move.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M036.
Audit evidence: the retained artifacts and code anchors below.

## Long-term requirements

- `plans/000-long-term-specification.md` §§1, 2, 7: a contract test whose name and record claim a universal property must enforce it for every advertised tool, and a documented value set that can drift from the code is a truth defect.
- `plans/001-terminology-and-domain-model.md` §§1, 3: the advertised contract and the handler output are one surface, and two routes for one failure keep one sentence.
- `plans/003-planning-process.md` §§2.5, 7, 9: retained observations are cited; corrective work is a new plan; the registry is the control surface.

## Applicable ADRs

- ADR-0006 (keyless deterministic retrieval). No retrieval change.
- ADR-0016 (bounded fetch and response economy). No envelope or budget change.
- ADR-0022 (nine advertised tools). The advertised set and the surface do not change.

## Primary class

Invariant.

## Current implementation evidence at the M035 tree

### A1 — the envelope contract test covers seven of the nine advertised tools

`tests/mcp_tool_contract.rs:1691` builds a `responses` vector of nine entries across seven tools (`repo_search`, `research_search`, `security_search`, `build_evidence_bundle`, `repo_map` three times, `provider_status`, `knowledge_brief`). The loop at `:1707` iterates `by_tool`, so a tool absent from that vector is never inspected.
`output_schema_for("fetch")` advertises 14 output properties (`src/mcp/output_schema.rs:32-51`) and `web_search` seven (`:140-152`). Neither tool appears in the vector.
Their envelopes are pinned elsewhere (`tests/batch_fetch_retrieval.rs`, `tests/mcp_projection.rs`), but no test compares either handler output with the advertised property map, so an advertised `fetch` or `web_search` property can be renamed away without this contract failing.
The M035 closure record criterion-3 row states the universal form: every advertised property is emitted by a fixture or carries an entry naming the emitting condition. At closure that sentence was enforced for seven tools.

### A2 — the cutoff-basis guard cannot see a new variant

`tool_matrix_names_every_cutoff_basis_value` (`tests/static_guards.rs:2975`) iterates a hardcoded array of the three current variants (`:2984-2988`) and serializes each with serde.
`CutoffBasis` has three variants (`src/core/knowledge_delta.rs:801-805`), and `as_str` (`:807-815`) is an exhaustive match, so adding a variant forces a code update. Nothing forces `docs/tool-matrix.md:13` or the guard to move: a fourth variant would leave the guard green while the matrix sentence goes stale.
The sibling guard `knowledge_brief_empty_state_vocabulary_matches_code` derives its value set from `src/meta/knowledge_delta/plan.rs` and pins the count with `assert_eq!(reasons.len(), 11)` (`tests/static_guards.rs:3024`). The cutoff-basis guard has neither property.

### A3 — the shared 404 sentence and the canonical host are pinned only in part

`repo_fetch_alias_and_fetch_repo_item_share_one_missing_locator_sentence` (`tests/repo_workflow.rs:5283`) asserts `contains(expected)` from `:5344` and an occurrence count at `:5349`-`:5362`. The expected substring begins at `repo locator`, so the `http_status: HTTP error: 404; ` prefix is pinned only by the retained probe files.
The shared helper canonicalises the host through `CodeHost::parse_alias` (`src/core/code_metadata.rs:35`), so a caller spelling such as `gh` renders `github`. The deleted private batch helper echoed the caller spelling, and no test pins the canonical rendering.

## Objective

1. Make the advertised-property contract enforce every advertised tool: each canonical tool has at least one fixture, and `fetch` and `web_search` are covered by fixtures or by entries that name the emitting condition.
2. Make the cutoff-basis guard code-derived, so a new `CutoffBasis` variant fails it without a manual edit.
3. Pin the complete shared 404 sentence and the canonical host rendering on both routes.
4. Correct the M035 criterion-3 sentence to state the seven-tool scope it enforced at closure, and record that this plan closes the residual.

## Non-goals

- Do not advertise, remove, rename, or deprecate any tool or alias. `tools/list` keeps exactly nine names.
- Do not change the advertised surface, any output schema, request schema, argument, provider, warning code, or error code.
- Do not change the `repo_fetch` request or response shape, its line-span selection, its `workspace://` path, or the batch envelope.
- Do not reopen M032, M033, M034, M035, or M078. Their verdicts stand.
- Do not add a network-dependent test; every fixture stays hermetic.

## Options considered

- **Extend the existing contract test to all nine tools (chosen).** Reuse the module existing `MockEngine` and httpmock patterns; add a `fetch` and a `web_search` fixture; iterate the canonical tool list rather than the fixture map.
- **Narrow the M035 criterion-3 sentence only (rejected).** It would make the record honest but leave the blind spot that let the M033 allow-list drift.
- **Derive the guard from the `as_str` arms (chosen).** Parse the `CutoffBasis` implementation in `src/core/knowledge_delta.rs`, assert the parsed count, and require each serialized value in the matrix sentence.
- **Add only a count assertion to the hardcoded array (rejected).** It catches a new variant only when someone remembers to bump the number.
- **Pin the full sentence and the host rendering (chosen).** Two assertions on an existing fixture, no new test.

## Invariants that cannot regress

- `tools/list` advertises exactly nine tools, and the full surface stays 36,299 bytes, SHA-256 `a7a863518e1ffe3fc9a01488e25951d44ff64c58afd09224ba61b7c755ac0892`, fingerprint `b6efee129a80ac32`.
- Every advertised output property of every canonical tool is emitted by a fixture or carries an entry naming the emitting condition, and every allow-list entry names an advertised property.
- The `repo_fetch` alias and the `fetch` repo item keep one shared 404 sentence and unchanged shapes.
- `docs/tool-matrix.md` names every `CutoffBasis` serialized value, and a new variant fails the guard.
- M035 keeps `Status: closed` and `GATE_EXIT: 0`, and contains no denial phrase the planning checker rejects.

## Expected production changes

- `tests/mcp_tool_contract.rs`: import `run_fetch` and `run_web_search`; add a hermetic `fetch` fixture and a `web_search` fixture; iterate the canonical tool list so every advertised tool is required to appear; keep the named-condition rule for properties no fixture emits.
- `tests/static_guards.rs`: derive the `CutoffBasis` value set from the `as_str` arms in `src/core/knowledge_delta.rs`, assert the expected count, and keep the sentence assertion.
- `tests/repo_workflow.rs`: assert the full shared sentence from `http_status: HTTP error: 404; ` and the canonical `github` rendering for a `gh` host spelling on both routes.
- `plans/closure/mcp-tool-surface/035-status.md`: correct the criterion-3 row to state the seven-tool scope at closure and cite this plan for the extension.
- No `src/` production change is expected. If a fixture cannot emit an advertised property without one, stop and record the conflict.

## Migration and compatibility

Test-only and record-only. The advertised surface, every handler shape, and every error message are unchanged. The M033 ratchets stay at `full_bytes <= 36_311`, `total <= 36_301`, and `search_total <= 14_380`.

## Ordered work packages

1. **WP1 — Advertised-property coverage.** Iterate all nine canonical tools in `advertised_properties_are_emitted_or_explicitly_conditional`; add the `fetch` and `web_search` fixtures; keep the two anti-drift assertions.
2. **WP2 — Self-extending cutoff-basis guard.** Parse the value set from source, assert the count, and require every value in the matrix sentence.
3. **WP3 — Shared sentence pin.** Assert the full 404 sentence and the canonical host rendering on the alias and the batch route.
4. **WP4 — Record correction and verification.** Correct the M035 criterion-3 sentence, run the focused suites and the surface measurement, then write the closure record and update the registry and addendum rows.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test repo_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-trial: not required, because no product behavior changes. The retained M035 probe pair stays the reference for the shared sentence, and WP3 pins the same text inside the gate.

## Static guards and docs to update

- `tests/mcp_schema_slimming.rs` pins the surface; it must not move.
- `tests/mcp_tool_contract.rs` owns the envelope contract and the new fixtures.
- `tests/static_guards.rs` owns the code-derived value-set guard.
- `plans/closure/mcp-tool-surface/035-status.md` carries the corrected criterion-3 sentence.
- `docs/test-inventory.md` only if a suite count changes.

## Acceptance criteria

1. `advertised_properties_are_emitted_or_explicitly_conditional` iterates every canonical tool, fails when a tool has no fixture, and every advertised property of `fetch` and `web_search` is emitted by a fixture or carries an entry naming its emitting condition.
2. No allow-list entry names a non-advertised property or one a fixture already emits.
3. `tool_matrix_names_every_cutoff_basis_value` derives its value set from `CutoffBasis::as_str`, asserts the variant count, and fails when a variant is added without a matrix update.
4. The alias and the batch route pin the same complete sentence, including the `http_status: HTTP error: 404; ` prefix and the canonical `github` rendering for a `gh` host.
5. The M035 criterion-3 sentence states the seven-tool scope it enforced at closure and cites M036 for the extension, while M035 keeps `Status: closed` and `GATE_EXIT: 0`.
6. `make check` exits 0, the advertised surface does not move, and the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If a `fetch` or `web_search` fixture cannot emit an advertised property without network or a production change, stop and record the conflict rather than weakening the per-tool requirement.
- If deriving the value set from source needs a parser that cannot distinguish the `CutoffBasis` implementation from the other `as_str` implementations in the same file, stop and record the conflict rather than reverting to a hardcoded list.
- If correcting the M035 sentence would change its closure verdict, stop. This plan corrects a statement, not a verdict.
- Do not raise a surface ceiling to accommodate a change.

## Required closure evidence

- Focused suite results and the `make check` log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/<date>/m036/`.
- Advertised-surface measurement (bytes, SHA-256, fingerprint), unchanged.
- `plans/closure/mcp-tool-surface/036-status.md`, plus the registry and addendum updates and the corrected M035 sentence.
