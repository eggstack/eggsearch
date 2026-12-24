# M041 — `web_search` `$ref` Knobs Have No Property-Site Description, and the Description Guard Does Not See Them

Status: closed
Date: 2026-12-09
Owner: the advertised property-site descriptions of `web_search`'s `freshness`, `intent`, and `safe_search`, and the guard that claims to enforce request-surface descriptions
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `1613907d0a9adfe810fc7d3d63175ab6b47a3685` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree, binary `target/debug/eggsearch`
Predecessor (closed, not reopened): M011 (descriptions and unknown fields), M013 (schema descriptions), M020 (wording and exemption documentation), M033/M036 (advertised-contract coverage). This plan corrects two residuals those milestones left; it does not reopen them.
Registered by the 2026-12-09 agent trial r12 against `1613907`, retained at `~/eggsearch-evidence/2026-12-09/agent-trial-r12/`. Probe: the `tools/list` capture under `upstream/` in that directory, plus `ws_basic`, `ws_rich`.

Why `ready`: three property-site strings and one guard, both bounded, with an existing measured description budget and an existing ratchet to measure against. No product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M041.

## Long-term requirements

- `plans/000-long-term-specification.md` §§2, 7: an agent reading `tools/list` alone must be able to tell what a knob accepts and which knob to use; a guard whose name claims a universal property must enforce it universally.
- `plans/001-terminology-and-domain-model.md` §§1, 3: the advertised contract is the interface. A description that exists only three levels away in `$defs` is not at the interface.
- `plans/003-planning-process.md` §§2.5, 7: retained observations are cited; corrective work is a new plan.

## Applicable ADRs

- ADR-0006 (Keyless Metasearch and Deterministic Retrieval with Optional Extraction): the request knobs are the retrieval interface.
- ADR-0022 (Nine-Tool Surface After Repository-Read Consolidation): no surface change beyond description bytes.
- ADR-0016 (Unified Fetch Discovery and Legacy Alias Compatibility): `response_detail` and the fetch properties already covered by the guard stay untouched.

## Primary class

Polish, on the correctness boundary of the advertised contract. No behaviour changes.

## Current implementation evidence at `1613907`

### A1 — three `web_search` properties carry no property-site description

Every advertised top-level property of the other eight tools has a description. In `web_search`, three of twelve do not:

```json
"freshness":   {"anyOf": [{"$ref": "#/$defs/Freshness"},   {"type": "null"}], "default": null}
"intent":      {"anyOf": [{"$ref": "#/$defs/SearchIntent"},{"type": "null"}], "default": null}
"safe_search": {"anyOf": [{"$ref": "#/$defs/SafeSearch"},  {"type": "null"}], "default": null}
```

The sibling knob of the same shape does carry one:

```json
"date_range": {..., "description": "Exact date range (YYYY-MM-DD start/end). Exclusive with non-any freshness."}
```

The `$defs` entries do carry full descriptions and `oneOf` consts (for example `Freshness`: `"Best-effort recency hint; unsupported providers ignore it."`). So the words exist; they are absent at the property the agent reads, and `date_range` names `freshness` in its own description while `freshness` itself says nothing. A client that flattens `$ref`s, or an agent reading only the property entry, loses the meaning and the accepted values.

`freshness` and `date_range` are also mutually exclusive by contract (`date_range` says so; `freshness` does not), so the pair currently explains the exclusion in one direction only.

### A2 — the description guard's name claims more than it enforces

`request_surface_properties_have_nonempty_descriptions` (`tests/mcp_schema_slimming.rs:355`) iterates a hardcoded array of nine `fetch` properties, then checks `response_detail` across five tools. It never inspects `web_search`'s other properties, so the three gaps in A1 sit behind a green guard whose name says "request surface properties".

This is the same shape of defect M036 corrected for the envelope contract (a test claiming a universal property while covering a subset), in a different test file. It is also why A1 could persist through M011, M013, and M033.

### A3 — the description budget is real and already measured

`tests/mcp_schema_slimming.rs` pins `full_bytes == 36_299` (`:647`), allows `full_bytes <= 36_311` (`:653`), `search_total <= 14_380` (`:676`), and a total ceiling (`:689`). The M011 measurement and the M033 ratchets are the budget this plan spends against. Three short property-site strings fit inside the 12-byte full-surface allowance only if the plan measures and, if needed, reclaims bytes it names — the plan does not assume headroom.

## Objective

1. Give `web_search.freshness`, `intent`, and `safe_search` property-site descriptions that state what the knob does and its accepted values, within the measured description budget.
2. State the `freshness`/`date_range` exclusion in both directions, in the smaller number of bytes.
3. Make the description guard cover every advertised top-level request property of every canonical tool, or rename it to the scope it enforces, so A1 cannot recur silently.

## Non-goals

- Do not change `$defs` content, any `oneOf` const, any default, or any enum.
- Do not add, remove, or rename a property, tool, alias, or argument.
- Do not change any handler behaviour, response shape, warning, or error.
- Do not raise a surface ceiling to accommodate the change.
- Do not reopen M011, M013, M020, M033, or M036.

## Options considered

- **Property-site one-liners plus the missing exclusion clause (chosen).** It puts the meaning where the agent reads it and keeps the `$defs` prose as the long form.
- **Leave the properties bare and document the knobs in the tool description only (rejected).** The tool description is already at its budget and cannot carry three knob semantics plus the exclusion.
- **Extend the guard to every tool (chosen), with a rename as the fallback.** Extending is the correction; a rename is only acceptable if a property legitimately cannot carry a description, which is recorded per property.
- **Add descriptions and leave the guard alone (rejected).** It fixes the symptom and leaves the blind spot M036 just closed elsewhere.

## Invariants that cannot regress

- `tools/list` advertises exactly nine tools; every existing description stays, at its current text, except the three additions and the `freshness` exclusion clause.
- `full_bytes` stays within the pinned ceiling; the measured delta and the new byte count, SHA-256, and fingerprint are recorded.
- No `$defs` entry, const, default, or enum value changes.
- No behaviour, response, warning, or error changes.

## Expected production changes

- `src/core/query.rs` or wherever `WebSearchRequest` derives its schema: add `#[schemars(description = "...")]` on the three fields, spending the measured budget.
- `src/mcp/tool_contract.rs` only if the tool description must carry the exclusion instead.
- `tests/mcp_schema_slimming.rs`: extend the guard to every advertised top-level property of every canonical tool, and update the pinned byte count, SHA-256, and fingerprint.
- `docs/tool-matrix.md`: only if a knob's accepted values are restated there.

## Migration and compatibility

Description-only. The advertised surface moves by the measured delta and the pinned figures move with it. No client behaviour changes; an agent reading the schema gains the meaning it was missing.

## Ordered work packages

1. **WP1 — Measure.** Record the current `full_bytes`, `search_total`, SHA-256, and fingerprint, and the byte cost of each proposed sentence, before writing any.
2. **WP2 — Descriptions.** Add the three property-site descriptions and the `freshness` exclusion clause within the measured allowance; if the allowance is short, stop and record the shortfall.
3. **WP3 — Guard.** Generalise the description guard to every advertised top-level property of every canonical tool, with an explicit per-property exemption list for anything that legitimately has none.
4. **WP4 — Verification and record.** Re-measure, update the pinned figures, run the focused suites and the gate, and write the closure record, registry row, and addendum row.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test docs_tool_names
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-trial: not required, because no handler behaviour changes. A fresh `tools/list` capture is retained with the new figures.

## Static guards and docs to update

- `tests/mcp_schema_slimming.rs` owns the byte ceiling, the pinned figures, and the description guard.
- `tests/mcp_tool_contract.rs` owns advertised-property coverage.
- `tests/docs_tool_names.rs` if any documentation prose names a property.
- `docs/tool-matrix.md` if the knob values are restated there.
- `docs/test-inventory.md` only if a suite count changes.

## Acceptance criteria

1. Every advertised top-level property of every canonical tool has a non-empty description, or carries an explicit exemption entry naming why not; `web_search.freshness`, `intent`, and `safe_search` have descriptions naming their accepted values.
2. `freshness` states its exclusion with `date_range`, and `date_range` keeps stating it.
3. No `$defs` entry, const, default, or enum value changed.
4. `full_bytes` stays at or below the pinned ceiling; the new byte count, SHA-256, and fingerprint are recorded and pinned.
5. `tools/list` still advertises nine tools.
6. `make check` exits 0 and the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If the three descriptions plus the exclusion clause cannot fit the remaining full-surface allowance, stop and record the shortfall with the per-sentence byte cost rather than raising a ceiling or deleting an unrelated sentence.
- If generalising the guard would fail a property whose description legitimately cannot be added, stop and record the exemption rather than weakening the guard to a hardcoded list.
- Do not change a `$defs` description to make a property-site description unnecessary.
- Do not touch any handler to make the schema smaller.

## Required closure evidence

- The before/after `tools/list` measurement: bytes, SHA-256, fingerprint, `search_total`, and the per-sentence byte delta.
- Focused suite results and the `make check` log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/<date>/m041/`.
- The retained before-capture from `trial-r12` beside the after-capture.
- `plans/closure/mcp-tool-surface/041-status.md`, plus the registry and addendum updates.
