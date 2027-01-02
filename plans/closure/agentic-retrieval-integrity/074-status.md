# M074 — Agent-Trial Tool Contract and Diagnostic Correctives — Closure Status

Status: closed

## Source plan and roadmap

- `plans/implementation/agentic-retrieval-integrity/074-agent-trial-contract-and-diagnostic-correctives.md`
- `plans/subsystems/agentic-retrieval-integrity-roadmap.md#milestones`

## Repository baseline reviewed

`9d45cf9` on `release/v0.4.5`, with the tree rebuilt at HEAD before any trial
(`RUSTUP_TOOLCHAIN=1.89.0 cargo build --locked`, binary at 2026-12-02 17:13).

## Implementation commits

- `b0d5ac5` — keep resolved cutoff on brief failure, accept partial trust markers, publish fetch repair shapes.

## Executive finding

M074 is closed. Seven live agent turns on the authorised
`opencode_go/muse-spark-1.3-contributor` route exercised all nine advertised
tools. Six tools behaved correctly end to end; three defects cost the model
real turns and are fixed: `knowledge_brief` now reports a deadline from a
deadline and carries the resolved model facts on failure, a partial
`trust_markers` object no longer fails field by field, and the `fetch`
item-shape error publishes its accepted shapes for structured repair.

The review also settles the question it was asked. `knowledge_brief` does not
fail for `muse-spark-1.3-contributor` on cutoff resolution: the catalog
resolves it to a derived `2026-09-02` cutoff under
`release_date_upper_bound`. The earlier documented failure for this model was
`no_cutoff_resolved`, which knowledge-delta M008 closed; no receipt in this
repository or in `~/eggsearch-evidence` records a different
`knowledge_brief` error for this route before this review.

## Requirement-to-evidence matrix

| Requirement | Evidence | Result |
|---|---|---|
| F1 — a deadline is not reported as a provider failure | `deadline_exhaustion_is_never_reported_as_a_provider_failure`; external replay with `[search].timeout_ms = 1` returned `reason: deadline_exhausted` | pass |
| F1 — the failure payload carries the resolved model facts | `a_derived_cutoff_reaches_the_failure_payload`; the same replay returned `model_resolution.cutoff_date: 2026-09-02`, `cutoff_basis: derived` | pass |
| F2 — a partial `trust_markers` object builds a bundle | `a_partial_trust_marker_object_falls_back_to_defaults`; live probe built `bundle_7ba4f919dd116911` from `trust_markers: {}` | pass |
| F3 — the fetch shape error publishes accepted shapes | `a_rejected_item_shape_publishes_the_accepted_shapes_for_repair`; live probe returned three entries in `repair.accepted` | pass |
| WP4 — the trial is recorded durably | `plans/closure/agentic-retrieval-integrity/evidence/agent-trial-2026-12-02.json`: seven cases, nine tools, `tool_coverage_complete: true` | pass |
| F4 — the undated default provider set | Recorded as a known limitation, not changed | disclosed |
| No new tool, argument, `WarningCode`, default, or schema change | `tests/mcp_tool_contract.rs` 26/26 and `tests/tool_inventory_parity.rs` 5/5 pass with the existing pins | pass |

## Production implementation evidence

- `src/meta/knowledge_delta/execute.rs`: the live loop records
  `deadline_exhausted` on both deadline branches; the all-failed return now
  builds the message from that cause and publishes `reason`,
  `no_temporal_claim`, `not_evidence_of_absence`, `model_resolution`, and
  the accumulated warnings. `BriefFailure::RetrievalFailed` carries a
  structured payload instead of a bare string.
- `src/mcp/tools/knowledge_brief.rs`: the failure arm forwards that payload
  unchanged, so the error code stays `upstream_failed` and the data is no
  longer replaced with two constant flags.
- `src/core/sanitize.rs`: `TrustMarkers` gains container-level
  `#[serde(default)]`. Every field and default is unchanged and serialized
  output is byte-identical.
- `src/mcp/tools/fetch.rs`: `FETCH_ITEM_SHAPE_MARKER` and
  `FETCH_ITEM_SHAPES` are the single source for both the prose message and
  the repair list.
- `src/mcp/tools/common.rs`: `argument_envelope` fills
  `repair.accepted` from those shapes when serde offers no enumeration.

## Verification executed

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib -- deadline_exhaustion       # 1 passed
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib -- a_derived_cutoff          # 1 passed
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib -- a_partial_trust_marker    # 1 passed
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib -- a_rejected_item_shape     # 1 passed
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract           # 26 passed
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test tool_inventory_parity       # 5 passed
RUSTUP_TOOLCHAIN=1.89.0 make check                                                            # exit 0
```

`make check` on the closing tree: 105 suites, 0 failed, 6,816 passed, 32
ignored; `repo-hygiene: ok`, `planning-consistency: ok`,
`catalog-verify: manifest and coverage table are current`.

Negative control: removing `#[serde(default)]` from `TrustMarkers` fails
`a_partial_trust_marker_object_falls_back_to_defaults` with
`missing field text_sanitized`. The two execute-package tests fail to
compile if `retrieval_failure_message` is removed, and assert the derived
cutoff the failure payload carries.

## Invariant review

- No tool, argument, preset, provider, default, configuration key, or
  `WarningCode` changed.
- The advertised schema and fingerprint did not change: `mcp_tool_contract`
  and `tool_inventory_parity` pass against the existing pins.
- Failure is still reported as a hard error and still carries
  `not_evidence_of_absence`; the change is which fact it names.
- `TrustMarkers` keeps every field and every default; only deserialization
  tolerance widened.

## Failure and recovery review

The three defects were themselves failure-path defects, and each is now
covered by a test that exercises the failure rather than the success path.
Recovery for an agent is unchanged in kind: the error is still repairable, but
now names the right cause and, for a resolved model, the cutoff it already
knows.

## Migration and compatibility review

- `knowledge_brief`: the `upstream_failed` message text changes on the
  deadline path only. The genuine all-provider message is byte-identical. The
  error `data` gains `reason`, `model_resolution`, and `warnings`; no
  field is removed, so a caller reading `no_temporal_claim` or
  `not_evidence_of_absence` is unaffected.
- `build_evidence_bundle`: inputs that deserialized before still do;
  inputs that failed now succeed. No response shape changed.
- `fetch`: `repair.accepted` gains entries; `message`, `code`, and
  `field` are unchanged.

## Security review

No new network path, credential, or trust boundary. The trial driver read the
route credential from the OpenCode store and never printed, logged, or
committed it. The committed trial record excludes fetched page text, provider
payloads, and raw tool arguments.

## Documentation and operations

- `docs/agent-workflows.md` names the failure payload's `reason` values
  and states that a resolved cutoff is published even when retrieval fails.
- The trial record is committed under the closure evidence directory; the
  method (an OpenAI-compatible tool loop against `mcp stdio` with the
  advertised schemas) is described in § Verification executed.

## Deviations

1. The plan's WP1 acceptance named a test whose adapter never answers within
   the aggregate deadline. The implementation proves that condition with a
   helper-level test plus an external replay against a 1 ms
   `[search].timeout_ms`, because the in-repo mock adapter answers
   instantly and a timing-based integration test would be flaky. The external
   replay is recorded here rather than as a suite test.
2. The plan expected one durable record per turn; the record is one file with
   seven cases, so a reader sees coverage across all nine tools in one place.

## Known limitations

1. **F4 is disclosed, not fixed.** Under the shipped default provider set no
   provider advertises `result_timestamps`, so a live brief reports
   `empty_state_reason: no_dated_sources` and emits no delta.
   `knowledge_brief` has no `providers` argument, so an agent cannot select
   `hn_algolia` for itself. Changing either is a contract decision this
   milestone did not take.
2. The review is seven turns on one route with one model. It establishes that
   the surface works under a real model; it does not establish consumer
   quality, provider attribution, or cross-model behaviour.
3. The deadline path still returns a hard error. An agent that retries may
   succeed, because the aggregate budget is shared across subqueries. Making
   the budget per-subquery is not in scope.
4. The `fetch` repair now names three shapes, but a model that double-encodes
   `items` as a string still pays one failed call. Accepting the string was
   not taken, because it would hide a model-side error.

## Unresolved findings by severity

- **High:** none.
- **Medium:** F4 (no reachable timestamp-capable provider under defaults).
- **Low:** the aggregate-deadline budget is shared across subqueries, so one
  slow provider can consume the whole brief budget.

## Roadmap disposition

M074 is closed. The workstream returns to `closed` with M001–M074 closed and
nothing `ready`.

## Registry updates

- `plans/registry.md`: the workstream row records `closed; M001–M074 closed`
  and revision 12 records the trial and the correction; the milestone row is
  `closed` with this record.
- `plans/subsystems/agentic-retrieval-integrity-roadmap.md`: status line,
  dependency graph, milestone row, and § 9 record M074 closed.

## Recommendation

Keep the three fixes. Treat F4 as the next decision rather than a defect: if
agents are expected to get deltas from a default install, the tool needs a
provider-selection surface or a timestamp-capable default, and both are
contract changes that deserve their own milestone. Re-run the trial after any
tool-surface change, and extend it to a second model before making any claim
about cross-model behaviour.
