# M044 — Advertised Descriptions That Misstate the Request Contract

Status: closed
Date: 2026-12-10
Owner: the advertised descriptions and the crate-level inventory prose
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `083e88d0799d20fad44e2506ee245c1d3aaa3e1b` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-127-g083e88d`), clean working tree
Predecessor (closed, not reopened): M011 (the description budget and the request-surface wording), M013 (schema descriptions and the cutoff-override shape), M026 (the agent-facing skill and the response-detail defaults), M032 (the model-id sentence), M042 (the advertised-surface pin-site procedure). This plan corrects the residual description defects those milestones left; it does not reopen them.
Registered by: the 2026-12-10 agent trial (84 live calls over `mcp serve` on `127.0.0.1:11320`-`11324`) against `083e88d`; evidence `~/eggsearch-evidence/2026-12-10/agent-trial/`.

Why `ready`: each defect is a sentence that is wrong or silent where a caller reads it first, every one is observed live, and the fix is prose plus the measured re-pin that M042's procedure already covers. No product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M044.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: the advertised contract is the product interface, so a caller must be able to act on it without a failed call.
- `plans/001-terminology-and-domain-model.md` §1, §3: one contract, one source of truth.
- `plans/003-planning-process.md` §2.5, §7: corrective work is a new plan rather than an amendment.

## Applicable ADRs

- ADR-0022 (Nine-Tool Surface After Repository-Read Consolidation): the tool count and names are fixed; this plan does not add, remove, or rename a tool.
- ADR-0006 (Keyless Metasearch and Deterministic Retrieval with Optional Extraction): the request knobs are the retrieval interface, so their advertised descriptions are the interface's documentation.
- ADR-0029 (the knowledge-delta cutoff provenance ladder): the accepted model-id spellings are a documented contract and M032's sentence about them stays intact.

## Primary class

Truth on the advertised contract. No behaviour changes; the words change so that they match what the code does.

## Current implementation evidence at `083e88d`

### A1 — the compact `security_search` description names a sufficiency the code refuses

The compact description is "Find vulnerability and advisory evidence. Requires at least one of `query`, `package`, `cve_id`, `ghsa_id`, `osv_id`, or `rustsec_id`; use `web_search` for background." A caller that follows it and supplies `package` alone gets, live on `127.0.0.1:11320`:

```json
{"code": "invalid_semantic_value", "field": "ecosystem",
 "message": "security_search with an empty query requires a strong identifier: a package needs its ecosystem, or a cve_id, ghsa_id, osv_id, or rustsec_id",
 "repair": {"accepted": ["crates_io", "pypi", "npm", "go", "maven", "nuget", "rubygems", "packagist", "oci", "github_actions"], "field": "ecosystem"}}
```

The description says `package` is enough; the code says a package needs its ecosystem. The ten accepted ecosystems appear only in the repair envelope a caller reaches by failing.

### A2 — the `ecosystem` field description is one word

The advertised property is `ecosystem` with the description "Package ecosystem." Nothing in the schema names the accepted values, and the ten values are a vocabulary the code already owns (`src/mcp/tools/canonical.rs` holds the sibling goal vocabularies). Every other enumerated argument in the surface names its values in the description — `repo_search.goal` and `research_search.goal` carry their value lists, and `response_detail` carries its enum — so `ecosystem` is the exception rather than the pattern.

### A3 — the compact `provider_status` description promises a value that does not exist

The compact description is "Report routable providers by default; request diagnostic detail for the full capability matrix." The argument is `response_detail`, whose accepted values are `compact`, `standard`, `brief`, and `diagnostic`; there is no `full`. A caller that takes the sentence literally and asks for the full matrix reaches, live, `{"code": "invalid_request", "field": "detail", "message": "invalid arguments for `provider_status`: unknown field `detail`; accepted fields: probe, recipe_detail, response_detail"}`. The repair envelope rescues the call, but the description names neither the field nor the value that carries the diagnostic detail.

### A4 — `cutoff_override` does not name the aliases it accepts

`knowledge_brief` accepts `cutoff_override` and the three near-miss keys `cutoff`, `cutoff_date`, and `knowledge_cutoff` (`CUTOFF_FIELD_NEAR_MISS_KEYS`). The advertised `cutoff_override` description names the date spellings, the precision values, the required sub-fields, and the provenance caveat, but not the three aliases. The repair envelope for a near miss names them:

```json
{"code": "invalid_semantic_value", "field": "cutoff_override",
 "message": "cutoff_override: unknown field `cutoff`; accepted fields: date, precision, source, reason"}
```

A caller reading the schema cannot discover the aliases; a caller who guesses one gets a repair envelope that names the accepted fields but not the accepted aliases.

### A5 — the `model_id` description carries another argument's text

The advertised `model_id` description is "Trim/casefold; .↔- separators; strip ~, :free, prefix before /. Space/_ unresolved. near-miss candidates; cutoff_override." The trailing clause names `cutoff_override`, which is a different argument on the same tool. M032 wrote the sentence as the model-id contract and the `cutoff_override` clause belongs to the cutoff override's contract, where A4 shows it is also incomplete. The separator and near-miss clauses are M032's and stay exactly as they are.

### A6 — the crate-level inventory names the wrong tool set

`src/lib.rs` states that the crate exposes "nine canonical tools: `web_search`, `fetch`, `provider_status`, `repo_search`, `repo_fetch`, `repo_map`, `security_search`, `research_search`, and `build_evidence_bundle`" with "`web_fetch` and `batch_fetch` remain callable aliases". The live surface disagrees on both ends of the list:

| Claim | Live surface on `083e88d` |
|---|---|
| `repo_fetch` is canonical | `repo_fetch` is **not** advertised; it is one of the three callable compatibility aliases alongside `web_fetch` and `batch_fetch` |
| `knowledge_brief` is absent | `knowledge_brief` **is** advertised and canonical |
| two aliases | three aliases: `web_fetch`, `batch_fetch`, `repo_fetch` |

`src/mcp/advertisement.rs:78` says "Preset table entries that name something outside the canonical ten", where the canonical set is nine (`tool_contract::tool_names()` returns nine names).

## Objective

1. Every advertised description states the contract it governs, and no description names an argument or a value the code refuses.
2. The `ecosystem` argument names its accepted values in the schema, in the same style as the goal vocabularies.
3. The `cutoff_override` description names the near-miss keys it accepts, and the `model_id` description names only `model_id`.
4. The crate-level inventory names the nine canonical tools and the three aliases as they are.
5. The advertised surface move is measured and re-pinned through M042's procedure.

## Non-goals

- Do not change any resolution, cutoff, retrieval, or indexing behaviour. No ladder rung is added and no spelling starts resolving.
- Do not extend the model-id ladder to whitespace or underscore spellings. M032 deferred that decision explicitly and this plan does not take it.
- Do not add, remove, or rename a tool, property, argument, alias, or default.
- Do not change the accepted-field boundary. M043 owns it.
- Do not reopen M011, M013, M026, M032, or M042.

## Options considered

- **Correct the sentences in place (chosen).** Each description is rewritten where it lives — the tool description maps in `src/mcp/server.rs` and the property descriptions in the tool's argument struct — so the source of truth stays with the code it describes.
- **Publish the accepted values as schema enums (rejected as the whole fix).** An enum would constrain the value at the schema level, but `ecosystem` is free-form text at the argument boundary and the code already answers an unknown ecosystem with a repair envelope that lists the accepted values. The description is the smaller, sufficient change; an enum is a separate milestone with a surface move of its own.
- **Document the values only in `docs/tool-matrix.md` (rejected).** The operator document is not what a caller reads before a call; the schema and the description are.
- **Fix the crate doc only, leaving the tool descriptions (rejected).** The crate doc is the least-read prose in the repository; the descriptions are read on every call.

## Invariants that cannot regress

- The tool set stays nine canonical tools plus three callable aliases, and `tests/mcp_tool_contract.rs` keeps asserting that set.
- The M032 model-id sentence keeps its separator set, its near-miss clause, and the `Space/_ unresolved` statement, and the two M032 spelling tests keep passing.
- The compact profile keeps advertising the same properties for every tool; only descriptions change.
- The advertised byte movement is measured, and every ceiling keeps its current value or is re-derived, never relaxed.

## Expected production changes

- `src/mcp/server.rs`: the full and compact description maps for `security_search` and `provider_status`, rewritten so that each names the argument and the values that carry the behaviour it describes.
- `src/mcp/tools/security_search.rs`: the `ecosystem` property description names the ten accepted ecosystems.
- `src/mcp/tools/knowledge_brief.rs`: the `cutoff_override` description names the three near-miss keys; the `model_id` description drops the `cutoff_override` clause and keeps M032's wording otherwise.
- `src/lib.rs`: the module documentation names the nine canonical tools and the three aliases as they are.
- `src/mcp/advertisement.rs`: the "canonical ten" comment reads nine.
- `tests/`: a guard that fails when an advertised description names an argument the code rejects, and when the crate inventory disagrees with the advertised set.
- `architecture/mcp.md` and `docs/tool-matrix.md`: the description rule, and the corrected inventory.

## Migration and compatibility

The advertised bytes move by a measured delta and the three pin sites are re-pinned through M042's procedure. The re-pinned values are the only client-visible change; no call changes behaviour, no argument changes meaning, and no tool changes name.

## Ordered work packages

1. **WP1 — Record the current bytes.** Measure the serialized bytes, the summed bytes, the SHA-256, both fingerprints, the compact bytes, and the M029 delta at `083e88d`, and keep the figures in the retained evidence.
2. **WP2 — Correct the descriptions.** Rewrite the six descriptions and the two prose statements in A1-A6 at their owning sites, keeping M032's wording intact.
3. **WP3 — Re-pin the surface.** Re-measure and re-pin the three sites through M042's procedure, and record the delta and the affected sites.
4. **WP4 — Add the guards.** Guard that an advertised description names no argument the code rejects, and that the crate inventory matches the advertised set and the alias count.
5. **WP5 — Verification and record.** Run the focused suites and the canonical gate, write `plans/closure/mcp-tool-surface/044-status.md`, and update the registry and addendum rows.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test docs_tool_names
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-trial on the candidate: the A1 and A3 calls must now succeed without a repair round trip, and the `tools/list` descriptions must read as the corrected sentences. Captured under `~/eggsearch-evidence/2026-12-10/m044/`.

## Static guards and docs to update

- `src/mcp/server.rs` owns the full and compact description maps.
- `src/mcp/tools/security_search.rs` and `src/mcp/tools/knowledge_brief.rs` own the property descriptions.
- `tests/mcp_tool_contract.rs` owns the advertisement fingerprint contract; `tests/mcp_schema_slimming.rs` owns the byte ceiling and the SHA-256; `tests/tool_surface_live.rs` owns the M029 delta.
- `tests/docs_tool_names.rs` owns the code-derived tool and provider inventories.
- `architecture/mcp.md` owns the advertised contract; `docs/tool-matrix.md` owns the operator-facing surface table.

## Acceptance criteria

1. The A1 and A3 calls succeed on the first attempt, with no repair round trip.
2. The `ecosystem` description names the ten accepted ecosystems, and the `cutoff_override` description names the three near-miss keys.
3. The `model_id` description names only `model_id`, and M032's separator sentence and its two spelling tests are unchanged.
4. The crate inventory names the nine canonical tools and the three aliases, and `src/mcp/advertisement.rs` no longer says "canonical ten".
5. The advertised-surface movement is measured, re-pinned through M042's procedure, and within the existing ceilings; the three sites keep asserting.
6. `make check` exits 0, and the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If the corrected descriptions cannot fit the existing description budget without moving a ceiling, stop and record the measurement. Raising a ceiling is a separate decision with its own milestone.
- If a description change would alter what an argument means, stop and record it. This plan changes words, not behaviour.
- Do not take the M032 deferred decision on the whitespace and underscore spellings in order to make a description shorter.

## Required closure evidence

- The before/after advertised-surface measurement: serialized bytes, summed bytes, SHA-256, both fingerprints, compact bytes, the search-schema total, and the M029 delta, with the M042 re-pin record.
- The live responses for the A1-A6 calls on the candidate.
- The focused suite results and the `make check` log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/2026-12-10/m044/`.
- `plans/closure/mcp-tool-surface/044-status.md`, plus the registry and addendum updates.
