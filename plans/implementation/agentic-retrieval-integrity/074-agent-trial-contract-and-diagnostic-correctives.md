# M074 — Agent-Trial Tool Contract and Diagnostic Correctives

Status: closed
Date: 2026-12-02
Subsystem: agentic retrieval integrity
Milestone class: invariant (agent-facing contract)
Baseline: commit `9d45cf9` on `release/v0.4.5`
Corrects: knowledge-delta M004 (honest brief diagnostics, closed) and MCP tool surface succession M003
(structured output and bounded schemas, closed). Neither milestone is reopened and none of their
acceptance criteria is withdrawn; this plan records defects that extend delivered requirements.
Closure: `plans/closure/agentic-retrieval-integrity/074-status.md`

Decision authority: `plans/003-planning-process.md` §7. The constraint set inherited from M068 stands:
no new `WarningCode`. No tool, argument, preset, provider, default, or advertised-schema change
without an authorised fingerprint re-pin recorded in the closure record.
References: `src/meta/knowledge_delta/execute.rs`; `src/mcp/tools/knowledge_brief.rs`;
`src/core/sanitize.rs`; `src/core/evidence_bundle.rs`; `src/mcp/tools/fetch.rs`;
`src/mcp/tools/evidence_bundle.rs`; `docs/agent-workflows.md`; `architecture/mcp.md`;
`docs/test-inventory.md`; `architecture/testing.md`.

## Objective

Make the advertised tool surface survive a real model driving it, and make `knowledge_brief` state
what it knows about a model even when retrieval fails.

The review that motivates this milestone ran seven live turns on the authorised
`opencode_go/muse-spark-1.3-contributor` route against the nine advertised tools, with the current
tree's `mcp stdio` server as the tool provider. Six tools behaved correctly end to end. Three
defects cost the model real turns, and one of them made `knowledge_brief` — the tool the review was
asked about — return nothing about a model whose cutoff the server had already resolved.

## Current implementation evidence

Measured 2026-12-02 against the working tree at `9d45cf9`, binary rebuilt at HEAD, route
`opencode_go/muse-spark-1.3-contributor`. Receipts are recorded under § Live trial record.

### F1 (high) — `knowledge_brief` reports a provider failure it did not observe, and drops the resolved cutoff

`execute.rs:159-165` breaks the subquery loop when the aggregate deadline expires. `providers_ok`
stays zero because no response was counted yet. `execute.rs:201-205` then returns
`BriefFailure::RetrievalFailed("every selected provider failed; ...")`. The two outcomes are
different facts and only the second is true on the deadline path.

Observed three times with identical arguments
`{"model_id":"muse-spark-1.3-contributor","topic":"model muse-spark-1.3-contributor"}`:
one call returned `upstream_failed` after 8.0 s, two returned the resolved cutoff
`2026-09-02`, `cutoff_basis: derived`, `policy: release_date_upper_bound`. 8.0 s is
`search.timeout_ms`, not a provider timeout.

The error payload carries only `no_temporal_claim` and `not_evidence_of_absence`
(`src/mcp/tools/knowledge_brief.rs`). It drops `model_resolution` and the coverage accounting, so an
agent asked whether a model's cutoff is published or derived cannot answer from a failed call even
though `resolve_cutoff` had already produced the answer at `execute.rs:124-131`.

The live-model turn `kd-01` is the user-visible consequence: the agent reported "cutoff status:
unknown" for a model the server resolves.

### F2 (medium) — a partial `trust_markers` object is rejected one field at a time

`TrustMarkers` (`src/core/sanitize.rs:44-58`) declares five fields with no `#[serde(default)]`,
while the advertised schema presents `trust_markers` as an open object
(`additionalProperties: true`). Any partial object therefore fails:

- `fetches[].trust_markers = {"injection_hits": 0}` → `missing field 'text_sanitized'`
- `fetches[].trust_markers = {}` → `missing field 'text_sanitized'`
- `sources[].trust_markers = {"text_sanitized": true}` → `missing field 'text_truncated'`

Omitting `trust_markers` entirely succeeds. The type derives `Default`, so the strictness is
accidental.

The live-model turn `ev-01` paid two failed `build_evidence_bundle` calls for this and succeeded only
after dropping `fetches` altogether.

### F3 (medium) — the fetch item-shape error publishes no structured repair

`src/mcp/tools/fetch.rs:150-163` puts the three accepted shapes in the human-readable `message` and
leaves `repair.accepted` empty:

```
{"code":"invalid_request","field":"items","message":"... accepted shapes: {...}","repair":{"accepted":[],"field":"items"}}
```

An agent repairing from `structuredContent` gets no candidate shape. Three of three live first
attempts at `fetch` failed identically: the model sent `items` as a JSON-encoded string
rather than an object, then recovered from the prose.

### F4 (low, disclosed not fixed) — `knowledge_brief` cannot reach a timestamp-capable provider

The shipped default provider set advertises no `result_timestamps`, so every default-configured live
brief reports `empty_state_reason: no_dated_sources` with `timestamp_capable_providers: []`
(knowledge-delta M004, `plans/closure/knowledge-delta/004-status.md`). `knowledge_brief` has no
`providers` argument, so an agent cannot select `hn_algolia` for itself; only an operator editing
`default_providers` can. This milestone records the gap and does not add an argument.

### Why the original verification missed each finding

The brief's deadline path had no test: every brief test drives a mock adapter that answers instantly,
so `providers_ok` is always non-zero when the loop ends and the misattributed message is
unreachable. M004 verified that a zero-card response names its reason; it did not verify that a
deadline-exhausted response names the right one.

`TrustMarkers` was tested as an output type and as a server-populated input. No test handed it a
partial object from outside, which is the only shape a model can produce from an open-object schema.

The fetch shape error was tested for its message, not for its `repair` payload. The tool-surface
evaluation scores tool selection, never invocation repair.

## Contract and invariants

- No new tool, argument, preset, provider, default, configuration key, or `WarningCode`.
- The error code for a failed live brief stays `upstream_failed`. Only its message and `data` change.
- `model_resolution` is published on the failure path in the same shape the success path uses.
- `TrustMarkers` keeps every field and every default; only deserialization tolerance widens. A
  serialized `TrustMarkers` is byte-identical to today.
- The advertised schema and the advertised fingerprint do not change. If any package would change
  them, it stops and returns a decision instead of re-pinning silently.
- Failure is never reported as an evidence-of-absence claim: `no_temporal_claim` and
  `not_evidence_of_absence` stay on the error payload.

## Work packages

### WP1 — Separate deadline exhaustion from provider failure and keep the resolved facts (P1, M)

In `execute.rs`, track why the live loop ended. On the deadline branch set an explicit cause; when
the loop ends with no successful provider, choose the message from the cause:

- deadline expired or was interrupted before any response completed → a message that states the
  aggregate deadline expired and that this is not evidence of absence;
- every provider responded and failed → the existing message.

Carry `model_resolution` (built from the resolved `cutoff`, the same shape the success path
publishes) and the coverage accounting available at that point into the failure payload, and publish
it through `BriefFailure::RetrievalFailed` from `src/mcp/tools/knowledge_brief.rs`.

Acceptance: a brief whose adapter never answers within the aggregate deadline returns
`upstream_failed` carrying `model_resolution.cutoff_date` for a derivable model and a message that
does not claim every provider failed; a brief whose every provider genuinely fails keeps the existing
message; a brief that resolves no cutoff publishes `no_temporal_claim: true`.

### WP2 — Accept partial trust markers on bundle input (P1, S)

Add container-level `#[serde(default)]` to `TrustMarkers` so a partial or empty object deserializes to
its defaults, and confirm every existing deserialize site still accepts today's full object.

Acceptance: `fetches[].trust_markers = {}`, `{"injection_hits":0}`, and
`sources[].trust_markers = {"text_sanitized":true}` all build a bundle; a full object is unchanged;
the serialized output of a rebuilt bundle is byte-identical for identical input.

### WP3 — Publish the accepted shapes in the fetch repair payload (P2, S)

Populate `repair.accepted` with the three accepted item shapes for the shape error, reusing
`ACCEPTED_FETCH_ITEM_SHAPES` as the single source so the prose and the structured list cannot drift.

Acceptance: the error for a non-object `items` value carries three entries in `repair.accepted`, and
they equal the shapes named in `message`.

### WP4 — Record the trial and the review durably (P1, S)

Add the sanitized trial record to `plans/closure/agentic-retrieval-integrity/evidence/`: one JSON per
turn with the case id, model route, tool names, argument shape class (not raw fetched text), error
codes, and durations. Record the review narrative in the closure record. No fetched content, no
credentials, and no provider payloads are committed.

Acceptance: each of the nine advertised tools appears at least once across the record; every defect
above cites a case id.

### WP5 — Verification (P1, S)

Add or extend regression tests for WP1, WP2, and WP3, then run the gate.

Acceptance: each new test fails when its fix is reverted, and `make check` passes.

## Ordering and dependencies

WP1, WP2, and WP3 are independent. WP4 lands with the implementation. WP5 runs last.

Dependencies: hard — none. Interface — knowledge-delta M004 (closed), MCP tool surface succession M003
(closed).

## Verification

```bash
cargo test --locked --all-features --test knowledge_delta_brief
cargo test --locked --features mock --test mcp_tools
cargo test --locked --all-features --test mcp_tool_contract
cargo test --locked --all-features --test tool_inventory_parity
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Acceptance criteria

- A deadline-exhausted live brief does not claim every provider failed, and it publishes the resolved
  `model_resolution`.
- A genuine all-provider failure keeps its existing message and stays a hard error.
- A partial or empty `trust_markers` object builds a bundle on both `sources` and `fetches`.
- The fetch shape error carries the accepted shapes in `repair.accepted`.
- No advertised-schema or fingerprint change; no new tool, argument, or `WarningCode`.
- The live trial record covers all nine advertised tools and is committed under the closure evidence
  directory.
- `make check` passes on the candidate.

## Stop conditions and non-goals

Stop and register a decision if keeping `model_resolution` on the failure path would change the
`upstream_failed` shape in a way a caller matches on, if widening `TrustMarkers` changes any
serialized output, or if any package would change the advertised schema or fingerprint.

This milestone does not add a `providers` argument to `knowledge_brief`, does not change the
empty-state vocabulary, does not relax `all_sources_at_or_before_cutoff` or any cutoff rule, does not
change a default provider set, and does not re-litigate knowledge-delta M004's decision that an
undated default set reports `no_dated_sources`.
