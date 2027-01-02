# M040 — `knowledge_brief` `model_resolution.model_id` Is the Caller's Spelling on One Path and the Catalog ID on Another

Status: closed
Date: 2026-12-09
Owner: `knowledge_brief` `model_resolution.model_id` semantics across every resolution branch
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `1613907d0a9adfe810fc7d3d63175ab6b47a3685` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree, binary `target/debug/eggsearch`
Predecessor (closed, not reopened): M016, M019 (model-id resolution ladder), M024 (published-only resolution truth), M032 (cutoff provenance and the `model_id` description). This plan corrects the value a field carries, not the ladder that produced it; it does not reopen M016, M019, M024, or M032.
Registered by the 2026-12-09 agent trial r12 against `1613907`, retained at `~/eggsearch-evidence/2026-12-09/agent-trial-r12/`. Probe ids: `m02_upper`, `m03_dot`, `m04_slash`, `m05_tilde_slash`, `m06_free`, `m13_whitespace`, `m21_alias_resolved`, `m22_alias_published_only`, `m14_published_only_derived`, `m17_no_model`.

Why `ready`: the two branches are two lines in one function, the defect is a value inconsistency rather than a resolution decision, and the fix does not change which row resolves. No product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M040.
Secondary context: `plans/subsystems/knowledge-delta-corrective-addendum.md` owns the cutoff ladder; this plan does not touch it.

## Long-term requirements

- `plans/000-long-term-specification.md` §§2, 7: one field, one meaning. A consumer must be able to key on `model_resolution.model_id` without branching on `cutoff_policy`.
- `plans/001-terminology-and-domain-model.md` §§1, 3: an identifier field carries an identifier, not a request echo.
- `plans/003-planning-process.md` §§2.5, 7: retained observations are cited; corrective work is a new plan.

## Applicable ADRs

- ADR-0020 (Cutoff-Aware Knowledge Brief Tool): the resolution object is part of the tool contract.
- ADR-0029 (Cutoff Evidence Tiers and Upper-Bound Derived Cutoffs): constrains what a resolved cutoff may claim, not what the identifier field holds.
- ADR-0022 (Nine-Tool Surface After Repository-Read Consolidation): no surface change.

## Primary class

Invariant. The same request produces two different values for one field depending on an unrelated policy argument.

## Current implementation evidence at `1613907`

### A1 — the resolved branch echoes the caller's spelling

`model_resolution` (`src/meta/knowledge_delta/execute.rs:1386`) builds the resolved object with `"model_id": model_id` (`:1446`), where `model_id` is the caller's raw argument. The no-published branch builds its object with `"model_id": entry.model_id` (`:1404`), the canonical catalog id.

Probes, same topic, one argument different:

| Probe | `model_id` supplied | `cutoff_policy` | `model_resolution.model_id` | Catalog id for that row |
|---|---|---|---|---|
| `m21_alias_resolved` | `DeepSeek-V3-1-Terminus` | omitted (`upper_bound`) | `DeepSeek-V3-1-Terminus` | `DeepSeek-V3.1-Terminus` |
| `m22_alias_published_only` | `DeepSeek-V3-1-Terminus` | `published_only` | `DeepSeek-V3.1-Terminus` | `DeepSeek-V3.1-Terminus` |

Two values for one field, decided by a cutoff policy that has nothing to do with identity.

### A2 — the echoed value is untrimmed input, so it can name no catalog row at all

Probe `m13_whitespace` supplied `model_id: "  gpt-4o  "` and resolved successfully (`status: resolved`, `cutoff_date: 2023-09`), with `model_resolution.model_id` republished verbatim as `"  gpt-4o  "`. The published object therefore asserts an identifier with leading and trailing spaces, which matches no catalog row, while `source: "models.dev"` and `cutoff_date` describe the row `gpt-4o`.

The same echo appears for every normalized spelling that resolves: `m02_upper` republishes `GPT-4O`, `m03_dot` republishes `gpt.4o`, `m04_slash` republishes `openai/gpt-4o`, `m05_tilde_slash` republishes `~openai/gpt-4o`, `m06_free` republishes `gpt-4o:free` — each of which reaches the same `gpt-4o` row.

### A3 — the caller's spelling is not recoverable anywhere else

No sibling field in the resolved object carries the supplied spelling; `source`, `source_url`, and `verified_at` describe the catalog row. A consumer that wants to know what it asked for cannot get it, and a consumer that wants the canonical id cannot get it either on this branch. The two branches each lose the other half.

### A4 — an absent `model_id` reports the same status as an unresolvable one

Probe `m17_no_model` supplied no `model_id` and published `model_resolution: {model_id: null, status: "unknown", origin: "unknown", provider_official: false}`. Probe `m11_unknown` supplied `gpt-5-nonexistent-model` and published the same `status: "unknown"` with `model_id` set and candidates present. `model_id: null` is a usable discriminator, so this is the weakest of the four findings; it is recorded, not required.

## Objective

1. Make `model_resolution.model_id` mean one thing on every branch: the canonical catalog id the resolver matched, trimmed and as spelled by the catalog.
2. Publish the caller's supplied spelling separately, so an agent can correlate its request with the resolution without a second field's meaning changing.
3. Keep `status`, `cutoff_basis`, `cutoff_disposition`, and `candidates` unchanged in meaning and value for every existing case.

## Non-goals

- Do not change the resolution ladder, its candidate forms, or which row resolves for any spelling. Probes `m01`–`m20` and `m21`–`m22` must resolve to the same rows afterwards.
- Do not change the bundled catalog, the cutoff derivation, or `catalog_as_of`.
- Do not add, remove, or re-advertise an argument, tool, or alias.
- Do not change `unresolved_conflict`, `no_published_cutoff`, or `unknown` status semantics beyond the identifier field.
- Do not make a separator-less spelling resolve; `docs/knowledge-delta-cutoffs.md:103` states that space- and underscore-separated spellings are not normalized, and this plan does not change that rule.
- Do not reopen M016, M019, M024, or M032.

## Options considered

- **Canonical id in `model_id`, caller spelling in a new sibling field (chosen).** It gives the field one meaning, preserves the correlation an agent needs, and is additive for consumers.
- **Canonical id only, drop the caller spelling (rejected).** It loses the ability to tell a caller that its spelling was an alias, which is exactly what an agent needs when it typed a differently-cased or prefixed name.
- **Caller spelling only, everywhere (rejected).** It makes `model_id` an echo, repeats A2's untrimmed-input problem on every branch, and contradicts the `no_published_cutoff` branch.
- **Trim the caller spelling and keep the echo (rejected as sufficient).** It fixes `m13` and leaves A1's two-values-one-field defect intact.

## Invariants that cannot regress

- Every probe in the retained matrix resolves to the same catalog row, with the same `status`, `cutoff_basis`, `cutoff_date`, and `candidates`.
- `tools/list` is unchanged; the advertised `knowledge_brief` input schema does not move.
- The output schema stays a superset of what it advertises today for every non-error response.
- `unresolved_conflict` still publishes its `note` and `source_url`; `no_published_cutoff` still publishes `cutoff_disposition` and `policy`.

## Expected production changes

- `src/meta/knowledge_delta/execute.rs`: in `model_resolution`, resolve the canonical row for every branch that has one and publish its `model_id`; add the supplied-spelling sibling field; keep the `unknown` branch's candidate and conflict handling unchanged.
- `docs/tool-matrix.md`, `docs/knowledge-delta-cutoffs.md`: state which field is canonical and which is the request echo.
- `src/mcp/output_schema.rs`: only if `model_resolution` is advertised as a typed object with named properties.

## Migration and compatibility

Additive field plus a corrected value. A consumer using `model_resolution.model_id` to key on a catalog row gets a better value than before on the resolved branch, and an unchanged one on the no-published branch. A consumer that used it to echo the request must move to the new sibling field; that is the correction, and the closure record names it.

## Ordered work packages

1. **WP1 — One meaning.** Publish the canonical id on the resolved branch, keep the no-published branch as it is, and correct the untrimmed echo.
2. **WP2 — Supplied spelling.** Add the sibling field, populate it on every branch where a caller supplied an id, and document it.
3. **WP3 — Matrix regression.** Pin the retained matrix as a table-driven test: every probe's `model_id` and supplied spelling, one row per probe, so a future branch cannot reintroduce a third meaning.
4. **WP4 — Verification and record.** Run the focused suites, re-run `m13`, `m21`, and `m22` live, and write the closure record, registry row, and addendum row.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_quality
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_discovery
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-trial: required for `m13`, `m21`, and `m22`, retained under `~/eggsearch-evidence/<date>/m040/` beside their `trial-r12` baselines.

## Static guards and docs to update

- `tests/knowledge_delta_quality.rs` and `tests/knowledge_delta_brief.rs` own the resolution-object assertions.
- `tests/mcp_tool_contract.rs` owns the advertised output-property coverage M036 extended.
- `docs/tool-matrix.md` and `docs/knowledge-delta-cutoffs.md`.
- `docs/test-inventory.md` only if a suite count changes.

## Acceptance criteria

1. For one input supplied under `upper_bound` and under `published_only`, `model_resolution.model_id` is the same canonical catalog id.
2. A supplied spelling with leading or trailing whitespace never appears as `model_resolution.model_id`.
3. The supplied spelling is published in its own field, trimmed, for every resolved branch.
4. Every retained matrix probe resolves to the same row, `status`, `cutoff_basis`, `cutoff_date`, and `candidates` as before the change.
5. `tools/list` is unchanged, all nine tools advertised.
6. `make check` exits 0 and the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If publishing the canonical id would change which row a probe resolves to, stop: the ladder is out of scope and the conflict belongs in a separate plan.
- If the sibling field cannot be added without moving the advertised output schema beyond what the current contract permits, stop and record the schema conflict rather than dropping the field silently.
- If a retained probe has no catalog row on its branch (an `unknown` id), record the branch's value explicitly rather than inventing a canonical id.
- Do not make a separator-less spelling resolve to satisfy a matrix row.

## Required closure evidence

- Focused suite results and the `make check` log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/<date>/m040/`.
- Live re-takes of `m13`, `m21`, and `m22` beside their `trial-r12` baselines, plus the full matrix re-run.
- The advertised-surface measurement, unchanged.
- `plans/closure/mcp-tool-surface/040-status.md`, plus the registry and addendum updates.
