# M013 — Cross-Tool Surface Consistency: Warning Shape, Repair Metadata, Cutoff Schema, and Span Enums

Status: closed
Date: 2026-12-06
Owner: MCP tool-surface response and error consistency
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `49139fd` (`release/v0.4.5`, M009, M010, and M011 closed), the tree the
2026-12-06 r7 agent trial built and drove.
Predecessors (closed, not reopened): M007, M008, M011. This plan extends M008's warning-view
requirement and M011's error-envelope and description requirements and does not withdraw an
acceptance criterion from any of them.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M013. Registered by
the 2026-12-06 r7 agent trial, which parsed every payload as a normal agent would and hit the same
field in two wire shapes, an error that named the wrong field, and a request object whose schema
omits its own vocabulary. Probe labels below are the `label` field of the retained call records.
Evidence: `~/eggsearch-evidence/2026-12-06/agent-trial-r7/` (`out`, `out2`, `out3`, `out4`,
`tools_list.json`, `calls*.json`).

## Long-term requirements

- `plans/000-long-term-specification.md`: one field means one thing across tools; an error tells
  the caller which field to change and what it accepts.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a diagnostic, a recovery hint, and a
  transport failure are distinct.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0016 (unified fetch discovery and legacy alias compatibility).

## Primary class

Corrective: response-shape and error-repair inconsistencies across the nine advertised tools. All
five findings were reproduced with schema-valid calls on a clean build; none depends on a blocked
provider or an upstream failure.

## Objective

1. Give the `warnings` field one documented shape per tool family, and make `web_search` match the
   object shape the other three search tools and the M008 record already claim.
2. Make every error envelope name the field the caller must change and list the values it accepts
   whenever the tool knows them.
3. Describe the `cutoff_override` request object and its precision vocabulary in the advertised
   schema.
4. Serialize the repository `code_span` enums in the same case as `selected_span`.
5. Remove the duplicated error-code prefix in a `cache_only` miss.

## Readiness

- Hard dependencies: none. M007, M008, and M011 are `closed`.
- `SearchResponse.warnings` is already `Vec<SearchWarning>` (`src/meta/response.rs:37`);
  `web_search` converts it to strings at the tool boundary (`src/mcp/tools/web_search.rs:147`).
  The projection and dedup code already handles objects (`src/mcp/projection/warning_views.rs`).
- The error envelope already carries `code`, `field`, `repair.accepted`, and `message`; the
  inconsistencies are per-call, not structural.
- The `tools/list` pin is `32,862 + 1,200 = 34,052` bytes (`tests/mcp_schema_slimming.rs:486`,
  `:520`); the measured surface is 33,994, leaving 58 bytes. WP3 owns the measured decision.

## Current implementation evidence at the baseline

### F1 — `warnings` is a string array in `web_search` and an object array in the other search tools

Same field name, two wire types across the nine tools:

- Strings: `web_search` (probes `01`, `02`, `24`), `fetch` (probes `06`, `23`, `29`),
  `repo_fetch` (probe `12`), `knowledge_brief` (probe `20`).
- Objects shaped `{message, provider_id}`: `repo_search` (probes `09`, `26`), `research_search`
  (probe `13`), `security_search` (probes `14`, `25`), `repo_map` (probe `10`).

Probe `24-web-search-brief` returned `warnings: [generic_context_untrusted, ...]`, while probe
`26-repo-search-local` returned `warnings: [{message: local_workspace_unavailable: ...,
provider_id: local_workspace}, ...]`. An agent that reads `warnings[].provider_id` — the shape the
other three search tools publish — gets null on every `web_search` result.

The M008 plan records the contract as objects: every search tool publishes `{provider_id,
message}` objects (`plans/implementation/mcp-tool-surface/008-...md:35-36`), and the M008 fix
taught the dedup path to handle them. `src/mcp/tools/web_search.rs:147` still builds
`Vec<String>` from `resp.warnings`, so `web_search` never reached that contract. This is a
contract gap, not a deliberate projection.

### F2 — Repair metadata is inconsistent, and one error names the wrong field

Probe `39-fetch-valid-knobs`: `web_search` with `query`, `intent: docs`, `safe_search: strict`,
`freshness: year`, and `date_range: {start, end}`. 1 ms, 213 bytes, `isError: true`,
`code: invalid_semantic_value`, `field: query`, `repair.accepted: [non-empty query]`, message
`date_range and freshness are mutually exclusive`. The query is valid; the two knobs are the
cause. The repair sends the caller to the one field that needs no change.

Probe `32-web-search-knobs`: `intent: comparison`. The message names all seven valid intents, and
`repair.accepted` is `[]`. Probe `21-kb-cutoff-bogus`: the message names
`day, month, year, unknown`, and `repair.accepted` is `[]`. Probe `08-batch-fetch-alias`: `urls`
given as strings, message `invalid type: string, expected internally tagged enum BatchFetchItem`,
`repair.accepted: []`, so an alias caller has no repair path at all.

Controls where the same envelope is complete: `07` (unknown item key), `30` (unknown top-level
key), `31` (`symbol` without a selector), and `36` (unknown item `type`) all populate `accepted`
with the vocabulary. The defect is per-call population, not the envelope.

### F3 — `cutoff_override` is an undescribed structured request object

From `tools_list.json`, `$defs.CutoffOverrideInput` is an object with four required string
properties (`date`, `precision`, `reason`, `source`), no property descriptions, and no enum for
`precision`. The advertised property description says only that it must include date, precision,
source, and reason and must not be labeled provider-official.

A string is the natural reading of a cutoff; probe `15` passed `cutoff_override: 2025-06-01` and
was rejected with `expected struct CutoffOverrideInput`. The accepted precision vocabulary exists
only in the rejection message (`precision must be day, month, year, or unknown`, probe `21`), and
the accepted date format is not stated anywhere in the schema; probe `20` shows `2025-06-01`
resolves with `precision: day`. Every caller must fail once to learn the shape.

### F4 — `code_span` serializes the same enums in two cases inside one payload

Probe `12-repo-fetch-alias` (a repository file fetch) returned in one response:

- `code_span.confidence: Unknown`, `code_span.selection_kind: WholeFileBounded`
- `selected_span.confidence: unknown`, `selected_span.selection_kind: whole_file_bounded`

`SpanSelectionKind` is declared with `rename_all = snake_case` (`src/fetch/span.rs:40`), so
`selected_span` is correct and `code_span` comes from a different type that lacks the rename (or
from a struct that serializes a `Debug` form). A caller comparing the two fields cannot, and any
enum-keyed host code breaks on one of them.

### F5 — A `cache_only` miss repeats its code prefix

Probe `27-fetch-cache-only`: item error
`cache_only_miss: cache_only_miss: no matching stored derived cache entry (raw_missing)`.
`cache_only_miss` already prefixes its own message (`src/mcp/tools/web_fetch_options.rs:171-179`)
and the item error path prefixes the code again, so the code appears twice and only in this case.

## Invariants that must not regress

- Tool names, argument names, defaults, and the nine-tool advertisement do not change.
- `structured_warnings` keeps its `{code, message, severity, recommended_action}` shape and its
  dedup behaviour.
- The error envelope keeps `code`, `field`, `message`, and `repair`, and every current repair path
  stays valid.
- `tools/list` may grow only by the measured WP3 delta, pinned in the same change.
- Aliases keep working; `batch_fetch.urls` keeps accepting the item objects it accepts today.
- Deterministic warning order is preserved.

## In scope

- One warning shape per tool family, documented, with `web_search` moved to the object shape.
- Repair metadata: populate `accepted` when the vocabulary is known; attribute mutually exclusive
  knobs to the knobs.
- Descriptions for the `cutoff_override` object and its precision values.
- `code_span` enum casing and the duplicated `cache_only_miss` prefix.
- Tests, documentation, registry, and addendum records.

## Out of scope

- Converting the `fetch` family's top-level string warnings to objects; M013 documents the two
  families instead, because that conversion is a larger wire change with no stated contract.
- Changing warning content, severities, or dedup rules.
- Adding a new argument, tool, provider, or config key.
- The site-inventory and budget findings; those are M012.
- Reopening M007, M008, or M011.

## Required production changes

### WP1 — One warning shape per tool family (invariant, M)

- Make `web_search` publish `warnings` as `{provider_id, message}` objects, matching
  `repo_search`, `research_search`, and `security_search`, and matching the M008 record.
- Keep `structured_warnings` as the typed, deduplicated view and keep the object view deduplicated
  by provider and message.
- Document the split explicitly in `docs/tool-matrix.md`: the four search tools publish objects;
  `fetch` and its aliases publish strings at the call level plus `structured_warnings`, and
  per-item warnings stay strings.
- State the wire change and the alias behaviour in the release note.

Acceptance evidence: a `web_search` probe returns `warnings` entries with `message` and
`provider_id`; a provider-failure probe shows one entry per provider; the four search tools agree
in shape; `fetch` and `repo_fetch` probes are unchanged; the compact projection does not re-string
the entries.

### WP2 — Name the field, and the values it accepts (invariant, M)

- For mutually exclusive knobs, set `field` to the knob the caller added (the later knob) and list
  both knobs in `repair.accepted`; never report a field the caller set correctly.
- Populate `repair.accepted` from the same vocabulary that the message prints: `intent` values,
  `precision` values, and the item-object shapes for the legacy `urls` alias.
- Keep the existing messages; this is an envelope change, not a re-wording.

Acceptance evidence: `39`-equivalent reports `field: date_range` (or `field: freshness` when that
is the later knob) with both knobs in `accepted`; `32`- and `21`-equivalents carry the full
vocabulary in `accepted`; `08`-equivalent lists the accepted item shape; `07`, `30`, `31`, and `36`
are unchanged.

### WP3 — Describe the cutoff override (polish, M)

- Add one-line descriptions to the four `CutoffOverrideInput` fields: the date format with an
  example, the precision enum (`day`, `month`, `year`, `unknown`), the source, and the reason.
- Constrain `precision` to the enum in the schema so the advertised surface states the vocabulary
  instead of hiding it in an error.
- Keep the description delta within the existing 34,052-byte pin: reclaim bytes from redundant
  prose in the same schema, or stop and report. Do not raise the pin without a measured
  justification recorded in the closure record.

Acceptance evidence: the advertised `cutoff_override` and its `$defs` entry carry the format and
the enum; the schema-slimming pin is measured and green; a probe with the documented object
succeeds, and a probe with an unknown precision fails with the schema-validated message.

### WP4 — Normalize the span enums and the duplicated prefix (polish, S)

- Serialize `code_span.confidence` and `code_span.selection_kind` with the same snake_case enums
  as `selected_span`; keep the values identical, not only their case.
- Emit the `cache_only_miss` message without the code prefix, or let the item error path detect an
  existing prefix; the code stays in `code` and in `structured_warnings`.
- Note both wire changes in the release note.

Acceptance evidence: a repository fetch probe returns `Unknown`-free `code_span` values that match
`selected_span`; a cold `cache_only` probe returns a single `cache_only_miss:` prefix; the
`evidence_contract` and `mcp_projection` suites stay green.

### WP5 — Verification and records (S)

Run the focused suites and `make check`, re-take probes `01`, `08`, `09`, `12`, `13`, `14`, `21`,
`24`, `26`, `27`, `32`, and `39` with the retained driver, write
`plans/closure/mcp-tool-surface/013-status.md`, and update `plans/registry.md` and the addendum in
the same change.

## Ordering and dependencies

WP1 and WP4 are independent of the schema work. WP3 owns the only measured budget decision and
lands after WP1 and WP2 so one measurement covers the final surface. WP5 runs last.

## Failure, timeout, and recovery semantics

- Every change here is a validation or projection change and performs no I/O.
- A warning-shape change must not alter provider dispatch, failure classification, or dedup
  identity.
- A schema constraint on `precision` rejects a bogus value before dispatch, which is the intended
  improvement over the runtime message.

## Compatibility and migration

- `web_search.warnings` changes from strings to objects: a host that reads strings must switch to
  `structured_warnings[].message` or read the object field. The release note names it.
- `code_span` enum casing changes; values now match `selected_span`.
- The `cache_only_miss` message loses a duplicated prefix; the `code` field is unchanged.
- `cutoff_override.precision` becomes an enum; an unknown value is a schema error instead of a
  runtime message.
- `tools/list` grows only by the measured WP3 delta.

## Required tests

- `tests/web_search_integration.rs`: warning objects, provider-failure dedup, compact projection.
- `tests/mcp_tool_contract.rs`: the four search tools publish one warning shape.
- `tests/mcp_tools.rs`: repair metadata for `intent`, `precision`, `date_range` + `freshness`, and
  the `urls` alias.
- `tests/mcp_schema_slimming.rs`: the measured surface bytes and sha.
- `tests/web_fetch_integration.rs`: `code_span` casing and the single `cache_only_miss` prefix.
- `tests/evidence_contract.rs` and `tests/mcp_projection.rs`: unchanged warning identity.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_search_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

Re-take the named probes with `~/eggsearch-evidence/2026-12-06/agent-trial-r5/driver.py` and the
retained `calls*.json` in `~/eggsearch-evidence/2026-12-06/agent-trial-r7/`, writing to a new
`agent-trial-r8` directory rather than overwriting r7.

## Documentation updates

- `docs/tool-matrix.md`: the warning shape per tool family; the repair-metadata rule; the
  `cutoff_override` shape.
- `architecture/mcp.md`: the envelope rule that `field` names a field the caller must change.
- `docs/knowledge-delta-cutoffs.md`: the precision vocabulary and date format.
- `docs/codegg-integration.md` only if the alias error text is quoted there.

## Acceptance criteria

- The four search tools publish one warning shape, and the documentation states the split.
- No error reports a field the caller set correctly, and every known vocabulary appears in
  `repair.accepted`.
- The advertised cutoff override states its date format and precision values.
- `code_span` matches `selected_span`; `cache_only_miss` appears once.
- `make check` is green and the surface budget is measured and pinned.

## Stop conditions

- Stop if the WP3 descriptions cannot fit inside 34,052 bytes without reclaiming prose, and report
  the measured overage instead of raising the pin silently.
- Stop if the `web_search` warning change disturbs a dedup identity or an
  `evidence_contract` assertion beyond the shape itself.
- Stop if the `code_span` enums differ from `selected_span` in value as well as case; that is a
  separate finding.

## Closure evidence

`plans/closure/mcp-tool-surface/013-status.md` with the WP table, the finding-to-evidence matrix,
suite counts, the `make check` figure, the before/after probe pairs, the new `tools/list` byte
count and sha, and the compatibility note for each wire change. Registry and addendum move in the
same change.

## Handoff notes

- Read `plans/closure/mcp-tool-surface/008-status.md` and `011-status.md` first: M008 claimed the
  object shape and M011 built the envelope this plan repairs.
- `web_search`'s string conversion is a single site (`src/mcp/tools/web_search.rs:147`); check
  whether any other caller depends on the string form before changing it.
- Measure the surface before writing the `cutoff_override` prose; the headroom is 58 bytes.
- The r7 evidence directory contains the exact payloads; cite the probe label, not a paraphrase.
