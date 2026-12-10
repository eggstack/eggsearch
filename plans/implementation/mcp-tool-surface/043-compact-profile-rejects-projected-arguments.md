# M043 — The Compact Schema Profile Rejects Arguments the Advertisement Names

Status: closed
Date: 2026-12-10
Owner: the unknown-field boundary and the schema profiles that feed it
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `083e88d0799d20fad44e2506ee245c1d3aaa3e1b` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-127-g083e88d`), clean working tree
Predecessor (closed, not reopened): M011 (the unknown-field rejection and its `_` exemption), M013 (schema descriptions), M032 and M040 (the compact schema profile and the model-id sentence), M042 (the advertised-surface pin-site procedure). This plan corrects the gap those milestones left; it does not reopen them.
Registered by: the 2026-12-10 agent trial (84 live calls over `mcp serve` on `127.0.0.1:11320`-`11324`) against `083e88d`; evidence `~/eggsearch-evidence/2026-12-10/agent-trial/`.

Why `ready`: the defect reproduces in one call per affected tool with a shipped configuration, the cause is a single function with a single wrong input, and the fix has a repo-native precedent (`HIDDEN_ARGUMENT_KEYS`). No product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M043.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: the advertised contract is the product interface; a presentation profile may not narrow what the interface accepts.
- `plans/001-terminology-and-domain-model.md` §1, §3: one contract, one source of truth.
- `plans/003-planning-process.md` §2.5, §7: corrective work is a new plan rather than an amendment.

## Applicable ADRs

- ADR-0022 (Nine-Tool Surface After Repository-Read Consolidation): the tool count and names are fixed, and this plan moves no byte of the advertisement.
- ADR-0016 (Unified Fetch Discovery and Legacy Alias Compatibility): the alias surface and the argument shapes are unaffected.
- ADR-0006 (Keyless Metasearch and Deterministic Retrieval with Optional Extraction): the request knobs are the retrieval interface, so the schema profile is a presentation concern and not an authorization one.

## Primary class

Correctness on the request boundary of the advertised contract. A presentation profile is changing what the interface accepts.

## Current implementation evidence at `083e88d`

### A1 — the compact profile projects arguments away, and the boundary then rejects them

`[mcp].schema_profile = "compact"` is a shipped, documented configuration (`docs/config.md`). Under it, `apply_compact_profile` (`src/mcp/server.rs:396`) rewrites each advertised `inputSchema` to the tool's `COMPACT_FIELDS` allow-list plus the required arguments. The unknown-field boundary then reads the **projected** schema: `EggsearchServer::argument_properties` (`src/mcp/server.rs`) finds the advertised definition first and falls back to the router definition only when the tool is not advertised. So for every advertised tool, the accepted-field set is the projected one, and a projected-away argument is rejected as unknown before dispatch.

Measured against `083e88d` on `127.0.0.1:11324` (`schema_profile = "compact"`, default `full` preset, nine tools advertised):

| Tool | Call | Result |
|---|---|---|
| `knowledge_brief` | `{"topic": "x", "model_id": "gpt-5.5"}` | `invalid_request` — "unknown field `model_id`; accepted fields: cutoff, cutoff_date, knowledge_cutoff, topic" |
| `knowledge_brief` | `{"topic": "x", "max_items": 3}` | `invalid_request` — "unknown field `max_items`" |
| `knowledge_brief` | `{"topic": "x", "cutoff_override": {"date": "2026-01-01", "precision": "day", "source": "s", "reason": "r"}}` | `invalid_request` — "unknown field `cutoff_override`" |
| `security_search` | `{"cve_id": "CVE-2021-44228"}` | `invalid_request` — "unknown field `cve_id`" |
| `security_search` | `{"ghsa_id": "GHSA-jfh8-c2jp-5v3q"}` | `invalid_request` — "unknown field `ghsa_id`" |
| `security_search` | `{"osv_id": "GHSA-jfh8-c2jp-5v3q"}` | `invalid_request` — "unknown field `osv_id`" |
| `security_search` | `{"rustsec_id": "RUSTSEC-2021-0001"}` | `invalid_request` — "unknown field `rustsec_id`" |
| `security_search` | `{"query": "log4j", "severity_min": "high"}` | `invalid_request` — "unknown field `severity_min`" |
| `repo_search` | `{"owner": "tokio-rs", "repo": "tokio", "symbol": "Runtime"}` | `invalid_request` — "unknown field `symbol`" |
| `repo_search` | `{"owner": "tokio-rs", "repo": "tokio", "path": "src/lib.rs"}` | `invalid_request` — "unknown field `path`" |
| `repo_search` | `{"owner": "tokio-rs", "repo": "tokio", "query": "runtime", "max_results": 2}` | `invalid_request` — "unknown field `max_results`" |
| `repo_map` | `{"owner": "tokio-rs", "repo": "tokio", "max_entries": 5}` | `invalid_request` — "unknown field `max_entries`" |
| `repo_map` | `{"owner": "tokio-rs", "repo": "tokio", "include_ci": true}` | `invalid_request` — "unknown field `include_ci`" |
| `research_search` | `{"query": "sqlite wal", "max_results": 2}` | `invalid_request` — "unknown field `max_results`" |

The same calls against the `full` profile on `127.0.0.1:11320` all succeed: `knowledge_brief` with `model_id` resolved `gpt-5.5` to a published 2025-12-01 cutoff, and `security_search` with `cve_id` returned the Log4Shell advisory.

### A2 — the rejected arguments are the ones each tool's own description names first

| Tool | Advertised description names | Rejected under `compact` |
|---|---|---|
| `knowledge_brief` | "Use with `topic` and optional `model_id`" | `model_id` |
| `security_search` | "Requires at least one of `query`, `package`, `cve_id`, `ghsa_id`, `osv_id`, or `rustsec_id`" | `cve_id`, `ghsa_id`, `osv_id`, `rustsec_id` |
| `repo_search` | "A `symbol` requires a non-empty `query` or `owner`+`repo`" | `symbol`, `path` |
| `repo_map` | "Requires forge identity via `owner` and `repo`" | `max_entries`, `include_ci` |
| `research_search` | "Use when flat search is insufficient with `query`" | `max_results` |

Five of the nine advertised tools reject, under a shipped profile, an argument their own description advertises. The `security_search` case is the sharpest: the compact description tells the caller to supply `cve_id`, `ghsa_id`, `osv_id`, or `rustsec_id`, and the boundary refuses all four.

### A3 — the projection is a display concern and the code already says so

`src/mcp/server.rs:36-41` states the rule this plan restores: "The advertised schema hides the legacy aliases and the feature-gated fields, so they never appear in the advertised properties. The unknown-field boundary must still accept them: rejecting a documented alias would turn a working call into a repairable error." `HIDDEN_ARGUMENT_KEYS` implements that rule for two kinds of omission — `schemars(skip)` fields and `serde` aliases — and `every_hidden_argument_key_is_accepted` keeps the table in step with the argument structs. The compact projection is a third kind of omission and is not in the table, because the table is a static list of names and a projection is computed.

### A4 — the accepted-field set already differs between the two admission paths

A tool that the active preset does not advertise is admitted through the router definition instead of the advertised one, so it accepts its full argument set. In the `research` preset under `compact` (`127.0.0.1:11323`), `repo_map` with `max_depth`, `security_search` with `max_results`, and `repo_search` with `max_results` all succeeded — the same calls that fail on `127.0.0.1:11324`, where those tools are advertised. The defect therefore appears only for advertised tools, which is why it survived every prior compact-profile milestone: each of them tested the compact *advertisement*, and none tested a *call* against the compact advertisement.

## Objective

1. The unknown-field boundary accepts every argument the tool's own argument struct accepts, in every schema profile and under every tool preset.
2. The compact profile stays a display concern: the advertised bytes, the schema properties, and the tool set do not move.
3. A guard that fails when a schema profile or a preset makes a documented argument uncallable.
4. The rule is written where the profile and the boundary live, so the next profile inherits it.

## Non-goals

- Do not change the advertised surface. The serialized bytes, the SHA-256, both fingerprints, the compact bytes, and the M029 delta all stay exactly as they are at `083e88d`.
- Do not add, remove, rename, or re-describe a tool, property, argument, alias, or default.
- Do not weaken the unknown-field rejection. An argument nobody declared stays a repairable `invalid_request`.
- Do not change the compact allow-lists to keep the projection whole; that would move the advertised bytes and defeat the profile.
- Do not reopen M011, M013, M032, M040, or M042.

## Options considered

- **Derive the accepted-field set from the tool's own argument schema (chosen).** The router already carries the unprojected schema for every tool. The accepted set becomes that schema's properties, unioned with `HIDDEN_ARGUMENT_KEYS`. The projection keeps its byte saving, the rejection keeps its shape, and no list has to be maintained by hand.
- **List every projected-away argument in `HIDDEN_ARGUMENT_KEYS` (rejected).** It would work, but the table would then carry the union of three omission kinds, and `every_hidden_argument_key_is_accepted` would have to be taught the projection too. The list would grow with every new argument and every new profile.
- **Keep every argument in the compact allow-lists (rejected).** It restores callability by making the advertisement whole, which is the opposite of the profile's purpose and moves the pinned bytes.
- **Drop the unknown-field rejection under `compact` (rejected).** It would make the calls succeed, but it would also accept every typo in the profile, which is the rejection's whole purpose.

## Invariants that cannot regress

- `tools/list` stays byte-identical to `083e88d` in the full profile: `36_294` serialized, `36_284` summed, SHA-256 `5ad362f3…`, full+full fingerprint `301a60a24579e937`, full+compact fingerprint `f32e9623e23dd93d`, compact `21_734` bytes.
- The compact profile keeps advertising the same tools with the same properties, in the same presets.
- An argument that no argument struct declares is still rejected as an unknown field, in every profile and under every preset.
- The advertised `HIDDEN_ARGUMENT_KEYS` set does not shrink, and `every_hidden_argument_key_is_accepted` still passes.

## Expected production changes

- `src/mcp/server.rs`: the accepted-field derivation moves from the advertised (projected) schema to the tool's own argument schema, unioned with `HIDDEN_ARGUMENT_KEYS`. The repair envelope's `accepted` list is derived from the same set, so it keeps naming every field the tool accepts.
- `tests/`: a guard that, for every advertised tool and every schema profile, asserts that each argument the tool's argument struct declares is accepted, and that an undeclared argument is still rejected.
- `architecture/mcp.md`: the rule that a presentation profile may not narrow the accepted arguments, and the two admission paths (advertised and routed-only).

## Migration and compatibility

No wire change and no advertised change. Calls that succeed in the full profile succeed in the compact profile, so a host that switches profiles keeps working; calls that were rejected as unknown now reach the handler, where they are validated by the tool's own argument semantics.

## Ordered work packages

1. **WP1 — Reproduce and pin.** Add the live probe set above as a retained fixture under `~/eggsearch-evidence/2026-12-10/agent-trial/` and a failing test that calls every advertised tool in the compact profile with an argument its description names. No production change.
2. **WP2 — Move the accepted-field derivation.** Derive the accepted set from the tool's own argument schema and union it with `HIDDEN_ARGUMENT_KEYS`; keep the advertised schema as the advertisement only. The probe set must go green.
3. **WP3 — Cover every profile and preset.** Extend the guard to the full and compact profiles and to the `full`, `research`, `code`, and `minimal` presets, and to tools that a preset does not advertise (the routed-only admission path).
4. **WP4 — Write the rule.** Record the rule in `architecture/mcp.md`, including the two admission paths and the repair envelope's accepted list.
5. **WP5 — Verification and record.** Run the focused suites and the canonical gate, write `plans/closure/mcp-tool-surface/043-status.md`, and update the registry and addendum rows.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-trial on the candidate, with the compact profile: one call per row of A1 and A2, captured under `~/eggsearch-evidence/2026-12-10/m043/` with one JSON per probe. Every A1 row must return the same outcome as the same call on the full profile.

## Static guards and docs to update

- `src/mcp/server.rs` owns the boundary; its unit tests own `every_hidden_argument_key_is_accepted` and the new profile-coverage guard.
- `tests/mcp_tool_contract.rs` owns the advertisement fingerprint contract.
- `tests/mcp_schema_slimming.rs` owns the byte ceiling, the SHA-256, and the description guard.
- `tests/static_guards.rs` owns the repository-wide guard inventory.
- `architecture/mcp.md` owns the advertised contract; `docs/tool-matrix.md` owns the operator-facing surface table.

## Acceptance criteria

1. Every call in the A1 table succeeds under the compact profile with the same outcome as under the full profile.
2. The advertised surface is byte-identical to `083e88d`: the same serialized bytes, SHA-256, both fingerprints, and compact bytes.
3. An argument that no argument struct declares is still rejected as an unknown field in every profile and under every preset.
4. A guard fails when a projection or a preset makes a declared argument uncallable, and the mutation is performed, observed, and reverted.
5. `make check` exits 0, and the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If the only workable fix moves the advertised bytes, stop and record it. A byte movement is a separate milestone with its own measured delta and its own closure, and this plan does not have one.
- If the fix would make an undeclared argument acceptable, stop and record it. The rejection is the contract.
- Do not weaken the compact profile to make the calls succeed. The profile exists to keep the advertisement small.

## Required closure evidence

- The A1 and A2 tables with the live responses on the candidate.
- The before/after advertised-surface measurement showing no movement.
- The guard mutation evidence: the deliberately broken admission path, the failure message, and the reverted state.
- The focused suite results and the `make check` log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/2026-12-10/m043/`.
- `plans/closure/mcp-tool-surface/043-status.md`, plus the registry and addendum updates.
