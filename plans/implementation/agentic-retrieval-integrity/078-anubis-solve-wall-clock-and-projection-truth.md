# M078 — Anubis Solve Wall-Clock Budget and Projection Truth

Status: closed
Date: 2026-12-09
Owner: the `[search.challenge]` wall-clock default, the Anubis pre-flight cost projection, and the two stale passages that describe them
Subsystem: agentic retrieval integrity (corrective; the workstream reopens as `active`)
Planning baseline: `bf61699` on `release/v0.4.5`, binary `eggsearch 0.4.5`
Registered by the 2026-12-09 challenge verification (`~/eggsearch-evidence/2026-12-09/challenge/`).

Why `ready`: one default, one constant, and two documentation passages. Each has a live measurement and a code anchor, no policy decision is outstanding, and the search default is explicitly out of scope.

## Source roadmap and milestone

`plans/subsystems/agentic-retrieval-integrity-roadmap.md`. This is M078. The roadmap stood `closed` at M001–M077; registering a milestone reopens it as `active` by the roadmap's own status rule, not by an amendment.
Evidence: `~/eggsearch-evidence/2026-12-09/challenge/` (`rel-sp-1..3.json`, `rel-sp-1..3.err`, `out-challenge.json`, `cli-startpage.json`, `cli-brave.json`, `cli-duckduckgo-vv.err`, `release-build.log`).

## Long-term requirements

- `plans/000-long-term-specification.md` §§1, 7: a provider that can be reached must be reached, and a stated budget is a budget that completes the work.
- `plans/001-terminology-and-domain-model.md` §3: `blocked` names a refusal the upstream made, not a budget too small to try.
- `plans/003-planning-process.md` §2.5: live observations are retained, dated, and cited.

## Applicable ADRs

- ADR-0009 (bounded challenge solving).
- ADR-0010 (solver coverage and cost policy).
- ADR-0019 (default-on solver, conservative ceilings). No ceiling value changes here beyond the wall clock.

## Primary class

Invariant.

## Measured evidence at `bf61699` (release build, egress `direct`, 2026-12-09)

| Probe | Outcome | Wall clock |
|---|---|---|
| `rel-sp-1` | `blocked`: `challenge not solved: wall clock exhausted` | 10.33 s |
| `rel-sp-2` | 5 results | 8.99 s |
| `rel-sp-3` | `blocked`: `challenge not solved: wall clock exhausted` | 10.36 s |
| `ps-probe` (startpage leg) | `blocked`, same reason; ledger `last_candidates: 28268088`, `last_wall_clock_ms: 9999`, `cookie_misses: 1` | 10.41 s |

One of three cold solves completed. The debug binary cannot solve at all — `cli-startpage.json` reports the same wall-clock refusal — because the recorded cost model is a release-build figure and debug builds are roughly two orders of magnitude slower.

### D1 — the 10 s challenge ceiling binds before the 15 s request deadline

`src/core/config/challenge.rs:87-89` ships `default_challenge_timeout_ms() -> 10_000`, and `src/meta/engines/startpage.rs:161` sets `solve_timeout = Duration::from_millis(challenge.timeout_ms).min(timeout)`. The search deadline is 15,000 ms, so the 10 s value — not the request — decides the solve, and at the measured rate it covers about 28.3M candidates.

### D2 — the projection is 2.7× optimistic

The ledger records 28,268,088 candidates in 9,999 ms, about 354 ns per candidate. `CANDIDATE_NANOS` at `src/meta/challenge/anubis.rs:47` is `130`. The pre-flight projection therefore admits a difficulty-6 challenge at `~2181 ms` and the solve then dies at the wall clock. The trial's brief warning says `anubis difficulty 6 projects 17M candidates (~2181 ms), beyond the configured wall-clock budget 562 ms`; given the full 10 s, the same challenge consumed all of it.

### D3 — the solver documentation states defaults the code no longer ships

`architecture/engines.md` § Challenge solving documents `enabled = false`, `max_difficulty = 5`, `max_attempts = 2000000`, and `timeout_ms = 2000`, and states that "the shipped `max_attempts` default of 2,000,000 matches the shipped difficulty ceiling of 5". `AppConfig::default()` ships `true`, `6`, `100_000_000`, and `10_000`, and `docs/config.md:302-305` already says so.

### D4 — the documented Startpage blocker is stale on both counts

The same section says Startpage reachability "needs both a raised difficulty ceiling and a JSON-payload parser". The ceiling is already 6, and `rel-sp-2` parsed five results through the existing `div.result` parser (`src/meta/engines/startpage.rs:21`), so neither is a blocker today.

### Out of scope, recorded with evidence

- `brave`: escalation works. `ps-probe` succeeded in 698 ms with one result, and an isolated search returned five results through the browser transport. A repeated `web_search` then reported `challenge page detected (Verifying you're not a bot) on HTTP 429; browser render failed: HTTP error: 429` — upstream throttling that refuses the render too. No code change is proposed.
- `duckduckgo`: upstream unreachable. `curl` times out after 25 s on both `html.duckduckgo.com` and `duckduckgo.com`, and the engine reports `provider timed out`. It has no renderer by design: `architecture/engines.md` § Browser-rendered access names `brave` and `yahoo`.
- `knowledge_brief`: the per-attempt share is 562–1,794 ms, below the projection, so the solver refuses before starting. M021 owns that split; this plan does not change it.

## Objective

1. Give a cold difficulty-6 solve the wall clock it needs without letting any request run past the deadline it already has.
2. Make the projection sentence true about the machine it runs on.
3. Correct the two stale passages so the documented defaults and the documented Startpage blocker match the code.

## Non-goals

- Do not raise `search.timeout_ms` or any default other than `[search.challenge].timeout_ms`.
- Do not change `max_difficulty`, `max_attempts`, `cookie_ttl_seconds`, or the solver's method set.
- Do not add a browser escalation for `startpage`, a retry loop, a background solve, or a second replay.
- Do not change the M021 attempt split or the fetch-path solve.

## Invariants that cannot regress

- No request runs past its own deadline: the solve stays `min(challenge.timeout_ms, request deadline)`.
- The solver stays in-process, single-threaded, and offline; no CAPTCHA, solving service, proxy, or identity change.
- A disabled solver still reports `blocked`, and the ledger's refusal key set stays fixed and complete.
- Determinism: a recorded challenge still produces the same answer.

## Expected production changes

- `src/core/config/challenge.rs`: `default_challenge_timeout_ms()` 10,000 → 20,000, with the doc comment stating that the request deadline still binds.
- `src/meta/challenge/anubis.rs`: recalibrate `CANDIDATE_NANOS` from the recorded measurement so the projection refuses what cannot finish, and keep the derivation next to the constant.
- `docs/config.md`: the `timeout_ms` row, the "at least 8000" sentence, and a note that the request deadline can bind first.
- `architecture/engines.md`: the config block, the `max_attempts` sentence, and the SearXNG paragraph.
- Tests: a default-value assertion for the challenge section; a projection test pinning the constant against a recorded candidate rate; the docs snippet guard if it pins the block.

## Migration and compatibility

`[search.challenge].timeout_ms` moves from 10,000 to 20,000 where it is not set. No wire string, tool, argument, or response field changes. A cold `startpage` request can now spend up to its own deadline on the solve — the documented cold-start cost, paid once per `cookie_ttl_seconds` window.

## Ordered work packages

1. **WP1 — Ceiling.** Raise the default, state the `min` rule in the doc comment, and pin the value.
2. **WP2 — Projection.** Recalibrate `CANDIDATE_NANOS` from the measurement, pin it, and re-record the derivation.
3. **WP3 — Documentation.** Correct `docs/config.md` and the two `architecture/engines.md` passages.
4. **WP4 — Live verification.** Five cold startpage searches on the candidate, each in a fresh process, plus one warm second call in the same process.
5. **WP5 — Closure.** Run the focused suites and `make check`, write `plans/closure/agentic-retrieval-integrity/078-status.md`, and update the registry and roadmap together.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib challenge
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test docs_config_snippets
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test config_validation
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-trial: five cold `--providers startpage` searches and one warm repeat under `~/eggsearch-evidence/2026-12-09/m078/`.

## Acceptance criteria

1. Five cold startpage searches on the release candidate return results at least 4/5, each recording wall clock and candidate count; the pre-fix baseline is 1/3.
2. A second search in the same process reports `cookie_hits` at least 1 and no second `solves_attempted`.
3. The projection for a difficulty-6 challenge names a value within 25% of the measured solve wall clock.
4. `docs/config.md` and `architecture/engines.md` agree with `AppConfig::default()`, and the docs snippet guard passes.
5. `make check` exits 0; the closure record, registry row, and roadmap status land together.

## Stop conditions

- If 20 s does not reach 4/5, do not raise `search.timeout_ms` or `max_attempts` silently; record the measured residual and stop.
- If recalibrating the projection would refuse a challenge the shipped defaults currently solve, record the conflict rather than lowering `max_difficulty`.
- Do not add a retry, a background solve, or a browser escalation for `startpage`.

## Required closure evidence

- Candidate re-trial under `~/eggsearch-evidence/2026-12-09/m078/` with one JSON per probe.
- `make check` log with `GATE_EXIT:0`.
- `plans/closure/agentic-retrieval-integrity/078-status.md`, plus the registry and roadmap updates.
