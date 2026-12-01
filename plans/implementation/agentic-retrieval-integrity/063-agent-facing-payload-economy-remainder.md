# M063 — Agent-Facing Payload Economy Remainder

Status: conditionally closed
Date: 2026-12-01
Subsystem: agentic retrieval integrity
Milestone class: invariant (corrective program; remainder of M054)
Baseline: commit `9e369b5` on `release/v0.4.5`
Corrects: M054, `plans/implementation/agentic-retrieval-integrity/054-agent-facing-payload-economy-correctives.md`, whose packages
WP1, WP8, and the recorded tails of WP0, WP2, WP3, WP4, WP5, and WP6 were not delivered. M054's own
status table names each of them.
Closure: `plans/closure/agentic-retrieval-integrity/063-status.md`

Decision authority: accepted ADR-0022 (agent-facing contract); `plans/003-planning-process.md` §7
(corrective work is a new plan, never an amendment to a closed milestone); user approval of the
2026-12-01 scope decision to close the outstanding milestone scope.

References: `plans/implementation/agentic-retrieval-integrity/054-agent-facing-payload-economy-correctives.md`;
`plans/closure/agentic-retrieval-integrity/054-status.md`; `architecture/mcp.md`;
`docs/tool-matrix.md`; `tests/mcp_projection.rs`; `tests/mcp_schema_slimming.rs`.

## Objective

Deliver the payload-economy packages M054 did not. M054's status table records what landed and what
did not; this plan owns only the second list, so the remainder has a plan and the closed scope of
M054 keeps its evidence.

## Contract and invariants

- Keep the nine advertised tools, twelve callable names, aliases, accepted argument sets, error
  codes, providers, default sets, response fields, and trust framing unchanged.
- Keep M039's emitted-payload invariant fixed. A representation change is in scope; a budget change
  is not.
- One advertised-fingerprint re-pin is authorised if WP3 changes the advertised surface, and only
  one. A second change stops the milestone.
- Every default a package changes is measured on the trial fixtures and recorded before it lands.
- Tests stay keyless and network-independent.

## Work packages

### WP1 — One canonical representation per fetch item (P1, M)

Standard detail emits `text` plus locator and span metadata and omits `document` and `lines`
unless the request asks for structure (`focus`, `offset`/`limit`, container documents) or sets
`response_detail = "diagnostic"`. Repo items return the selected window in `text` with
`selected_span` and do not also return the full `lines` array. Acceptance: a web item's payload
is at most 1.5x `chars_returned`, a repo item's at most 1.6x, no duplicate body appears under the
default detail, and `compact` and `brief` stay loss-free apart from explicit clipping.

### WP2 — Default detail and telemetry collapse (P2, M)

Move the full-profile default from `diagnostic` to `compact`, keep `diagnostic` as the only
detail that carries per-dimension telemetry, collapse `retrieval_summary.dimensions` to counts
plus at most one line per dimension, cap `suggested_fetches` and `next_actions` at their
highest-priority entries with an explicit omitted count, and lower `repo_map`'s default entry
budget. Acceptance: every search tool stays at or under 12,000 characters at the default detail,
`provider_status` stays at or under 6,000 without `probe`, `repo_map` stays at or under 12,000 at
the default entries, and `knowledge_brief` is unchanged.

### WP3 — Advertised schema cost (P2, M)

Reduce the `fetch` input schema toward 6,000 characters by moving rarely used option groups into
one referenced `advanced` object, and bring the full `tools/list` toward 26,000 characters. M054
recorded that dropping `outputSchema` would reach 30,229 characters and was reverted because it
deletes a contract enforced by `tests/mcp_2026_protocol.rs` and `tests/mcp_tool_contract.rs`.
This package therefore needs an explicit decision on the target before it changes the advertised
surface, and that decision is recorded here rather than adopted silently. The build-variant
assertion M054 also left out — that `--no-default-features` and the default build advertise
different `fetch` options — is part of this package. Acceptance: one fingerprint re-pin with
both values recorded, `tests/docs_tool_names.rs` green, and the advertised-versus-emitted key
test present.

### WP4 — Uniform argument error envelope (P2, S)

Route rmcp deserialization failures through the same `ToolError` conversion seam so every
rejected call returns `{code, message, field, accepted, repair}` with `isError: true`, keeping
`-32602` for an unknown tool name. Add the `documents_not_compiled_in` code, keep
`pdf_page_out_of_range` out of `upstream_failed`, and make every hint executable: a hint that
names a config key resolves against `AppConfig`, and a hint that names a command exists in the
CLI. Acceptance: a missing-required and a wrong-typed call for each of the nine tools return the
envelope with a non-empty repair hint, and no plain-text `failed to deserialize` payload remains.

### WP5 — A local selector for `repo_map` (P3, S)

Either accept `symbol` alone for a local workspace request or state the requirement in the
advertised description, and give `repo_map` a local selector, or state the forge-identity
requirement in the description and in `docs/tool-matrix.md`. The rejection message names the
accepted forms.

### WP6 — Identifier and warning discipline (P3, S)

Emit one identifier per card, keeping `stable_id` only where it is a distinct contract. Emit one
warning per fact: a typed code replaces its generic `fetch_warning` twin instead of accompanying
it, repeated identical warnings collapse into one entry with a count, routine acknowledgements of
an explicit request are informational rather than warnings, and `warnings` stays the short string
form of `structured_warnings` without boilerplate. Acceptance: a PDF fetch with three facts emits
at most three warnings with no duplicate text, a fetch with six identical warnings emits one with
a count, and routine acknowledgements no longer appear as warnings.

### WP8 — Caller character budgets on every content path (P2, S)

`max_chars_per_item` bounds the readable text for PDF and container documents exactly as it does
for HTML, at every detail level. Today the same request honours the budget under `standard` and
`diagnostic` but not under `compact`, because the compact projection bypasses the document
window. Successful PDF responses also carry `total_pages` and `pages_returned`. Acceptance: a
PDF request with `max_chars_per_item: 3_000` returns at most 3,000 readable characters plus
framing at every detail level, sets `truncated: true`, records the effective budget, and reports
`total_pages` with the selected page range; the same rule holds for DOCX and XLSX items.

## Ordering and dependencies

WP1 first, because WP2's payload ceilings depend on the representation. WP3 after WP2, because the
advertised size moves with the default detail. WP4, WP5, WP6, and WP8 are independent of each
other. Dependencies: hard — none. Interface — M054 (conditionally closed), M039 (closed), M042
(closed), ADR-0022 (accepted).

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 make check
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test evidence_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_projection
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
python3 packaging/check-planning-consistency.py
```

## Acceptance criteria

- Each package's acceptance above is exercised against the exact candidate and recorded.
- Exactly one advertised-fingerprint re-pin is recorded with both values, or none.
- The nine advertised tools, twelve callable names, aliases, arguments, error codes, providers,
  defaults, trust behavior, and fingerprint are unchanged apart from that one re-pin.
- `make check` and the planning consistency check pass on the candidate.
- A closure record at `plans/closure/agentic-retrieval-integrity/063-status.md` records the
  candidate SHA, the requirement-to-evidence mapping, the gates, deviations, and residual risk.

## Stop conditions and non-goals

Stop and register a separate decision if a package requires a new tool, alias, public argument,
response field, error code, provider, default provider set, or a second fingerprint change. Stop
if WP1 requires M039's invariant to move.

This plan does not reopen M054's delivered packages, does not change retrieval behaviour, and does
not add an inference path.
