# M017 — Request-Surface Repair Fields and Projected Descriptions

Status: closed
Date: 2026-12-07
Owner: MCP request-surface error envelopes and input-schema descriptions
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `695bcf3` (`release/v0.4.5`, M014 closed), the tree the 2026-12-07 agent trial r9 examined.
Predecessors (closed, not reopened): M011, M013. This plan completes M013's repair-metadata requirement
for numeric range errors and restores a description that the bundle schema projection discards.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M017. Registered by the
2026-12-07 agent trial r9, whose edge set exercised validation failures and the bundle input schema.
Evidence: `~/eggsearch-evidence/2026-12-07/trial-r9/` (`calls-extra.json`, `out-extra/`, `manifest.json`).

## Long-term requirements

- `plans/000-long-term-specification.md`: a rejected request names the field to change and the values that
  would be accepted.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a shape error, a semantic error, and a runtime
  failure are distinct and carry different repair information.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0022 (nine-tool surface).
- ADR-0016 (unified fetch discovery and legacy alias compatibility).

## Primary class

Corrective: one error envelope that omits its own field and one advertised description silently dropped by
a projection. Both are local, deterministic, and independent of any provider.

## Objective

Make every rejected request knob repairable from the response alone, and make the advertised
`build_evidence_bundle` arrays describe what they accept. No schema widening, no new field, and no growth
beyond the measured surface cap.

## Readiness

Ready. Both defects reproduce on the shipped binary, both fixes are in single functions, and the surface
has a measured 11-byte margin that the plan must preserve rather than spend.

## Current implementation evidence at the baseline

### F1 — A numeric range error carries no `field` and no accepted range

Probe `x06-fetch-zero-cap` (`out-extra/x06-fetch-zero-cap.json`) sends
`max_chars_per_item: 0` and receives:

```json
{"code":"budget_invalid","message":"max_chars_per_item must be > 0","repair":{"accepted":[]}}
```

No `field`, and an empty `repair.accepted`. Compare `x12-fetch-item-near-miss`, which rejects an unknown
item field with `field: "items[0].include_link"` and a twenty-entry `repair.accepted` list naming
`include_links`. The unknown-field path is repairable; the range path is not.

`ToolError::budget_invalid` (`src/mcp/tools/common.rs:361-363`) builds a bare execution error, and
`inferred_code_for_legacy` (`:394-405`) maps any message containing `must be > 0` to `BudgetInvalid`
without attaching the field that produced it.

Why the original verification missed it: M011 covered unknown fields and missing required shapes; M013
covered mutually exclusive knobs, `intent`, `precision`, and the `urls` alias. Neither exercised a
numeric lower or upper bound, so the one branch that erases the field was never asserted.

### F2 — The projected bundle arrays lose their descriptions

The tool schema advertises `sources` and `fetches` as bare arrays: the only properties in the surface with
no `description` besides `$ref`-based knobs (measured in `out-trial/tools_list.json`: the
`build_evidence_bundle` input schema is 1,898 bytes and the whole surface is 34,051 bytes).

The source doc comments exist and are specific (`src/mcp/tools/evidence_bundle.rs:24-32`): `Source cards
from search responses to include in the bundle. Pass entries verbatim from a prior tool response.` and the
fetch equivalent. They are discarded because `project_evidence_bundle_schema` (`src/mcp/server.rs:528`)
replaces both properties with hand-built JSON objects that carry `type`, `items`, and `properties` but no
`description`.

Why the original verification missed it: the schema-slimming tests assert the projected *shape* and the
surface byte pins; no test asserts that a projected property keeps its source description.

## Invariants that must not regress

- The `invalid_request` unknown-field envelope, its `field` path, and its accepted-list stay unchanged.
- No new error code and no new advertised argument.
- The full surface does not exceed 34,062 bytes, all-definitions does not exceed 34,052, and compact stays
  under 22,114; the measured equality pins are re-recorded only if they move.
- The projected `sources`/`fetches` accepted shape does not narrow.

## In scope

- `src/mcp/tools/common.rs`: attach a field and an accepted range to numeric range errors.
- `src/mcp/server.rs`: keep a one-line description on the projected bundle arrays.
- Focused tests and the operator documentation.

## Out of scope

- Reworking every legacy `inferred_code_for_legacy` mapping; only the budget/range branch is corrected.
- `browser_deadline_exceeded_error`, which reports a runtime condition rather than a request field.
- New schema properties, new tools, or new presets.

## Required production changes

### WP1 — Attach the field to numeric range errors (invariant, S)

Where a range check knows its knob, return `ToolError::invalid_semantic_value(field, value, accepted)`
instead of a bare `budget_invalid`, with `accepted` naming the valid interval (for example
`["an integer greater than 0"]`). Keep `budget_invalid` for aggregate or runtime budget exhaustion that
has no single request field.

Acceptance: `max_chars_per_item: 0`, `max_total_chars: 0`, and `timeout_ms: 0` each return a `field` and a
non-empty `repair.accepted`; `browser_deadline_exceeded_error` is unchanged.

### WP2 — Keep the projected descriptions (polish, S)

Carry the existing summary sentence into the projected `sources` and `fetches` property objects. Fund the
bytes inside the same projection rather than by growing the surface: the projected nested objects carry
`"additionalProperties": true`, which is the JSON Schema default, so removing it does not narrow the
accepted shape. If the projection still cannot fit, trim the redundant clause from the same tool's
description, not from another tool's schema.

Acceptance: both arrays advertise a description; the full surface is at most 34,062 bytes; the
fingerprint test is re-pinned to the measured value if it moves.

### WP3 — Tests and documentation (S)

Add the range-error assertions to `tests/web_fetch_integration.rs` or `tests/mcp_tools.rs` and a
schema-projection assertion beside the existing slimming tests. Record the surface measurement in
`docs/tool-matrix.md` only if the number is documented there today.

### WP4 — Verification (S)

Run the focal suites, the canonical gate, and the retained edge probes.

## Ordering and dependencies

WP1 and WP2 are independent; WP3 follows both because the surface pin must be measured once. WP2 must
land after WP1 only if the range fix changes the schema (it does not).

## Failure, timeout, and recovery semantics

Not applicable: both changes are deterministic validation and projection work with no I/O, timeout, or
retry.

## Compatibility and migration

WP1 adds `field` and `repair.accepted` to the payload and changes the code from `budget_invalid` to
`invalid_semantic_value` for a knob that names a request field; aggregate or runtime budget exhaustion
keeps `budget_invalid`. WP2 adds a schema description and may remove a defaulted JSON Schema keyword; no
accepted value changes.

## Required tests

- `web_fetch_integration`: `fetch_rejects_zero_character_cap_with_field_and_accepted_range`.
- `mcp_tools`: `fetch_rejects_zero_total_budget_with_field_and_accepted_range`.
- `mcp_schema_slimming`: `projected_bundle_arrays_keep_their_descriptions`.
- `mcp_tool_contract`: the surface pin, re-measured.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

## Documentation updates

- `docs/tool-matrix.md`: the error-envelope section states that range errors name the field and the
  accepted interval.
- `CHANGELOG.md`: one entry under `### Fixed`.

## Acceptance criteria

1. A zero or out-of-range numeric knob returns `field` and a non-empty `repair.accepted`.
2. The unknown-field envelope keeps its current shape and accepted list.
3. `build_evidence_bundle` advertises a description for both `sources` and `fetches`, and the projected
   shape accepts the same inputs as before.
4. The full surface is at most 34,062 bytes, all-definitions at most 34,052, and compact under 22,114.
5. `make check` is green and `planning-consistency` passes.

## Stop conditions

Stop and return a decision if:

- the range fix would need a new error code;
- keeping the projected descriptions requires more than 300 bytes that cannot be recovered inside the
  same tool's schema;
- an existing consumer test asserts the exact absence of `field` on `budget_invalid`.

## Closure evidence

- The four focused tests and the surface measurement.
- `make check` with `GATE_EXIT:0`.
- Before/after payloads for the three range probes.
- `plans/closure/mcp-tool-surface/017-status.md`.

## Handoff notes

Do not widen the surface to fit the descriptions: the cap is the requirement. The projection already
carries default-only JSON Schema keywords that can pay for the sentence without changing what is
accepted.
