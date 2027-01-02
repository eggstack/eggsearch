# M066 — request-surface descriptions and repair metadata disagree with validation

Status: closed
Date: 2026-12-14
Owner: `repo_search`, `repo_map`, and `web_search` request-contract descriptions and validation repair
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `ec59899` on `release/v0.4.5` (`eggsearch 0.4.5`), dirty working tree with the 15 uncommitted M005 files
Predecessor (closed, not reopened): M011 (`plans/closure/mcp-tool-surface/011-status.md`), M013 (`plans/closure/mcp-tool-surface/013-status.md`), M017 (`plans/closure/mcp-tool-surface/017-status.md`), and M034 (`plans/closure/mcp-tool-surface/034-status.md`). M011 and M013 established truthful request descriptions and field-scoped repairs; M017 and M034 closed earlier repair-tool gaps. This plan extends the same contract to package fields, forge host/identity errors, and provider routing errors.
Registered by: the 2026-12-14 agent trial over `mcp stdio`; evidence `~/eggsearch-evidence/2026-12-14/agent-trial/TRIAL.md` and probes `default-probes/repo_search_package_only.json`, `repo_search_package_missing_ecosystem.json`, `repo_search_package_no_eco.json`, `repo_search_package.json`, `repo_search_symbol.json`, `repo_map_bad_host.json`, `repo_map_blank_owner.json`, and `web_search_bad_provider.json`.

Why ready and not proposed: validation already rejects these shapes, and the desired repair is determined by the existing field names and code-owned vocabularies. The missing element is truthful description text and field-scoped repair metadata, not a behavioral policy choice.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M066.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: a request contract describes what the tool actually validates, and every rejection names the field and accepted repair.
- `plans/001-terminology-and-domain-model.md` §§1, 3: package enrichment and a search selector are different roles; a host, provider, owner, or repo has its own field identity.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Polish. The hard behavior is mostly present, but advertised descriptions omit preconditions and rejected requests point at `query` or publish an empty `repair.accepted` despite naming the bad value in prose.

## Current implementation evidence at `ec59899`

### A1 — package descriptions and `repo_search` rejections

Probes:

| Probe | Arguments | Result |
|---|---|---|
| `repo_search_package_only` | `{ecosystem: "cargo", package: "serde"}` | `invalid_semantic_value`, field `query`, accepted `["non-empty query"]`, 285-char message starting `invalid query: repo_search requires a non-empty query or a repository locator with both owner and repo; symbol alone is not a selector` |
| `repo_search_package_missing_ecosystem` / `repo_search_package_no_eco` | `{package: "serde"}` | same field `query` / accepted `["non-empty query"]` |
| `repo_search_package` | `{ecosystem: "cargo", package: "serde", query: "serde default features"}` | succeeds (28,223 chars) |
| `repo_search_symbol` | symbol selector | succeeds (23,537 chars) |

Code and docs:

- `src/mcp/tools/repo_search.rs:7-16 COMPACT_FIELDS` omits `package` and `ecosystem`; the full properties at `:88-93` (and `version`, `version_requirement`, `package_namespace`) do not state they are enrichment rather than selectors.
- `src/mcp/tool_contract.rs:254` describes only the symbol precondition; `docs/tool-matrix.md:10` lists package fields as inputs without the precondition.
- Handler precheck at `src/mcp/tools/repo_search.rs:260-264` rejects an empty query/no locator with the symbol-alone message; `:265-272` wraps every validation error with `invalid query:`.
- `src/core/repo_search.rs:295-312` documents package fields; `:361-410 validate` requires the `ecosystem`/`package` pair at `:397-400` and `package_namespace` with that pair at `:401-404`.
- `src/mcp/tools/common.rs:559-560 validation_repair` maps the broad `invalid query:` prefix to field `query` accepted `["non-empty query"]`. A package-pair rejection can therefore be reported as a query repair.
- `src/core/repo_search.rs:1131 validate_rejects_package_without_ecosystem` passes a non-empty query, so it never exercises the no-selector path or asserts a package field repair.

### A2 — malformed forge and provider errors lack field repairs

| Probe | Response | Repair gap |
|---|---|---|
| `repo_map_bad_host` (`host: bitbucket`) | code `provider_unavailable`; message `unknown host 'bitbucket'; accepted values: github (gh), gitlab (gl), codeberg (cb), gitea, forgejo` | no `field`; `repair.accepted: []` |
| `repo_map_blank_owner` | code `invalid_semantic_value`; long `repo_map requires forge identity...` message | no `field`; `repair.accepted: []` |
| `web_search_bad_provider` | code `provider_unavailable`; message `unknown provider id: nonexistent_provider` | no `field`; `repair.accepted: []` |

Code path:

- `src/mcp/tools/common.rs:532-563 validation_repair` has branches for items, security require, date_range/freshness, include/exclude domains, URL scheme, range, and query messages; it has no branch for host, owner/repo, or provider id.
- `src/mcp/tools/common.rs:394-436 inferred_code_for_legacy` maps unknown host/provider cases to `provider_unavailable` and invalid query to `invalid_semantic_value`.
- `src/mcp/tools/repo_map.rs:138-159` parses the host and rejects blank owner/repo with a long `ToolError::Validation`.
- `src/mcp/tools/web_search.rs:116-125` maps provider routing failure to `ToolError::Validation`.
- `src/mcp/tools/common.rs:885 parse_code_host_arg` owns the host alias vocabulary; the provider inventory is the code-owned `KNOWN_PROVIDER_IDS` set.

### A3 — why existing tests did not catch it

The package validation test always supplied a query, so it checked only the pair check and not the selector precondition. Description guards checked names and certain vocabularies, not the enrichment/selector wording for package fields. `validation_repair` tests covered earlier fields but never asserted a host, blank identity, or provider-id repair; all three malformed probes returned the expected error code, which masked the missing field and accepted list.

## Objective

1. In the full property descriptions and the compact-visible `repo_search` tool description, state that `ecosystem`/`package` (with `version`, `version_requirement`, `package_namespace`) are enrichment, not a search selector; a call requires a non-empty `query` or a repository locator with both `owner` and `repo`; and the package fields must be paired. Derive the ecosystem vocabulary from the code-owned ecosystem source rather than a second list.
2. Make `repo_search` validation errors name the actual selector or package-pair fields and accepted constraint. Do not wrap every validation error with the broad `invalid query:` prefix that forces `validation_repair` to report field `query` / `["non-empty query"]`. Keep a valid package+query request unchanged.
3. Add field-scoped repair for `repo_map` unknown host: field `host`, accepted valid host aliases from `parse_code_host_arg`, while preserving code `provider_unavailable` and the existing message detail.
4. Add field-scoped repair for `repo_map` blank identity: field `owner` or `repo` (the first blank field) with a non-empty accepted constraint, while preserving code `invalid_semantic_value` and the identity requirement.
5. Add field-scoped repair for `web_search` unknown provider: field `providers`, accepted valid provider IDs derived from `KNOWN_PROVIDER_IDS`, while preserving code `provider_unavailable` and the existing message.
6. Re-pin the advertised surface after the description changes and record measured full/compact bytes and ceiling headroom.

## Non-goals

- Do not change `repo_search` selection semantics, package matching, ranking, or valid package+query output.
- Do not add or remove tools, aliases, arguments, or providers.
- Do not hardcode provider IDs or host aliases separately from the code-owned vocabularies.
- Do not change error classes from `provider_unavailable` to `invalid_semantic_value` except where the existing code already classifies an invalid value; preserve the established code for these probes.
- Do not change repair metadata for previously covered fields beyond keeping it consistent through the shared helper.

## Invariants that cannot regress

- Valid `repo_search` calls with query-only, symbol, repository locator, or paired package fields plus a valid selector still succeed with unchanged results.
- Package fields remain enrichment and never become a selector.
- `web_search` provider resolution behavior and code `provider_unavailable` stay unchanged for an unknown provider.
- `repo_map` host alias behavior, accepted host set, and code `provider_unavailable` stay unchanged for an unknown host.
- Existing field-scoped repairs for items, dates, domains, URL schemes, ranges, and query emptiness stay intact.
- Advertised ecosystem and provider vocabularies are derived from the code-owned inventory and remain in agreement with docs guards.
- The measured surface pin matches and ceilings are updated only with measured evidence.

## Expected production changes

- `src/core/repo_search.rs`: clarify package field docs and validation error branches so selector absence and package-pair failures carry distinct field identities.
- `src/mcp/tools/repo_search.rs` and `src/mcp/tool_contract.rs`: tool/compact description and property descriptions; remove/scope the blanket `invalid query:` wrap.
- `src/mcp/tools/common.rs`: extend `validation_repair` and legacy error metadata for host, blank owner/repo, and provider-id messages; reuse the code-owned vocabularies.
- `src/mcp/tools/repo_map.rs` and `src/mcp/tools/web_search.rs`: carry the field/accepted metadata through the shared routing path without changing preserved codes/messages.
- Tests: `tests/repo_workflow.rs` (repo_search package selector/pair and repo_map host/blank owner), `tests/web_search_integration.rs` or `tests/mcp_tool_contract.rs` (unknown provider repair), description guards, and `tests/support/advertised_surface.rs` / `tests/mcp_schema_slimming.rs`.
- Docs: `docs/tool-matrix.md:10`; `architecture/mcp.md` surface figures and request-contract notes where it states these fields.

## Migration and compatibility

Descriptions gain precondition and vocabulary clarity; some rejection field/accepted metadata changes from `query` or empty to the actual offending field. No wire result shape changes for successful calls, and preserved error codes continue to distinguish provider unavailability from invalid values. The surface pin changes with the measured description delta.

## Ordered work packages

1. **WP1 — Pin descriptions.** Add failing description assertions for package enrichment, selector requirement, package pairing, and derived ecosystem vocabulary.
2. **WP2 — Add repair metadata.** Extend the shared validation repair/routing path for host, owner/repo, and provider id; derive accepted lists from the code-owned vocabularies.
3. **WP3 — Correct repo_search errors.** Give selector absence and package pairing specific fields/messages; remove the blanket `invalid query:` misclassification; keep valid package+query unchanged.
4. **WP4 — Tests.** Cover every probe shape, valid controls, existing repair branches, and description/vocabulary guards.
5. **WP5 — Surface and docs.** Re-pin the advertised surface, update ceilings with measured headroom, and correct `docs/tool-matrix.md:10` plus `architecture/mcp.md`.
6. **WP6 — Mutation.** Break one repair branch or re-introduce the broad prefix; observe targeted tests and/or guard fail; revert.
7. **WP7 — Verify and record.** Focused suites, `make check`, closure and registry/addendum rows under `~/eggsearch-evidence/2026-12-14/m066/`.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test repo_workflow
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test web_search_integration
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_schema_slimming
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `docs/tool-matrix.md:10`; `architecture/mcp.md` surface/description figures; `docs/provider-setup.md` if provider inventory wording moves.
- `tests/support/advertised_surface.rs`, `tests/mcp_schema_slimming.rs`, the M044/M045 description guards, and `tests/docs_provider_inventory.rs` for provider names.
- `docs/test-inventory.md` when suite counts change.

## Acceptance criteria

1. `repo_search_package_only` reports the selector requirement with field `query` or the missing locator fields and accepted guidance that names the real selector alternatives; `repo_search_package_missing_ecosystem` names the selector and package-pair fields it is missing rather than reporting only `query`.
2. The full property descriptions and compact-visible tool description state package enrichment, selector precondition, pairing, and the code-derived ecosystem vocabulary.
3. `repo_search_package` and `repo_search_symbol` outputs are unchanged.
4. `repo_map_bad_host` returns field `host` with the accepted host aliases and keeps code `provider_unavailable`; `repo_map_blank_owner` returns the first blank field `owner` (or `repo`) with a non-empty constraint; `web_search_bad_provider` returns field `providers` with accepted IDs derived from the provider inventory and keeps code `provider_unavailable`.
5. Existing repair branches still pass; the advertised surface pin matches measured bytes and ceiling headroom; `make check` exits 0.

## Stop conditions

- If the code-owned ecosystem vocabulary or host alias source is not directly consumable at the repair site, reuse its existing accessor rather than copying values; if no accessor exists, create one shared source and add a guard.
- If removing the `invalid query:` wrap changes a previously correct field repair, update only that branch's explicit mapping and pin it with a test; do not restore the broad prefix.
- If description additions exceed the full advertised ceiling, tighten wording without dropping the enrichment/selector/pairing facts; do not silently increase the ceiling.

## Required closure evidence

- Before/after probe JSON for the eight cited probes and a valid package+query control.
- Description diff with derived vocabulary proof, repair metadata output, measured surface bytes/SHA/headroom, mutation failure output, focused and `make check` logs under `~/eggsearch-evidence/2026-12-14/m066/`.
- Closure record `plans/closure/mcp-tool-surface/066-status.md` plus the registry and addendum rows.