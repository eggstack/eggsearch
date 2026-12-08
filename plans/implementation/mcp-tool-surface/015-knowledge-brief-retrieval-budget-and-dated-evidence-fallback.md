# M015 — Knowledge Brief Retrieval Budget and Dated-Evidence Fallback

Status: closed
Date: 2026-12-07
Owner: MCP tool-surface retrieval truth (`knowledge_brief` aggregate budget)
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `695bcf3` (`release/v0.4.5`, M014 closed), the tree the 2026-12-07 agent trial r9 examined.
Predecessors (closed, not reopened): M007, M009. This plan completes M009's retrieval-truth requirement:
a pass that exists to date undated evidence must be reachable. It withdraws no M009 acceptance criterion.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M015. Registered by the
2026-12-07 agent trial r9, which ran the shipped binary through the client-owned stdio surface with a
20-probe workflow set, a 14-probe model-id matrix, and a 12-probe edge set. Evidence:
`~/eggsearch-evidence/2026-12-07/trial-r9/` (probe identifiers, date, version, and egress class in its
`manifest.json`).

## Long-term requirements

- `plans/000-long-term-specification.md`: a bounded retrieval result states its bound, and an empty
  result says why it is empty without claiming that nothing exists.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a deadline, an absence, and a retrieval failure are
  distinct outcomes and must not be reported as one another.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (keyless deterministic retrieval).
- ADR-0020 (cutoff-aware knowledge brief).
- ADR-0029 (cutoff evidence tiers and derived upper bounds).

## Primary class

Corrective: one unclosed M009 retrieval requirement and one budget-accounting defect found by a live
trial of a tree that had already passed its gate. Neither depends on a specific provider: the defect is
the shape of the budget, not the health of any upstream.

## Objective

Make the `knowledge_brief` aggregate budget able to reach its dated-evidence fallback. When the shipped
build has candidates but no provider that advertises `result_timestamps`, the tool must spend part of its
budget fetching those candidates for declared publication dates, and no single provider attempt may
consume the whole retrieval budget. The empty-state vocabulary, the model-resolution block, and the
advertised surface stay unchanged.

## Readiness

Ready. The defect is reproduced on the shipped binary at `695bcf3` with retained payloads, the budget
arithmetic is in one function, and no provider id needs to be named to fix it.

## Current implementation evidence at the baseline

### F1 — One provider attempt can consume the entire retrieval budget

`src/meta/knowledge_delta/execute.rs:149-151` computes one absolute deadline from
`run.config.search.timeout_ms` (15,000 ms default) and `:178-196` wraps each provider attempt in
`tokio::time::timeout(remaining, ...)`. `remaining` is the whole aggregate remainder, so the first slow
provider receives the entire budget and every later provider and subquery is interrupted.

Probe `t12-kb-model-canonical` (`out-trial/t12-kb-model-canonical.json`, 15,058 ms) reports
`retrieval_summary.attempted_job_count: 1`, `deadline_interrupted_count: 1`, provider `duckduckgo`, and
`completed_job_count: 0`. Probe `m01-claude-canonical` reproduces it at 15,042 ms. The matrix shows the
same cause at a later stage: `m06-minimax-none` attempted 7 jobs and completed 3, with two interrupted by the deadline.

Why the original verification missed it: M007 F2 verified that a zero-provider aggregate returns an
envelope instead of an error, and M009 F1 verified that a deadline-exhausted brief reports the right
reason. Neither acceptance criterion asserted that more than one provider attempt completes, and no test
bounded a single attempt.

### F2 — The dated-evidence fallback is unreachable

The fetch pass exists for exactly the keyless case: `execute.rs:251` allows up to `max_items.min(3)`
fetches, and `:338-353` samples undated candidates and reads their declared dates. It is gated by the same
absolute deadline (`:275-286`, `:341-353`), with no reservation, so a retrieval phase that spends the
budget leaves it zero.

All 17 live brief probes report `fetch_attempted: 0`, `fetch_invoked: false`, and `deltas: []`. The nine
that resolved a cutoff and selected three cards report `fetch_candidates: 3` together with the warning
`knowledge_brief aggregate deadline reached before source fetch`; the eight with no resolved cutoff have
no dating pass by design. `timestamp_capable_providers` is `[]` in every live probe, so the fetch pass is the only
path that could date the selected cards. `document_dates.sampled` stays 0.

Why the original verification missed it: M009 F1 recorded this exact pair (`fetch_candidates: 5`,
`fetch_attempted: 0`, `fetch_invoked: false`) as evidence that the *reason string* was wrong. The fix
corrected the reason; the unreachable pass survived closure because no acceptance criterion required
`fetch_attempted > 0`.

### F3 — The reserve and the attempt share are invisible

The deadline warning (`execute.rs:863-877`) names the aggregate budget but not the share each phase
received. An operator reading `retrieval_deadline_exhausted` cannot tell whether the fetch reserve was
taken, spent, or never available.

## Invariants that must not regress

- `coverage.empty_state_reason` keeps its vocabulary; a brief that compares no dated evidence still reports
  `retrieval_deadline_exhausted` or `retrieval_failed` as it does today.
- Derived cutoff semantics, `model_resolution`, and every existing `coverage` key keep their meaning.
- No provider id, provider order, or provider capability is special-cased.
- The advertised surface does not move: 9 tools, 34,051 bytes, sha256
  `aaf14ce589133ecfcc5154e230d5eac8ee3b50bf7f8659653d3f7182c92796f4`.
- `refresh: "index"` and `related_topics` behavior is unchanged.

## In scope

- `src/meta/knowledge_delta/execute.rs`: the aggregate deadline split, the per-attempt share, and the
  warning text.
- Focused tests that prove the share and the reachable fetch pass without a network.
- Operator documentation for the budget split.

## Out of scope

- A per-call `timeout_ms` argument on `knowledge_brief`; M007 recorded the decision not to add one to a
  search tool, and this plan does not reopen it.
- New providers, provider-specific tuning, or changes to provider selection.
- Yahoo zero-result classification, site-inventory yield, and model-id spelling, which are separate
  observations from the same trial.
- Index-backed briefs.

## Required production changes

### WP1 — Reserve time for the dating pass (invariant, M)

Split the aggregate budget before retrieval:

- `reserve = clamp(budget / 4, FETCH_RESERVE_FLOOR_MS, FETCH_RESERVE_CEILING_MS)`,
- `retrieval_deadline = started + budget - reserve`, and
- `deadline` stays `started + budget` for the fetch phase.

The floor and ceiling are constants with pinned values (floor at least 2,000 ms; ceiling no more than half
the budget). The split must never make `retrieval_deadline` earlier than `started + MIN_ATTEMPT_MS`, and
it must apply only when `query.refresh.searches_live()` and an evidence fetcher is present.

Acceptance: a mock adapter that returns three undated cards and a mock fetcher that records calls yields
`fetch_attempted >= 1`, `fetch_invoked: true`, and `document_dates.sampled >= 1`.

### WP2 — Bound a single provider attempt (invariant, M)

Compute a per-attempt cap from what is left and what is outstanding:

- `remaining = retrieval_deadline - now`,
- `outstanding` = remaining provider/subquery pairs in the planned fan-out,
- `per_attempt = clamp(remaining / outstanding, MIN_ATTEMPT_MS, MAX_ATTEMPT_MS)`.

No attempt is started with less than `MIN_ATTEMPT_MS`; an attempt that cannot be given that much is
recorded as interrupted without a network call. The cap applies to the adapter call, not to provider
internals, so no provider-specific code is needed.

Acceptance: one hanging provider (`tokio::time::sleep` past the deadline) plus one fast provider returns
the fast provider's cards, and `completed_job_count >= 1`.

### WP3 — Make the split observable (polish, S)

The deadline warning names the retrieval share and the reserved fetch time, e.g. `aggregate budget of
15000 ms was split into 11250 ms retrieval and 3750 ms dated-evidence fetch`. No new response field and no
new warning code.

### WP4 — Tests and documentation (S)

Add behavioral coverage in `tests/knowledge_delta_brief.rs` and the in-module tests for the mock path;
update `docs/tool-matrix.md` (`knowledge_brief` row) and `architecture/evidence-workflow.md`.

### WP5 — Verification and live re-trial (S)

Run the canonical gate, re-run the 14-probe model matrix and the two workflow brief probes against the
candidate binary, and record before/after `fetch_attempted`, `document_dates.sampled`, `deltas`, and
elapsed time in the closure record.

## Ordering and dependencies

WP1 and WP2 are independent and can land in either order; WP3 depends on both constants; WP4 and WP5
follow. WP4's negative control must exercise the reserve-zero path (no fetcher) so the change cannot
turn a missing fetcher into an attempted fetch.

## Failure, timeout, and recovery semantics

- A provider that hangs still yields one interrupted attempt and no more than its share.
- If the reserve cannot be given `MIN_ATTEMPT_MS`, retrieval proceeds with the full budget and the
  warning says the reserve was unavailable, instead of starting a fetch that cannot finish.
- A failed fetch keeps the existing `bounded source fetch failed` / `source fetch deadline interrupted`
  warnings and does not change the empty-state reason by itself.
- No retries are added.

## Compatibility and migration

No schema, argument, response-shape, or storage change. The only observable differences are a shorter
retrieval phase and a reachable fetch phase, which the existing `coverage` counters already report.

## Required tests

- `knowledge_delta_brief`: `undated_fallback_fetches_when_no_provider_advertises_timestamps` (`tests/knowledge_delta_brief.rs:1031`).
- `knowledge_delta_brief`: `a_per_attempt_timeout_preserves_fast_provider_results_and_names_the_split` (`tests/knowledge_delta_brief.rs:769`).
- `knowledge_delta_brief`: `brief_without_fetcher_keeps_the_full_retrieval_budget` (negative control; `tests/knowledge_delta_brief.rs:994`).
- `knowledge_delta_brief`: the split warning asserted inside `a_per_attempt_timeout_preserves_fast_provider_results_and_names_the_split` (`tests/knowledge_delta_brief.rs:816-822`).
- Existing deadline and empty-state tests stay green and unchanged in intent.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test evidence_contract
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

Live re-trial: the r9 driver and call files at `~/eggsearch-evidence/2026-12-07/trial-r9/`, with the
fixed round retained under `fixed/` and the before/after table in the closure record.

## Documentation updates

- `docs/tool-matrix.md`: the `knowledge_brief` row states the aggregate budget split and the reserved
  dated-evidence fetch.
- `architecture/evidence-workflow.md`: the retrieval phase and the dating phase, with the reserve rule.
- `CHANGELOG.md`: one entry under `### Changed`.

## Acceptance criteria

1. With the default 15,000 ms budget, one hanging provider, and one fast provider, the fast provider is
   attempted and at least one job completes.
2. With `fetch_candidates > 0` and `timestamp_capable_providers: []`, `fetch_attempted >= 1`,
   `fetch_invoked: true`, and `document_dates.sampled >= 1`.
3. No single provider attempt is given more than its computed share; the interruption count names the
   hanging provider only.
4. `empty_state_reason`, `model_resolution`, and every existing `coverage` key keep their meaning.
5. `tools/list` remains 34,051 bytes with the pinned sha256, and the full, all-definitions, and compact
   ceilings do not move.
6. `make check` is green and `planning-consistency` passes.

## Stop conditions

Stop and return a decision if:

- the reserve would leave less than `MIN_ATTEMPT_MS` for a single attempt at the shipped default budget;
- a correct fix needs a new MCP argument, a new warning code, or an advertised-surface change;
- the per-attempt cap cannot be expressed without provider-specific code;
- the live re-trial cannot produce `fetch_attempted >= 1` without disabling the deadline.

## Closure evidence

- The four focused tests and the existing knowledge-delta suites.
- `make check` log with `GATE_EXIT:0`.
- The r9 before/after table: per probe, `attempted_job_count`, `completed_job_count`,
  `fetch_attempted`, `document_dates.sampled`, `deltas`, `empty_state_reason`, and elapsed time.
- `plans/closure/mcp-tool-surface/015-status.md`.

## Handoff notes

The reserve is a budget policy, not a provider fix: it must hold when every provider is healthy and when
none is. Do not special-case `duckduckgo` or any other provider named in the evidence. Keep the fetch
pass gated on `refresh.searches_live()` and on an evidence fetcher being present; `refresh: "index"` must
stay untouched.
