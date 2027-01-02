# M021 — Knowledge Brief Attempt Budget Allocation

Status: closed
Date: 2026-12-08
Owner: MCP tool-surface retrieval budget (`knowledge_brief` per-attempt share)
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `eedc91e` (`release/v0.4.5`, M015, M016, and M017 closed).
Predecessor (closed, not reopened): M015. This plan changes one policy M015 chose deliberately. It does not
reopen M015's reserve, its warning text, its fetch reachability, or its closure record.

Why `ready` and not `proposed`: the 2026-12-24 live agent trial re-confirmed F1/F2 on `dd660e0`
(`eggsearch 0.4.5`) with four keyless `knowledge_brief` probes on `~/eggsearch-evidence/2026-12-24/agent-trial/keyless-wide.toml`
(retained at `~/eggsearch-evidence/2026-12-24/agent-trial/kb-live-probes/`): a 15,000 ms budget with 10
providers x 4 subqueries (40 attempts) spent 2.20-3.11 s, completed 11-15 attempts, cut 12-19, timed out 1,
and reported a 281 ms per-attempt budget (`10 x 4` divisor) while the 11,250 ms retrieval share was mostly
unused. Option A (wave share) is confirmed and this plan is implemented as written.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M021. Registered by the
2026-12-08 post-closure audit of `eedc91e`. Evidence: `~/eggsearch-evidence/2026-12-08/m015-m017-audit/`
and the retained M015 closing re-trial at `~/eggsearch-evidence/2026-12-07/trial-r9/fixed/` (probes
`t12-kb-model-canonical`, `m06-minimax-none`, `x10-kb-override-prefer-live`).

Additional live evidence (2026-12-09 agent trial r12 against `1613907`, retained at
`~/eggsearch-evidence/2026-12-09/agent-trial-r12/`): all 20 live-retrieval `knowledge_brief` probes ended at
4.08-4.09 s of the 15,000 ms budget with `attempted_job_count: 20`, `completed_job_count: 4`, and
`deadline_interrupted_count: 5`, and every one reported `empty_state_reason:
retrieval_deadline_exhausted`. The signature is unchanged from the 2026-12-08 measurement, so this plan
stays `proposed`; the retained probes are cited so the next policy decision is made against twenty-two
fresh observations rather than one baseline.

## Long-term requirements

- `plans/000-long-term-specification.md`: a bounded result states its bound. A budget that is reserved for
  retrieval should be available to the attempts that run in it; a caller that receives a 4.1-second
  retrieval from an 11.25-second share is being told a bound the implementation did not use.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a wave of parallel attempts and a sequence of
  attempts are different units, and a divisor must name the unit it divides.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (keyless deterministic retrieval).
- ADR-0020 (cutoff-aware knowledge brief).
- ADR-0029 (cutoff evidence tiers and derived upper bounds).

## Primary class

Corrective of policy, not of code. The delivered constant expression is exactly what M015's WP2 specified:
`outstanding = provider_count * remaining_subqueries`, `per_attempt = clamp(remaining / outstanding, 250,
5000)` (`src/meta/knowledge_delta/execute.rs:240-245`). The formula's unit is the provider attempt, while the
work it bounds is a parallel fan-out per subquery. The cost is measurable, which is why it is a planning
item rather than an implementation defect.

## Readiness

Not yet handoff-ready, deliberately. The measurement that motivates the change is retained and reproducible,
but the share rule in WP1 is a policy choice: confirm it, or choose option B below and close this plan as
`superseded` rather than implementing it. Once confirmed, nothing else blocks — one divisor in one function,
no provider dependency, no schema change.

## Objective (proposed)

Allocate the retrieval budget per sequential wave — one wave being one subquery's parallel fan-out — so the
wall-clock window the reserve sets aside is the window the attempts in it receive. The reserve, the split
warning, the aggregate deadline, the fetch pass, and the empty-state vocabulary are unchanged.

## Current implementation evidence at the baseline

### F1 — The divisor treats a parallel fan-out as sequential shares

The brief issues one adapter call per planned subquery (`execute.rs:214-251`). Inside that call the adapter
fans out to every selected provider concurrently and holds one deadline for the whole fan-out
(`src/meta/adapter/web.rs:510-566`, deadline at `:566`, abort at `:574-581`). The divisor at `:240-242`
multiplies the enabled-provider count by the remaining subquery count, so each provider attempt is
allocated a fraction of time as if it ran alone after the previous one finished.

### F2 — What that costs, measured

The retained closing re-trial planned **4 subqueries across 5 providers — 20 attempts** in every probe below
(counted from `retrieval_summary.dimensions`: `q0`-`q3` and five distinct provider ids). With the default
15,000 ms budget the split is 11,250 ms retrieval and 3,750 ms dated-evidence fetch, so the first subquery's
cap is `11,250 / (5 x 4) = 562` ms — one fifth of the wave share it could have had — and that figure is
arithmetic from the shipped constants, not a stopwatch reading.

| Probe | Retrieval share | Elapsed | Attempted | Completed | Cut | Share left unused |
|---|---:|---:|---:|---:|---:|---:|
| `t12-kb-model-canonical` | 11,250 ms | 4,143 ms | 20 | 4 | 13 | 7,107 ms |
| `m06-minimax-none` | 11,250 ms | 4,076 ms | 20 | 4 | 7 | 7,174 ms |
| `x10-kb-override-prefer-live` | 11,250 ms | 4,941 ms | 20 | 8 | 12 | 6,309 ms |

`x10` still reaches its dated-evidence fetch (`fetch_attempted` 3, `document_dates.sampled` 3), so this is
not an M015 regression: the reserve works. The retrieval phase simply stops using its own share well before
the deadline it was given, and the probes with no selected card (`t12`, `m06`) end with four completed
attempts out of twenty.

### F3 — The clamp is a second, smaller bound on the same share

`MAX_ATTEMPT_MS` is 5,000. A plan with a single subquery would compute `11,250 / 5 = 2,250` today; under a
wave share it would compute 11,250 and clamp to 5,000, still leaving 6,250 ms of the retrieval share
unreachable. The clamp exists for a reason (a hung provider must not consume a whole wave window), so this
plan does not change it: it measures whether the clamp becomes the binding limit and records the decision.

### Why M015's verification did not catch this

M015's acceptance was that one attempt may not consume the budget and that the dated-evidence fetch becomes
reachable. Both are satisfied by a 562 ms cap: the fast provider is fast, and the reserve is untouched. No
M015 criterion measured how much of the retrieval share was spent, and the closing record's own probe table
shows the retrieval phase finishing in 4.1 to 4.9 seconds of an 11.25-second share without remarking on it.
M018 changes what those cut attempts are called; it does not change how long they get. The two plans are
independent and must not be merged.

## Invariants that must not regress

- M015's reserve: `clamp(budget / 4, 2,000 ms, min(5,000 ms, budget / 2))`, applied only when
  `refresh.searches_live()` and an evidence fetcher is present.
- M015's warning text, byte for byte: `aggregate budget of 15000 ms was split into 11250 ms retrieval and
  3750 ms dated-evidence fetch`.
- The dated-evidence fetch stays reachable (`fetch_attempted >= 1`, `fetch_invoked: true`,
  `document_dates.sampled >= 1` on the mock fixture and on `x10`).
- `MIN_ATTEMPT_MS` 250 and `MAX_ATTEMPT_MS` 5,000 keep their values; no attempt starts without the minimum,
  and an attempt that cannot be given it is still recorded as interrupted without a network call.
- M018's deadline classification is out of scope here; this plan changes allocation only.
- No new MCP argument, provider special case, warning code, or advertised-schema change; the advertised
  surface stays at the current pinned 37,570 serialized full-array bytes, sha256
  `46343ca5ff9d339c012cd1d2e3cc37ea49859c4ac53da1c6d497a21310ab2716` (`tests/support/advertised_surface.rs`).

## In scope (if confirmed)

- `src/meta/knowledge_delta/execute.rs`: the `outstanding` divisor at `:240-245`.
- Focused tests that pin the wave share and the reserve's survival.
- `architecture/evidence-workflow.md`: the share's unit.

## Out of scope

- The reserve formula, the warning text, and the fetch phase (M015, not reopened).
- `MAX_ATTEMPT_MS`'s value, except for the measurement WP2 requires and the decision it records.
- The deadline classification and empty-state truth table (M018).
- Provider selection, planning, ranking, or a per-provider timeout override.
- A per-call `timeout_ms` argument (the M007 decision stands).

## Options considered

**A — Wave share (proposed).** `per_attempt_ms = clamp(remaining / remaining_subqueries, 250, 5000)`. Each
subquery's fan-out receives its proportional share of the retrieval window, and because the fan-out is
parallel every provider in it gets that full window. On the recorded 4 x 5 plan the first wave would get
2,812 ms instead of 562 ms.

**B — Keep the provider-attempt divisor (status quo).** No code changes. The retrieval phase keeps finishing
in roughly 40 % of its share, and 7 to 13 of 20 attempts keep being cut, which is the state the retained
probes record.

A is recommended because the divisor's stated purpose (no attempt consumes the budget) is already satisfied
by the share, while B leaves the reserved window unusable. B is defensible only if a full wave window is
considered harmful — for example if 2.8 seconds per subquery multiplies worst-case latency past a host's own
timeout. That is not measured today, which is why WP2 exists before the value is settled.

## Required production changes (if confirmed)

### WP1 — Allocate per wave (invariant, S)

Replace `provider_count * (planned.len() - index)` with the remaining subquery count, keeping the clamps and
the `remaining` ceiling. `provider_count` becomes the fan-out width the adapter already knows and stops being
a divisor term. No provider-specific code: the request carries one `timeout_ms` per subquery, as it does
today.

Acceptance: for a planned set of `w` remaining subqueries and `remaining` milliseconds, the request's
`timeout_ms` is `clamp(remaining / w, 250, 5000)`, asserted by a test that fixes the clock and the plan size
rather than by inference from a live run.

### WP2 — Measure the residual and record the clamp decision (invariant, M)

Measure, at the shipped default, how much of the retrieval share the phase spends and how much remains,
for one, two, four, and eight waves; record whether `MAX_ATTEMPT_MS` is the binding limit at each. Decide the
clamp's value from that table in a separate package, and if it changes, re-pin the reserve arithmetic.

Acceptance: the table is in the closure record, and the clamp's value is either justified by it or left
unchanged with the residual disclosed. Requirement: no wave may receive a window that makes a later wave
unable to start (the starvation control in WP3).

### WP3 — Tests, including the starvation control (invariant, M)

- `a_wave_share_reaches_the_fanout`: a hanging provider plus a fast provider under a budget small enough
  that `remaining / waves` is below 5,000; the fast provider returns and the hanging one is cut at the wave
  share, not at the provider-attempt share.
- `a_multi_wave_plan_shares_the_window_proportionally`: four subqueries over a fixed clock; each wave's
  request carries `remaining / waves_left`.
- `the_reserve_survives_the_wave_share`: M015's fetch acceptance still passes unchanged
  (`fetch_attempted >= 1`, `document_dates.sampled >= 1`).
- `a_late_wave_still_receives_the_minimum`: after earlier waves spend their share, the last wave still gets at
  least `MIN_ATTEMPT_MS` or is recorded as interrupted without a call.
- The M015 per-attempt test keeps passing with its assertions intact.

### WP4 — Live re-trial (S)

Re-run the retained r9 workflow and model-id sets and record per probe `attempted_job_count`,
`completed_job_count`, `timed_out_count`, `deadline_interrupted_count`, `empty_state_reason`,
`selected_cards`, `fetch_attempted`, `document_dates.sampled`, and elapsed time. The comparison is the
point: the same probes that spent 4.1 to 4.9 seconds of an 11.25-second share must be shown spending more of
it, and the ones that produced no card must be shown completing more attempts.

### WP5 — Documentation (S)

`architecture/evidence-workflow.md` states the share's unit (a wave), and `docs/tool-matrix.md`'s
`knowledge_brief` row keeps its existing sentence about the split, adding only that the retrieval share is
divided across waves. `CHANGELOG.md`: one entry under `### Changed`.

## Ordering and dependencies

WP1 and WP2 are the decision pair: if WP2's table shows the clamp dominating at every wave count, WP1's
value changes enough that the plan returns for a decision rather than proceeding. WP3 follows WP1. WP4 and
WP5 close. M018 should land first or in parallel; it changes labels, this changes durations, and a joint
probe round can measure both — but the code changes are independent.

## Failure, timeout, and recovery semantics

- A hung provider is still cut at its window and still recorded as one attempt.
- A wave that cannot be given `MIN_ATTEMPT_MS` is recorded as interrupted without a network call, as today.
- The aggregate deadline still bounds the phase; the reserve still belongs to the fetch phase.
- No retries are added.

## Compatibility and migration

No response-shape, argument, or storage change. The observable difference is that a live brief spends more
of its reserved retrieval window and completes more attempts; the counters and the empty-state vocabulary
are M018's subject and are unchanged by this plan.

## Required tests

The five tests in WP3, each of which fails for the named reason if the divisor is restored.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

Live re-trial: the retained r9 call sets at `~/eggsearch-evidence/2026-12-07/trial-r9/`; the new round is
retained under `~/eggsearch-evidence/2026-12-24/m021/` with its own `manifest.json` (the original
2026-12-08 path in this plan is translated to the current evidence date). The before measurement is the
2026-12-24 agent-trial `kb-live-probes/` set.

## Documentation updates

- `architecture/evidence-workflow.md`: the retrieval share's unit and the wave arithmetic.
- `docs/tool-matrix.md`: the `knowledge_brief` row, one clause.
- `docs/test-inventory.md` and `architecture/testing.md`: the `knowledge_delta_brief` count.
- `CHANGELOG.md`: one entry under `### Changed`.

## Acceptance criteria

1. For a plan with `w` remaining subqueries and `remaining` milliseconds available, the request's
   `timeout_ms` equals `clamp(remaining / w, 250, 5000)`.
2. A hanging provider plus a fast provider still yields the fast provider's cards with
   `completed_job_count >= 1`, and the hanging attempt is cut at the wave share.
3. M015's dated-evidence acceptance still passes: `fetch_attempted >= 1`, `fetch_invoked: true`,
   `document_dates.sampled >= 1` on the mock fixture, and `x10` still reaches the fetch.
4. The reserve arithmetic and the split warning are byte-identical to M015's delivery.
5. The measured residual table (one, two, four, and eight waves) is recorded, with the clamp's decision
   justified by it.
6. No wave starves a later wave: the last wave either receives at least `MIN_ATTEMPT_MS` or is recorded as
   interrupted without a call.
7. `tools/list` remains 37,570 serialized full-array bytes with the pinned sha256
   `46343ca5ff9d339c012cd1d2e3cc37ea49859c4ac53da1c6d497a21310ab2716`; no advertised property, argument,
   or warning code changes.
8. `make check` is green and `planning-consistency` passes.

## Stop conditions

Stop and return a decision if:

- the wave share lets one wave consume the window so that a later wave cannot start — the starvation
  control fails and the divisor needs a different rule, not a different constant;
- the measured residual at the shipped default is small enough that option B is the better answer;
- a correct fix needs a per-provider timeout override, a new argument, or a provider-specific branch;
- the reserve, the warning text, or the fetch reachability cannot be preserved exactly.

## Closure evidence

- The five tests and the M015 suite unchanged.
- `make check` log with `GATE_EXIT:0`, and the `planning-consistency` line.
- The residual table for one, two, four, and eight waves, with the clamp decision.
- The before/after live table for the retained r9 sets, retained under
  `~/eggsearch-evidence/2026-12-08/m021/` with its `manifest.json`.
- `plans/closure/mcp-tool-surface/021-status.md`, which records option A or option B and why.

## Handoff notes

This is the only plan in the M018-M021 series that changes a delivered number, and the number it changes is
the one M015's own formula produced. Keep the reserve and the warning text untouched — they are the parts of
M015 that worked. If the measurement shows the wave window would make a host's own timeout the binding
constraint, record that and choose option B: a 4-second retrieval that finishes more attempts than it
reports is worth less than a 6-second one that completes twenty.
