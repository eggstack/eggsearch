# M065 — Agent-Facing Payload Economy Remainder, Second Pass

Status: conditionally closed
Date: 2026-12-01
Subsystem: agentic retrieval integrity
Milestone class: invariant (corrective program; remainder of M063)
Baseline: commit `0f19836` on `release/v0.4.5`
Corrects: M063, `plans/implementation/agentic-retrieval-integrity/063-agent-facing-payload-economy-remainder.md`, whose packages
WP3, WP4, WP5, and the recorded tails of WP2 and WP8 were not delivered. M063's own closure record
names each of them.
Closure: `plans/closure/agentic-retrieval-integrity/065-status.md`

Decision authority: accepted ADR-0022 (agent-facing contract); `plans/003-planning-process.md` §7
(corrective work is a new plan, never an amendment to a closed milestone); user approval of the
2026-12-01 scope decision to close the outstanding milestone scope.

References: `plans/implementation/agentic-retrieval-integrity/063-agent-facing-payload-economy-remainder.md`;
`plans/closure/agentic-retrieval-integrity/063-status.md`; `architecture/mcp.md`;
`docs/tool-matrix.md`; `tests/mcp_schema_slimming.rs`; `tests/mcp_tool_contract.rs`.

## Objective

Deliver the payload-economy packages M063 did not. M063 moved the default detail, published one
canonical representation per fetch item, published one identifier per card, and made the warning
list honest. It did not shrink the advertised schema, does not yet return a uniform argument-error
envelope, and leaves two bounded tails open.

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

### WP3 — Advertised schema cost (P2, M)

Reduce the `fetch` input schema toward 6,000 characters by moving rarely used option groups into
one referenced `advanced` object, and bring the full `tools/list` toward 26,000 characters. M063
recorded that dropping `outputSchema` would reach 30,229 characters but deletes a contract
enforced by `tests/mcp_2026_protocol.rs` and `tests/mcp_tool_contract.rs`, so this package
needs an explicit decision on the target, recorded here rather than adopted silently. The
build-variant assertion M063 also left out — that a `--no-default-features` build and the default
build advertise different `fetch` options — is part of this package. Acceptance: one fingerprint
re-pin with both values recorded, `tests/docs_tool_names.rs` green, and an advertised-versus-emitted
key test that a captured response's top-level keys are a subset of the advertised properties.

### WP4 — Uniform argument error envelope (P2, S)

Route rmcp deserialization failures through the same `ToolError` conversion seam so every
rejected call returns `{code, message, field, accepted, repair}` with `isError: true`, keeping
`-32602` for an unknown tool name. Hoist `field` and `accepted` out of `repair` so the envelope
carries them. Add the `documents_not_compiled_in` code, keep `pdf_page_out_of_range` out of
`upstream_failed`, and make every hint executable: a hint that names a config key resolves
against `AppConfig`, and a hint that names a command exists in the CLI. Acceptance: a
missing-required and a wrong-typed call for each of the nine tools return the envelope with a
non-empty repair hint, and no plain-text `failed to deserialize` payload remains.

### WP5 — A local selector for `repo_map` (P3, S)

Either accept `symbol` alone for a local workspace request, or state the requirement in the
advertised description; and give `repo_map` a local selector, or state the forge-identity
requirement in the advertised description and in `docs/tool-matrix.md`. The rejection message
names the accepted forms.

### WP6 tail — One identifier per card (P3, S)

A card publishes one identifier. The stable identifier is the documented one, so the duplicate
identifier is the one that goes, and a card whose stable identifier is distinct keeps both. The
removal must not break a caller that reads the stable identifier, so the package decides which
field survives against the published contract rather than against the implementation.

### WP2 tail — Caps with an explicit omitted count (P2, S)

Cap `suggested_fetches` and `next_actions` at their highest-priority entries and report the
omitted count explicitly. M063 made the default detail compact but did not add the counts.

### WP8 tail — Caller character budgets on the container path (P2, S)

`max_chars_per_item` must bound the returned readable text for PDF and container documents
exactly as it does for HTML, at every detail level, and the effective budget must be recorded.
M063 added `total_pages` and `pages_returned`; the budget bound on the compact path is still
unverified.

## Ordering and dependencies

WP3 first, because the advertised size moves with the default detail. WP4, WP5, and the two tails
are independent of each other. Dependencies: hard — none. Interface — M063 (conditionally closed),
M039 (closed), M042 (closed), ADR-0022 (accepted).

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
- A closure record at `plans/closure/agentic-retrieval-integrity/065-status.md` records the
  candidate SHA, the requirement-to-evidence mapping, the gates, deviations, and residual risk.

## Stop conditions and non-goals

Stop and register a separate decision if a package requires a new tool, alias, public argument,
response field, error code, provider, default provider set, or a second fingerprint change. Stop
if WP3 requires M039's invariant to move.

This plan does not reopen M063's delivered packages, does not change retrieval behaviour, and does
not add an inference path.
