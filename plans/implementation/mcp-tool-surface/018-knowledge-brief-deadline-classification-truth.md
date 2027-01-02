# M018 — Knowledge Brief Deadline Classification Truth

Status: closed
Date: 2026-12-08
Owner: MCP tool-surface retrieval truth (`knowledge_brief` deadline attribution, per-attempt cap)
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `eedc91e` (`release/v0.4.5`, M015, M016, and M017 closed), the tree the 2026-12-08 post-closure audit examined.
Predecessors (closed, not reopened): M009, M015. This plan completes M009's deadline-counter requirement at the
site M015 created. It withdraws no M009 or M015 acceptance criterion and does not reopen M015's budget split.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M018. Registered by the
2026-12-08 post-closure audit of `eedc91e`, which re-read the M015 delivery, re-ran the focal suites, and
re-ran three `knowledge_brief` probes on the shipped binary through the client-owned stdio surface.
Evidence: `~/eggsearch-evidence/2026-12-08/m015-m017-audit/` (probe identifiers, date, version, binary
identity, and the `none` egress class in its `manifest.json`) and
`~/eggsearch-evidence/2026-12-07/trial-r9/fixed/` (the retained M015 closing re-trial).

## Long-term requirements

- `plans/000-long-term-specification.md`: a bounded retrieval result states its bound, and an empty result
  says why it is empty without claiming that nothing exists.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a deadline, an absence, and a retrieval failure are
  distinct outcomes and must not be reported as one another. A counter that names one of them must count
  the attempts that belong to it.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (keyless deterministic retrieval).
- ADR-0020 (cutoff-aware knowledge brief).
- ADR-0029 (cutoff evidence tiers and derived upper bounds).

## Primary class

Corrective: one unclosed M009 requirement and one incomplete M015 delivery, found by an audit of a tree
that had already passed its gate. Neither depends on a specific provider: the defect is which ledger the
brief reads, not the health of any upstream.

## Objective

A `knowledge_brief` attempt that the aggregate-deadline share cut must be counted as a deadline
interruption, not as a provider timeout, and an empty result caused by those cuts must say
`retrieval_deadline_exhausted` instead of `retrieval_failed`. The empty-state vocabulary, the warning
text, the budget split, and the advertised surface stay unchanged.

## Readiness

Ready. The defect is reproduced from retained payloads at `eedc91e`, the correct per-provider
distinction already exists one layer down in the adapter, and no provider id needs to be named to fix it.

## Current implementation evidence at the baseline

### F1 — The aggregate-deadline inference never fires on the web path

`src/meta/knowledge_delta/execute.rs:269-272` sets `attempt_deadline_interrupted` only when a response
warning's message starts with `request_deadline_exceeded:`. That warning is produced by
`push_deadline_warning` (`src/meta/adapter/execution.rs:107`), whose only production call sites are the
repository planner (`src/meta/adapter/repo.rs:371`), the research planner
(`src/meta/adapter/research.rs:109`), and the security planner (`src/meta/adapter/security.rs:105`). The
web fan-out publishes no such warning, so the flag is `false` on every web attempt.

`record_attempts` receives that flag (`execute.rs:287-294`) and converts a `timeout` failure into
`InterruptedByDeadline` only when it is set (`:839-850`). With the flag false, a cut attempt becomes
`TimedOut` (`:846`), so `deadline_interrupted_count` stays 0 and `timed_out_count` absorbs the cuts.

### F2 — The counter disagrees with the warning it is printed beside

M009's requirement is that a brief's deadline counter agrees with its deadline warning. The retained M015
closing re-trial shows the disagreement at `eedc91e`:

| Probe | Elapsed | Attempted | Completed | `timed_out_count` | `deadline_interrupted_count` |
|---|---:|---:|---:|---:|---:|
| `x10-kb-override-prefer-live` | 4,941 ms | 20 | 8 | 12 | 0 |
| `t12-kb-model-canonical` | 4,143 ms | 20 | 4 | 13 | 0 |
| `m06-minimax-none` | 4,076 ms | 20 | 4 | 7 | 0 |

Every one of those payloads carries the M015 warning `aggregate budget of 15000 ms was split into 11250 ms
retrieval and 3750 ms dated-evidence fetch`, and every one reports zero interruptions while 7 to 13
attempts were cut inside that split. The failure count is larger still — `failed_job_count` is 12 on `x10`
and 16 on `t12` and `m06` — so a caller reading `timed_out_count` or `failed_job_count` alone attributes to
the providers what the brief's own budget did.

### F3 — The adapter already makes the distinction the brief discards

The fan-out holds one deadline (`src/meta/adapter/web.rs:566`), aborts the tasks still running at it
(`:574-581`), and appends `InterruptedByDeadline` rows with `deadline_interrupted: true` for every queried
provider that never answered (`:409-435`). `SearchFanout.deadline_interrupted` records that at least one
provider was cut (`:627`, `:641-647`). That ledger is the truth the brief needs, and it does not reach
`WebSearchResponse` (`src/meta/response.rs:24-58`): no field carries it, so the brief rebuilds its own
ledger from `providers_queried` and `providers_failed` and loses the attribution.

The same block also synthesizes a `timeout` failure with the message `provider timed out`
(`web.rs:411-415`) for a provider the adapter itself aborted. That message is not wrong about the
outcome — the provider did not answer in time — but it is not evidence that the provider was unhealthy,
and it is the only per-provider signal the brief currently sees.

### F4 — The all-cut empty state can still name a provider failure

`execute.rs:586-591` selects `retrieval_failed` when `zero_provider_live && !deadline_exhausted`, and
`deadline_exhausted` is set only by the loop-level guards (`:227-239`, `:255-267`) or by the fetch phase.
A per-attempt cut never sets it, so a brief whose every provider was cut reports `retrieval_failed` — a
provider outcome — for a budget outcome.

This branch was **not observed live**. Every retained probe with cut attempts still had at least one
provider complete (`x10` completed 8, `t12` completed 4), so `zero_provider_live` stayed false. The branch
is reachable and the fix must cover it; it is recorded here as reachable-unobserved, not as a live
finding.

### Why the original verification missed it

M015's acceptance criteria bounded a single attempt and made the fetch pass reachable. Neither named the
counter, and the one test that bounds an attempt pins the defect as the expected outcome:
`tests/knowledge_delta_brief.rs:762` (`a_per_attempt_timeout_preserves_fast_provider_results_and_names_the_split`)
asserts `timed_out_count >= 1` at `:793-796` and `attempt_outcome == "timed_out"` at `:797-803` for the
hanging `duckduckgo` provider. The fixture cannot even distinguish the two causes: `state()` builds the
adapter with a 5,000 ms global timeout (`:28-32`) while the M015 cap resolves to
`clamp(11,250 / 2, 250, 5,000) = 5,000` ms, so the two bounds are equal and the assertion is satisfied by
either. M015 also inherited M009's counter assertion
(`aggregate_deadline_reports_interrupted_live_retrieval_without_claiming_absence`, `:866-907`), which
passes only because that fixture has no fetcher, so no split applies and the loop-level guard — not the
per-attempt cap — sets `deadline_exhausted`. The counter's agreement was therefore tested on the one path
where the inference still fires.

## Invariants that must not regress

- The `coverage.empty_state_reason` vocabulary is unchanged; `not_evidence_of_absence` keeps its meaning
  and its placement.
- `deadline_interrupted_count` equals the number of `InterruptedByDeadline` rows the brief publishes, and
  it agrees with the deadline warnings the brief prints (the M009 rule).
- A provider that reports its own timeout is still `timed_out`; a provider that returns a rate limit,
  a blocked page, or a parse failure keeps its own outcome.
- M015's split, its floor and ceiling, its warning text, and the reachability of the dated-evidence fetch
  are unchanged. The per-attempt divisor is M021's subject and is untouched here.
- `refresh: "index"` and `related_topics` behavior is unchanged.
- The advertised surface does not move: 9 tools, 34,049 bytes, sha256
  `f053072e34740ed5aca20a08f936f4d2fb309f2760c96e7e2355edf7b6fd2067`, fingerprint `bab346d4c88b2bc2`;
  compact 21,734 bytes; all definitions 34,039 bytes.
- No new MCP argument, warning code, or advertised output-schema property.

## In scope

- `src/meta/response.rs`: the additive carrier for the fan-out's cut providers, if the chosen mechanism
  needs one.
- `src/meta/adapter/web.rs`: publishing the attribution the fan-out already computes.
- `src/meta/knowledge_delta/execute.rs`: `record_attempts` classification and the `empty_state_reason`
  truth table.
- Focused tests in `tests/knowledge_delta_brief.rs` and the in-module adapter tests.
- The four M015 test-name corrections listed under "Record corrections".

## Out of scope

- The per-attempt divisor and `MAX_ATTEMPT_MS` (M021).
- The reserve, its floor and ceiling, and the split warning text (delivered by M015, not reopened).
- A per-call `timeout_ms` argument on `knowledge_brief` (the M007 decision stands).
- Any change to the `provider timed out` failure message or to `error_class: timeout`; the adapter's
  failure vocabulary is not what is being corrected.
- New providers, provider-specific tuning, ranking, or cutoff derivation.
- Index-backed briefs and Yahoo zero-result classification.

## Required production changes

### WP1 — Carry the fan-out's per-provider attribution to the brief (invariant, M)

Publish, per web attempt, which queried providers were cut by the caller-supplied deadline. Two
mechanisms are acceptable and the choice is recorded in the closure record with its reason:

1. **Preferred — consume the adapter's ledger.** `WebSearchResponse.evidence_postprocess.retrieval_summary`
   already summarizes `web_search_attempts`; if its per-dimension rows carry `provider_id` and
   `attempt_outcome`, the brief joins its own rows to them and adds no field at all.
2. **Fallback — an additive field.** If the summary cannot be joined per provider, add the cut provider
   ids to `WebSearchResponse` from the block at `web.rs:409-435` (for example a
   `Vec<String>` of cut providers). Additive metadata only: no advertised property, no serialization
   change on the MCP surface.

A call-level boolean is not sufficient. `MockFailure::Timeout` returns a provider-raised timeout without
being cut, so a single flag would relabel it; the acceptance test in WP4 exists to fail that design.

Acceptance: for a fan-out where one provider is aborted at the deadline and one returns its own timeout
error, the brief can name the aborted provider and cannot name the other.

### WP2 — Classify a cut attempt as a deadline interruption (invariant, M)

In `record_attempts` (`execute.rs:825-876`), a `timeout` failure belonging to a cut provider becomes
`InterruptedByDeadline` with `deadline_interrupted: true` and keeps `error_class: timeout`. A `timeout`
failure not belonging to a cut provider stays `TimedOut`. The existing `deadline_interrupted_by_call`
parameter either gains the per-provider set or is replaced by it; either way the warning-prefix inference
(`:275-278`, shifted from `:269-272` by this milestone's own edit) stops being the only source and is
retained only as a fallback for an adapter that publishes no better signal — and that fallback is disclosed in the code path's own test.

Acceptance: a run with one aborted provider and one provider-raised timeout reports exactly one
`interrupted_by_deadline` row and exactly one `timed_out` row.

### WP3 — Make the empty state name the budget, not the providers (invariant, S)

Rewrite the selection at `execute.rs:586-610` as an ordered truth table:

1. `cutoff.is_none()` → `no_cutoff_resolved` (unchanged).
2. `zero_provider_live && cutoff.is_some() && at least one attempt was cut` → `retrieval_deadline_exhausted`.
3. `zero_provider_live && cutoff.is_some() && no attempt was cut` → `retrieval_failed` (unchanged).
4. the loop-level `deadline_exhausted` branch and the existing ladder (unchanged).

Rule 2 must not fire when the cuts accompanied a completed provider that produced no dated card:
`zero_provider_live` gates it, so the existing `no_dated_sources` outcome for `t12` — four completed
providers, sixteen failures — is preserved.

Acceptance: the all-cut fixture reports `retrieval_deadline_exhausted` with `deadline_interrupted_count > 0`
and `not_evidence_of_absence: true`; the `t12`-shaped fixture keeps `no_dated_sources`.

### WP4 — Tests and negative controls (invariant, M)

Update `a_per_attempt_timeout_preserves_fast_provider_results_and_names_the_split` so it asserts the
outcome the plan requires (`deadline_interrupted_count >= 1`, and the hanging provider recorded as
`interrupted_by_deadline`), and separate the two 5,000 ms bounds in that fixture so the cap — not the
adapter default — is what binds. Add:

- `a_provider_raised_timeout_stays_a_provider_failure`: a hanging provider plus a `MockFailure::Timeout`
  provider under one cap; only the hanging provider is an interruption.
- `all_providers_cut_reports_the_deadline_not_a_failure`: every provider aborted at the cap, cutoff
  resolved, no results; `retrieval_deadline_exhausted`, counter equals the aborted count.
- `a_completed_no_card_retrieval_keeps_no_dated_sources`: the `t12` shape (cuts plus completions, no dated
  card) keeps `no_dated_sources` and does not become a deadline claim.
- `an_index_brief_reports_no_interruption`: `refresh: "index"` keeps `deadline_interrupted_count` at zero.

### WP5 — Record corrections in the closed M015 plan and record (S)

The M015 plan's "Required tests" list (`plans/implementation/mcp-tool-surface/015-knowledge-brief-retrieval-budget-and-dated-evidence-fallback.md:192-195`)
and `plans/closure/mcp-tool-surface/015-status.md` (`:18`, `:19`, `:28`, `:29`, `:30`) cite four test
names that exist in no file. Correct each citation in place, leaving status and conclusions untouched (the
M008 precedent):

| Cited name | What exists | Location |
|---|---|---|
| `brief_reserves_fetch_time_and_samples_undated_candidates` | `undated_fallback_fetches_when_no_provider_advertises_timestamps` | `tests/knowledge_delta_brief.rs:817` |
| `brief_per_attempt_cap_does_not_let_one_provider_consume_the_budget` | `a_per_attempt_timeout_preserves_fast_provider_results_and_names_the_split` | `:762` |
| `brief_without_fetcher_keeps_the_full_retrieval_budget` | no dedicated test; the "was not split" assertion inside `aggregate_deadline_reports_interrupted_live_retrieval_without_claiming_absence` | `:866-907` (assertion `:894-900`) |
| `brief_deadline_warning_names_the_split` | asserted inline in the per-attempt test, not as its own test | `:807-813` |

For the third row the correction takes the stronger option: WP4 adds the missing negative-control test and
the citation points at it, so the M015 plan's promise is met rather than explained away.

Acceptance: no planning document cites a test name that does not resolve, and the record's status,
baseline, and conclusions are unchanged.

### WP6 — Verification and live re-trial (S)

Run the canonical gate, re-run `x10`, `t12`, and `m06` from the retained trial-r9 call set against the
candidate binary, and record before/after `timed_out_count`, `deadline_interrupted_count`,
`empty_state_reason`, and elapsed time per probe in the closure record.

## Ordering and dependencies

WP1 precedes WP2 and WP3 (they consume what it publishes). WP2 and WP3 are independent of each other.
WP4 follows both. WP5 and WP6 close. The WP4 negative control for a provider-raised timeout must be
written before WP2 is considered done, because it is the test that rejects the cheap design.

## Failure, timeout, and recovery semantics

- A provider aborted at the deadline still yields one attempt row, still counts as failed for the
  `failed_job_count` it already contributes, and now counts as interrupted as well. The two counts
  describe different facts and both remain.
- A provider that reports its own timeout is unaffected by this milestone.
- No retries are added; no deadline is extended; the aggregate split is untouched.
- If the chosen mechanism cannot attribute per provider, stop: a coarse flag is not an acceptable
  delivery, because it would relabel genuine provider timeouts.

## Compatibility and migration

No MCP-visible shape change is required: `retrieval_summary` keeps its keys, its vocabulary, and its
placement. A caller that read `timed_out_count` will now see the cut attempts counted under
`deadline_interrupted_count` instead; that movement is the correction, it is recorded in the closure
record with the before/after numbers, and it is disclosed in the operator documentation.

## Required tests

`tests/knowledge_delta_brief.rs`: the four new tests above plus the corrected per-attempt test.
`src/meta/adapter/tests.rs` or `src/meta/adapter/web.rs` in-module tests: the cut-provider signal is
published for an aborted provider and not for a provider-raised timeout. Every new test fails for the
named reason if the change is reverted.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test evidence_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_search_integration
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

Live re-trial: the retained r9 call sets at `~/eggsearch-evidence/2026-12-07/trial-r9/`, driven with the
driver at `~/eggsearch-evidence/2026-12-06/agent-trial-r8/driver.py`; the new round is retained under
`~/eggsearch-evidence/2026-12-08/m018/` with its own `manifest.json`.

## Documentation updates

- `architecture/evidence-workflow.md`: the brief's attempt ledger and the two deadline signals, and which
  one is authoritative.
- `docs/tool-matrix.md`: the `knowledge_brief` row if it describes the counters, plus the
  `retrieval_summary` sentence that explains `deadline_interrupted_count`.
- `docs/test-inventory.md` and `architecture/testing.md`: the `knowledge_delta_brief` count moves with the
  new tests.
- `CHANGELOG.md`: one entry under `### Fixed`.

## Record corrections

The four M015 citations in WP5 are the only closed-record edit this milestone makes, and its closure
record names them.

## Acceptance criteria

1. A live run shaped like `x10` reports `deadline_interrupted_count` equal to the number of attempts the
   cap cut (12 on the recorded run) and `timed_out_count` 0 for those providers.
2. A run shaped like `t12` reports 13 interruptions for its 13 cut attempts and keeps `no_dated_sources`,
   because four providers completed without a dated card.
3. A provider that raises its own timeout in the same run stays `timed_out` and is not counted as an
   interruption.
4. All providers cut, no results, cutoff resolved → `retrieval_deadline_exhausted`,
   `deadline_interrupted_count > 0`, `not_evidence_of_absence: true`.
5. Genuine failures with no cut → `retrieval_failed` (unchanged), and `refresh: "index"` → zero
   interruptions.
6. The split warning, the reserve, and the fetch reachability are byte-identical to M015's delivery.
7. `tools/list` remains 34,049 bytes with the pinned sha256; compact and all-definition ceilings do not
   move; no advertised property or warning code is added.
8. `make check` is green and `planning-consistency` passes.
9. The four M015 citations resolve to real tests, and the M015 record's status and conclusions are
   unchanged.

## Stop conditions

Stop and return a decision if:

- per-provider attribution cannot be published without a second fan-out pass, a re-parse, or a change to
  the advertised surface;
- a correct fix needs a new MCP argument, a new warning code, or a new advertised output property;
- the empty-state rule in WP3 would change the outcome of a completed-provider retrieval that has no
  dated card;
- the live re-trial cannot produce a non-zero interruption count without disabling the deadline.

## Closure evidence

- The corrected per-attempt test and the four new tests, plus the adapter-side signal test.
- `make check` log with `GATE_EXIT:0`, and the `planning-consistency` line.
- The before/after table: per probe, `attempted_job_count`, `completed_job_count`, `timed_out_count`,
  `failed_job_count`, `deadline_interrupted_count`, `empty_state_reason`, and elapsed time.
- The retained round under `~/eggsearch-evidence/2026-12-08/m018/` with its `manifest.json`.
- `plans/closure/mcp-tool-surface/018-status.md`, which also records the four M015 corrections.
- The mechanism chosen in WP1 and why the other was not.

## Handoff notes

The truth this milestone restores already exists one layer down: the fan-out knows which providers it
aborted. Do not re-derive it from `providers_failed`, and do not add a call-level flag — the cheap
version of this fix relabels a provider's own timeout, and the WP4 negative control exists to catch exactly
that. Leave the divisor alone; M021 owns it.
