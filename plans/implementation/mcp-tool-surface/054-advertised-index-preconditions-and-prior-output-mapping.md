# M054 — Advertised Preconditions and the Prior-Output Mapping Are Missing

Status: closed
Date: 2026-12-11
Owner: advertised descriptions for `knowledge_brief` and `build_evidence_bundle`
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `8edd2d6` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-137-g8edd2d6`), clean working tree
Predecessor (closed, not reopened): M033 (advertised schemas and descriptions), M044 (description contract truth), M048 (advertised headroom and counts). This plan adds the two preconditions and the array names those sentences left out.
Registered by: the 2026-12-11 agent trial r13; evidence `~/eggsearch-evidence/2026-12-11/trial/TRIAL.md`, `tools-list.json`, `kb_retain_related.json`, `kb_exact.json`, and `bundle_verbatim_results_as_sources.json`.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M054.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: the advertised description states what the caller must do to make the call succeed.
- `plans/001-terminology-and-domain-model.md` §1: one contract; the request field names and the prior response field names are stated where they differ.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0016 (MCP request and response contract).
- ADR-0022 (the nine-tool surface and the compatibility aliases).

## Primary class

Context. The calls are correct; the model-facing contract omits a precondition and a field-name mapping.

## Current implementation evidence at `8edd2d6`

### A1 — the index preconditions are not advertised

`tools-list.json` advertises these descriptions:
- `retain`: `Write selected public evidence to local index.`
- `refresh`: `Refresh: live (default), prefer_live, or index; no writes.`
- `related_topics`: `Also read matching indexed topics; the selected refresh mode controls live retrieval.`

`src/core/knowledge_delta.rs:386-388` defaults `KnowledgeIndexConfig.enabled` to `false`. `src/mcp/tools/knowledge_brief.rs:259-264` rejects `retain: true` with `retain requires [knowledge_delta.index].enabled; a live call does not open the index` and `repair.accepted: ["false"]`. An `index` refresh on the same default reports `coverage.index_status: "disabled"` and `empty_state_reason: "index_disabled"` (`kb_exact.json`). An agent that follows the descriptions and calls `retain: true` cannot make the call succeed from the request.

### A2 — the prior-output mapping is not advertised

`tools-list.json` advertises `build_evidence_bundle` as `pass prior output in sources or fetches (at least one required)`, with `sources` described as `Source cards from a search response to include` and `fetches` as `Fetched items from a fetch response to include`. `web_search` publishes its cards under `results` and `fetch` publishes its items under `results`; neither publishes `sources` or `fetches`. `bundle_verbatim_results_as_sources.json` proves the search `results` array must be renamed to `sources`, and the fetch `results` array to `fetches`, for the bundle to accept them.

## Objective

1. The `retain`, `refresh`, and `related_topics` descriptions state that index access requires `[knowledge_delta.index].enabled = true`; `live` remains the default and writes nothing.
2. The `retain` error names the config section and does not say `a live call does not open the index`; `repair.accepted: ["false"]` stays as the only request-level alternative.
3. The `build_evidence_bundle` tool and `sources`/`fetches` descriptions name the prior arrays: pass a search response's `results` as `sources` and a fetch response's `results` as `fetches`, entries verbatim.
4. No new tool, argument, or default; the advertised surface moves only by the measured description delta and is re-pinned at every site.

## Non-goals

- Do not enable the index by default, add a request flag to enable it, or change the retain behavior.
- Do not change the bundle input schema or accept a differently shaped entry.
- Do not reopen M033, M044, or M048.

## Options considered

- **State the preconditions and the mapping in the advertised descriptions (chosen).** It is the only place an agent reads before calling, and it changes no behavior.
- **Correct only the operator documentation (rejected).** `docs/tool-matrix.md:13` already implies the index precondition, and the trial shows an agent following the advertisement still cannot succeed.
- **Enable the index by default (rejected).** It writes local state by default, which is a product and privacy decision unrelated to this defect.

## Invariants that cannot regress

- `retain: true` still fails on a disabled index with `repair.accepted: ["false"]`.
- `refresh: "index"` still returns `index_disabled` with the warning.
- The bundle output, identity, and limits do not change.
- The advertised surface still advertises exactly nine canonical tools and eighteen properties per the shared count, and the three compatibility aliases stay unadvertised.

## Expected production changes

- `src/mcp/tools/knowledge_brief.rs`: the three property descriptions and the retain error text.
- `src/mcp/tools/evidence_bundle.rs`: the tool and two property descriptions.
- `tests/support/advertised_surface.rs`, `tests/mcp_schema_slimming.rs`, `tests/mcp_tool_contract.rs`, and `tests/tool_surface_live.rs`: re-measured surface figures.
- `docs/tool-matrix.md:13`, `:15`, `:174`, and `:178`: the precondition, the mapping, and the re-derived headroom sentence.
- `docs/config.md`: the index section names the tool descriptions.

## Migration and compatibility

Description-only change; no wire behavior, no default, and no response shape. The advertised-byte ceilings rise by the measured delta, and the headroom sentence is re-derived from the constants.

## Ordered work packages

1. **WP1 — knowledge_brief descriptions.** State the index precondition on `retain`, `refresh`, and `related_topics` inside the measured description budget.
2. **WP2 — Retain error.** Name `[knowledge_delta.index].enabled` and the enable-and-restart step; keep `accepted: ["false"]`.
3. **WP3 — Bundle descriptions.** Name the `results` arrays on both sides of the mapping.
4. **WP4 — Re-pin.** Re-measure the advertised bytes, update the three pin sites and their constants, and re-derive the headroom sentence in `docs/tool-matrix.md:178`.
5. **WP5 — Tests.** Extend the description guard to require the precondition on the three `knowledge_brief` properties and the array names on the bundle properties; assert the retain error names the config section; assert the surface count stays 9/9/18.
6. **WP6 — Mutation.** Revert one description; observe WP5 fail; restore.
7. **WP7 — Verify and record.** Focused suites, canonical gate, closure record, registry and addendum rows.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test tool_surface_live
    RUSTUP_TOOLCHAIN=1.89.0 make check

## Acceptance criteria

1. The three `knowledge_brief` property descriptions state the `[knowledge_delta.index].enabled = true` precondition.
2. The retain error names that section and no longer says `a live call does not open the index`.
3. The bundle tool and both property descriptions name `results` as the prior array on each side.
4. The advertised surface is re-pinned at every site with the measured delta, and the headroom sentence matches the constants.
5. `make check` exits 0.

## Stop conditions

- If the added sentences exceed the description budget, shorten other text or raise the ceiling by the measured delta; do not leave a description false to protect a byte figure.
- Do not change a default to make a description true.

## Required closure evidence

- The advertised descriptions before and after, with measured byte figures from every pin site.
- The retain error and the index-disabled probe after the change.
- The mutation failure and reverted state.
- Focused and gate logs under `~/eggsearch-evidence/2026-12-11/m054/`.
- The closure record plus the registry and addendum rows.
