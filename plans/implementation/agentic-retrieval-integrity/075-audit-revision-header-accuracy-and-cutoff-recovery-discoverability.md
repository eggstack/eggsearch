# M075 — Audit Revision-Header Accuracy and Cutoff-Recovery Discoverability

Status: closed
Date: 2026-12-02
Subsystem: agentic retrieval integrity
Milestone class: invariant (agent-facing recovery contract; planning record accuracy)
Baseline: commit `8fb8087` on `release/v0.4.5`
Corrects: agentic retrieval integrity M073 (planning-status reconciliation, closed) and M074
(agent-trial tool contract and diagnostic correctives, closed), and knowledge-delta M004 (honest
brief diagnostics, closed). None of them is reopened and none of their acceptance criteria is
withdrawn; this plan records defects that extend delivered requirements.
Closure: `plans/closure/agentic-retrieval-integrity/075-status.md`

Decision authority: `plans/003-planning-process.md` §7. The constraint set inherited from M068 and
M074 stands: no new `WarningCode`, tool, preset, provider, default, or advertised-schema change
without an authorised fingerprint re-pin recorded in the closure record. This milestone adds one
constraint of its own: it must not add a hidden argument either.
References: `plans/closure/agentic-retrieval-integrity/workstream-audit-2026-12-01.md`;
`src/mcp/tools/knowledge_brief.rs`; `src/core/knowledge_delta.rs`;
`src/meta/knowledge_delta/execute.rs`; `src/meta/knowledge_delta/plan.rs`;
`docs/knowledge-delta-cutoffs.md`; `docs/agent-workflows.md`; `docs/tool-matrix.md`;
ADR-0020; `packaging/check-planning-consistency.py`.

## Objective

Two bounded requirements.

1. The agentic retrieval integrity workstream audit claims `revision 9` in its header while the
   document carries a `## Revision 10` and a `## Revision 11` section. Correct the header and add
   the guard that makes the class non-recurring.
2. Investigate the requested silent manual-cutoff capability for `knowledge_brief`, record whether
   it can resolve the outstanding cutoff issue, and deliver the recovery the request actually
   needs without changing the canonical schema.

## Investigation finding — the capability already exists, and it is advertised

The requested hidden capability is already shipped as a public argument, so a silent duplicate
would not add a capability; it would add a second, weaker path to one that exists.

- `knowledge_brief` advertises an optional `cutoff_override` object with four required
  subfields, `date`, `precision`, `source`, and `reason`
  (`src/mcp/tools/knowledge_brief.rs:26-28`; ADR-0020 §Proposed decision). It is deserialized from
  the wire (`KnowledgeBriefArgsWire`, `src/mcp/tools/knowledge_brief.rs:57`) and validated by
  `parse_caller_override` (`src/core/knowledge_delta.rs:1035`).
- Resolution order is the caller `cutoff_override`, then the operator
  `[knowledge_delta.cutoffs]` entry, then the bundled verified catalog (`docs/config.md:735`). A
  manual cutoff therefore already wins over every other source, and a brief with no `model_id`
  at all can resolve one: an absent or unrecognized `model_id` is explicitly not an error
  (ADR-0020).
- A hidden alias is declined for four recorded reasons. It would contradict the request contract
  ADR-0020 enumerates. It would bypass `precision`, `source`, and `reason`, which the comparison
  rule depends on: a bare date carries `unknown` precision, every comparison is then
  `indeterminate`, and the call returns fewer deltas than it does today. It would undo the
  near-miss guard that already routes `cutoff`, `knowledge_cutoff`, and `cutoff_date` to a
  repairable `invalid_semantic_value` naming `cutoff_override` (`CHANGELOG.md:41`,
  `tests/knowledge_delta_brief.rs:57`). And it would create a Rust-only argument the typed Python
  surface does not mirror (`bindings/python/python/eggsearch/types.py:454`).
- A manual cutoff cannot by itself make a default live brief emit deltas. A delta needs a resolved
  cutoff and a provider-declared publication timestamp, and the shipped keyless scrapers yield
  cards with no declared timestamp, so the empty state stays `no_dated_sources` with
  `timestamp_capable_providers: []` (M074 F4; knowledge-delta M004). What a manual cutoff fixes is
  `no_cutoff_resolved` whenever a selected card declares a timestamp; advertising
  `result_timestamps` decides only whether that comparison is marked unverified. The M010 fixture
  already records `no_cutoff_resolved` with `dated: 2` and
  `timestamp_capable_providers: ["hn_algolia"]`, where the cutoff was the only missing ingredient.

What is actually missing is the hint at the failure point. The `no_cutoff_resolved` warning reads
`no model or caller cutoff resolved; dated sources cannot be compared`
(`src/meta/knowledge_delta/execute.rs:652-654`). It names the concept, never the argument and never
its four required subfields, and ADR-0020 forbids `next_actions` from naming `knowledge_brief`, so
an agent that omits `model_id` and does not already know the argument is left with
`research_search` alone. The only path that names the argument today is the near-miss rejection,
which requires the agent to guess a wrong field first.

A missing cutoff is already not a failure, and this milestone keeps it that way: the call succeeds,
carries `empty_state_reason: no_cutoff_resolved`, `no_temporal_claim: true`, and a warning.

### Why the original verification missed each finding

The audit header was never compared against the document body. M073 added a guard that compares a
plan's `Status:` header with its own closure record; it does not read the audit document, and the
audit's own header had already been left behind by revisions 10 and 11.

M004 verified that a zero-card response names its reason, not that the reason carries a usable
repair. No test asserted that the warning names the argument that would unblock the call, so the
response could name the state and still leave the agent stuck.

## Contract and invariants

- No new tool, argument (advertised or hidden), preset, provider, default, configuration key, or
  `WarningCode`.
- `cutoff_override` keeps all four required subfields and its current validation: non-empty
  `reason` and `source`, `precision` within `day`, `month`, `year`, `unknown`, and no
  `provider_official` label.
- An absent `cutoff_override` is never an error, and an unresolvable cutoff stays a successful
  response with `empty_state_reason: no_cutoff_resolved`.
- `next_actions` keeps naming only `fetch` and `research_search` (ADR-0020).
- The advertised schema and the advertised fingerprint do not change.
- The warning keeps its reason code and its `knowledge_brief_no_cutoff_resolved:` prefix; only its
  text extends.
- The audit document keeps every recorded revision. The header is corrected, never rewritten as if
  revision 9 had not existed.
- A caller-supplied cutoff stays the caller's claim. It is never promoted to a provider-official
  value, and never inferred from the transport, user agent, or router.

## Work packages

### WP1 — Correct the audit header (P1, S)

`plans/closure/agentic-retrieval-integrity/workstream-audit-2026-12-01.md:3` claims `revision 9`
while `## Revision 10` and `## Revision 11` sections exist. Extend the header's revision
enumeration through 11 and keep the withdrawal history intact.

Acceptance: the header's revision number equals the highest `## Revision N` heading, and every
revision from 1 to 11 is accounted for, either by an outcome clause or by a withdrawal clause.

### WP2 — Guard the audit header against recurrence (P2, S)

Extend `packaging/check-planning-consistency.py` with a check over
`plans/**/workstream-audit-*.md`: the revision the header claims must equal the highest
`## Revision N` section, and the check fails closed naming both numbers.

Acceptance: the check passes on the corrected tree, fails with both numbers named when the header is
seeded back to 9, and leaves every existing repository-hardening assertion passing.

### WP3 — Name the recovery argument where the cutoff fails to resolve (P1, M)

Extend the `no_cutoff_resolved` warning text so it names `cutoff_override` and its four subfields.
Do not change the reason code or the prefix, do not add a response key, and do not touch
`next_actions`. The warning is the only surface ADR-0020 leaves available for this.

`tests/fixtures/m010/published-only-responses.json` pins the current text byte for byte, so the
package includes that re-pin and the closure record names it as the one authorised fixture change.

Acceptance: a brief that resolves no cutoff and omits `cutoff_override` still succeeds, and its
warning names the argument and all four subfields; a brief with a valid `cutoff_override`, a
timestamp-capable provider, and a selected dated card after that cutoff emits a delta; the re-pinned
fixture differs from the previous one only in the warning string.

### WP4 — Record the declined hidden capability and the F4 boundary (P1, S)

Add the operator-facing note to `docs/knowledge-delta-cutoffs.md` and `docs/agent-workflows.md`:
`cutoff_override` is the single manual-cutoff path; a manual cutoff does not create dated evidence,
so under the shipped default provider set the empty state is still `no_dated_sources`; and the tool
never accepts a bare date.

Acceptance: both documents agree with the emitted text, and no document advertises a second cutoff
argument.

### WP5 — Verification (P1, S)

Add the regression tests for WP1, WP2, and WP3 and run the gate.

Acceptance: the WP2 guard test fails when the header is seeded stale, the WP3 test fails when the
warning loses the argument name, and `make check` passes.

## Ordering and dependencies

WP1 precedes WP2: the guard must pass on the corrected document. WP3 and WP4 land together. WP5 runs
last.

Dependencies: hard — none. Interface — M073 (closed, the status-header guard this extends), M074
(closed, the F4 record this cites), knowledge-delta M004 (closed), ADR-0020 (accepted).

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_quality
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test tool_inventory_parity
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Acceptance criteria

- The audit header's revision claim equals the highest revision section.
- The new guard fails when the header is seeded stale and passes on the corrected tree.
- A brief with no `model_id` and no `cutoff_override` succeeds, and its warning names
  `cutoff_override` with `date`, `precision`, `source`, and `reason`.
- A brief with a valid `cutoff_override` emits a delta when a selected dated card falls after the
  supplied cutoff, and reports `no_dated_sources` rather than an absence claim when no selected
  provider advertises a timestamp.
- The advertised schema, fingerprints, and argument set are unchanged: `mcp_tool_contract` and
  `tool_inventory_parity` pass without a re-pin.
- `KnowledgeBriefArgs` gains no field the advertised schema omits, other than the existing
  `cutoff_field_near_miss` detector.
- The documentation agrees with the emitted text.

## Stop conditions and non-goals

Stop and return a decision if naming the subfields would change the advertised schema, a fingerprint
pin, or an emitted key set; if the M010 re-pin would change any byte other than the warning string;
or if the audit header cannot be corrected without discarding a recorded revision.

Non-goals: adding a `providers` argument; changing the default provider set; accepting a bare
`cutoff`, `knowledge_cutoff`, or `cutoff_date` string; making an absent `cutoff_override` an
error; inferring the model cutoff from the transport, user agent, or router; accepting a model's
self-reported cutoff as provider-official.
