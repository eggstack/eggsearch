# M035 — Post-Closure Audit Residuals: Alias Error Parity, Cutoff-Basis Vocabulary, Contract Coverage, and Record Truth

Status: closed
Date: 2026-12-09
Owner: the compatibility-alias 404 message, the `cutoff_basis` value set in the tool matrix, the M033 output-envelope contract test, and three record statements
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `2633354f580f2f0fad7f149d123afe48501a7db7` on `release/v0.4.5` (`eggsearch 0.4.5`).
Predecessor (closed, not reopened): M032, M033, and M034 (closed 2026-12-09) in this subsystem, and M078 (closed 2026-12-09) in agentic retrieval integrity. This plan corrects residuals those closures leave open; it does not reopen their acceptances.
Registered by the 2026-12-09 post-closure audit of `2633354`. The audit re-derived the gate decomposition from `~/eggsearch-evidence/2026-12-09/gate-closing-m032-m034-m078-closed.log`, compared every M034 repair probe with its `trial-r11` baseline, and traced the alias 404 path end to end. The artifacts it re-read are retained under `~/eggsearch-evidence/2026-12-09/m032/`, `m033/`, `m034/`, `m078/`, and `trial-r11/`.

Why `ready`: four bounded corrections. Two are documentation or record statements, one is a message-parity change behind an existing helper, and one is a test-fixture addition. The alias is already documented as an unadvertised compatibility surface, so the scope is parity rather than a new frontend, and no product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M035.
Audit evidence: the retained artifacts named on line 9 and the code anchors below.

## Long-term requirements

- `plans/000-long-term-specification.md` §§1, 2, 7: a documented value set that omits a value the code emits is a truth defect, and a recorded gate state must match the retained log.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a compatibility surface and a canonical surface are different states; the alias must not fork user-facing behavior where the two overlap.
- `plans/003-planning-process.md` §§2.5, 7, 9: live observations are retained and cited; corrective work is a new plan; the registry is the control surface.

## Applicable ADRs

- ADR-0006 (keyless deterministic retrieval). No retrieval change.
- ADR-0016 (bounded fetch and response economy). The alias message stays inside the same item envelope.
- ADR-0022 (nine advertised tools). The alias set and the advertised surface do not change.

## Primary class

Invariant.

## Current implementation evidence at `2633354`

### A1 — the tool matrix omits `caller_override`

`docs/tool-matrix.md:13` states that `model_resolution` adds `cutoff_basis` (`published` or `derived`).
M032 added `CutoffBasis::CallerOverride` (`src/core/knowledge_delta.rs:798-814`, with `as_str` in the same block) and set it in `parse_caller_override` (`:1287`).
Retained probe `~/eggsearch-evidence/2026-12-09/m032/kb-override.json` reports `model_resolution.cutoff_basis: "caller_override"`, `origin: "caller_override"`, `confidence: "unknown"`, and `provider_official: false`.
No test compares the matrix sentence with the serialized value set, so the omission survived the M032 gate.

### A2 — the `repo_fetch` alias returns the bare 404

- `repo_fetch_error_with_locator` (`src/mcp/tools/batch_fetch_item.rs:36-56`) has one call site, `:274`.
- `repo_fetch` is a compatibility alias: registered at `src/mcp/server.rs:240` with its handler at `:794-810`, absent from `tools/list` (the retained `trial-r11/tools-list.json` carries exactly nine names: `build_evidence_bundle`, `fetch`, `knowledge_brief`, `provider_status`, `repo_map`, `repo_search`, `research_search`, `security_search`, and `web_search`), and documented as unadvertised at `architecture/mcp.md:6,232-238` and `skills/eggsearch-mcp/SKILL.md:40`.
- The remote path calls `challenge_replay::fetch_with_challenge_replay` (`src/mcp/tools/repo_fetch.rs:419-424`), which propagates `FetchError::HttpStatus` from `src/fetch/client.rs:568-576` (message `src/fetch/types.rs:46`), and formats the failure at `:678` as `{code}: {error}`.
- Result: a missing path through the alias reports `http_status: HTTP error: 404` with no locator and no discovery step, while the same path through a `fetch` repo item names `github:tokio-rs/axum@default-ref:src/lib.rs` and `repo_map` (retained `~/eggsearch-evidence/2026-12-09/m034/fetch-repo-matchtext.json`).
- This is a code-path trace, not a retained live observation. The live alias probe is required closure evidence (WP5); do not cite the alias message as observed until it is retained.

### A3 — the output-envelope contract test allow-lists unexercised properties

`advertised_properties_are_emitted_or_explicitly_conditional` (`tests/mcp_tool_contract.rs`) accepts an advertised property when the minimal fixture emits it or when it appears in a hand-written `conditional_properties` list.
The list carries all five `repo_map` informational properties (`entries`, `important_files`, `projection_entries_truncated`, `commit_sha`, and `tree_sha`) because the fixture is a non-git temporary directory, and it carries `("repo_search", "retrieval_status")` although that property is not advertised at all.
There is no live false claim: `projection_entries_truncated` is emitted by `project_repo_map` (`src/mcp/projection.rs:1306-1341`) and `entries` is pinned at `tests/repo_workflow.rs:5335`. The gap is coverage: the test cannot fail if an allow-listed advertised name is renamed away.

### A4 — two closed records state completed work as outstanding

- `plans/closure/mcp-tool-surface/034-status.md:19` states that the canonical gate and live re-trial `remain pending`; the Gate result section of the same record records `GATE_EXIT: 0` on the merged tree.
- `plans/closure/mcp-tool-surface/034-status.md:69` states that no release-note update was made; `CHANGELOG.md` now carries the addressed-window entry.
- `plans/closure/agentic-retrieval-integrity/078-status.md:87` records `packaging/check-planning-consistency.py` as `Not run`; the closing gate reports `planning-consistency: ok`.

### A5 — two current-tense surface figures under `[Unreleased]`

`CHANGELOG.md:59` states that the measured `tools/list` surface `is` 34,051 bytes, and `CHANGELOG.md:82` states that it `is` re-pinned at 36,299 bytes. Both are present tense in an unreleased block, so one release note renders two current figures for one surface.

## Objective

1. Name every `cutoff_basis` value the code emits in the tool matrix, and pin the sentence against the enum.
2. Give the alias the same 404 locator and discovery sentence as the canonical `fetch` repo item, from one shared function, without changing the alias request or response shape.
3. Make the contract test prove an emitted or named condition for every advertised property, and remove the non-advertised entry.
4. Make the two closed records and the unreleased notes state what the retained evidence shows.

## Non-goals

- Do not advertise, remove, rename, or deprecate any alias. `tools/list` keeps exactly nine names.
- Do not change the `repo_fetch` request or response shape, its line-span selection, or its `workspace://` path, and do not merge or delegate it to `fetch`.
- Do not change any acceptance rule, error code, warning code, or the advertised surface.
- Do not reopen M032, M033, M034, or M078. Their verdicts stand; this plan corrects only the residuals above.
- Do not add a tool, argument, warning code, or response property.

## Options considered

- **Alias parity through one shared helper (chosen).** Move the locator decoration into one shared sibling function and call it from the batch item path and the alias. The alias keeps its arguments and envelope; only the 404 message matches.
- **Delegate the alias to the `fetch` repo item (rejected).** It would change `RepoFetchArgs` and `RepoFetchResponse` and the line-span and `workspace://` behavior the alias exists to preserve.
- **Leave the alias message as legacy (rejected).** The alias is callable, and M034 already changed the canonical message, so two different 404 sentences for one failure is a fork rather than compatibility.

## Invariants that cannot regress

- `tools/list` advertises exactly nine tools, and the full surface stays 36,299 bytes, SHA-256 `a7a863518e1ffe3fc9a01488e25951d44ff64c58afd09224ba61b7c755ac0892`, fingerprint `b6efee129a80ac32`.
- The `repo_fetch` request and response shapes, line-span selection, and `workspace://` path are unchanged.
- A 404 from either route names the forge, `owner/repo@ref:path`, and `repo_map`.
- Every advertised output property is emitted by a fixture or carries a named emitting condition, and no allowlist entry names a non-advertised property.
- Closed records keep `Status: closed` and `GATE_EXIT: 0`, and contain no denial phrase the planning checker rejects.

## Expected production changes

- `src/mcp/tools/common.rs` (or the shared sibling the implementation selects): the locator decoration as one `pub(crate)` function taking the error, the host, and the target. The module is 1,315 lines, under the 1,600-line ceiling, so it has room.
- `src/mcp/tools/batch_fetch_item.rs`: call the shared function instead of the private copy.
- `src/mcp/tools/repo_fetch.rs`: apply the shared function in the remote error arm at `:678`.
- `docs/tool-matrix.md:13`: add `caller_override` to the value set.
- `architecture/mcp.md:238`: state that aliases do not change error-message decoration where they overlap the canonical tool.
- `tests/mcp_tool_contract.rs`: remove the non-advertised entry, add a mocked-forge `repo_map` fixture that emits `entries`, `important_files`, `commit_sha`, and `tree_sha`, add a `compact` fixture with more than 50 entries for `projection_entries_truncated` (`project_repo_map` truncates at 50), and require each remaining entry to name its emitting condition.
- `tests/mcp_tool_contract.rs` or `tests/static_guards.rs`: a guard that the tool matrix names every `CutoffBasis` serialized value.
- `plans/closure/mcp-tool-surface/034-status.md` and `plans/closure/agentic-retrieval-integrity/078-status.md`: correct the three statements.
- `CHANGELOG.md:59`: historicize the 34,051-byte measurement.

## Migration and compatibility

The alias change is message-only: no shape, code, or surface movement. The remaining changes are documentation, records, and tests. The advertised surface does not move, so the M033 ratchets stay at `full_bytes <= 36_311`, `total <= 36_301`, and `search_total <= 14_380`.

## Ordered work packages

1. **WP1 — Alias 404 parity.** Share the helper, call it from both routes, and test both messages for equality on a mocked 404.
2. **WP2 — Cutoff-basis vocabulary.** Correct the matrix sentence and add the value-set guard.
3. **WP3 — Contract coverage.** Add the fixtures, remove the dead entry, and require a named condition per entry.
4. **WP4 — Record and release-note truth.** Correct the two records and the unreleased sentence.
5. **WP5 — Verification and closure.** Focused suites, the live alias-versus-`fetch` 404 probe pair, the surface measurement, `make check`, the closure record, and the registry and addendum updates.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test repo_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-trial: `repo_fetch` and a `fetch` repo item, both on `tokio-rs/axum` path `src/lib.rs`, captured under `~/eggsearch-evidence/2026-12-09/m035/` with one JSON per probe.

## Static guards and docs to update

- `tests/mcp_schema_slimming.rs` pins the surface; it must not move.
- `tests/mcp_tool_contract.rs` owns the envelope contract and the new fixtures.
- `tests/static_guards.rs` if the matrix guard lives there.
- `docs/tool-matrix.md`, `architecture/mcp.md`, `CHANGELOG.md`.
- `docs/test-inventory.md` if a suite count changes.

## Acceptance criteria

1. `docs/tool-matrix.md` names `published`, `derived`, and `caller_override`, and a test fails when a `CutoffBasis` serialized value is absent from the sentence.
2. A missing-path `repo_fetch` and a `fetch` repo item produce the same locator and `repo_map` sentence from one function; the alias keeps its request and response shape, its line-span behavior, and its `workspace://` path; the advertised surface does not move.
3. The contract test has no allowlist entry for a non-advertised property, and every advertised property is either emitted by a fixture or carries an entry that names the emitting condition; the `repo_map` fixtures emit `entries`, `important_files`, `commit_sha`, `tree_sha`, and `projection_entries_truncated`.
4. `034-status.md` and `078-status.md` no longer state the gate, the re-trial, or the planning check as pending or unrun, and `planning-consistency` passes.
5. `[Unreleased]` carries one current-tense surface figure, 36,299 bytes.
6. `make check` exits 0; the closure record, the registry row, and the addendum row read `closed`.

## Stop conditions

- If the shared helper cannot serve both callers without changing the alias shape or the batch item envelope, stop and record the conflict rather than duplicating the string.
- If the `repo_map` fixture cannot emit entries without a live forge, use the existing httpmock fixture pattern in `tests/repo_workflow.rs:5300-5345`; do not weaken the allowlist rule.
- If correcting a record would change its closure verdict (status or `GATE_EXIT`), stop. This plan corrects statements, not verdicts.
- Do not raise a surface ceiling to accommodate a change.

## Required closure evidence

- Live `repo_fetch` and `fetch` repo-item 404 probes under `~/eggsearch-evidence/2026-12-09/m035/`, one JSON per probe with probe identifier, date, version, commit, and egress class.
- `make check` log with `GATE_EXIT: 0`.
- Advertised-surface measurement (bytes, SHA-256, fingerprint), unchanged.
- `plans/closure/mcp-tool-surface/035-status.md`, plus the registry and addendum updates.
