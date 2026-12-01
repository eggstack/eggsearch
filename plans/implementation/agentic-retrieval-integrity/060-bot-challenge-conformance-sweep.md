# M060 — Bot-Challenge Conformance Sweep

Status: ready
Date: 2026-12-01
Subsystem: agentic retrieval integrity
Milestone class: infrastructure (measurement; no user-visible capability on its own)
Baseline: commit `b61fe92548ddf245f2d107f401bdb9f9467f133c`
Decision authority: user approval of the 2026-12-01 sharp-search comparison ("write any needed
implementation plans for the adoption areas"). New work, not a corrective pass.

References: ADR-0006; ADR-0019; `architecture/testing.md`; `docs/test-inventory.md`;
`plans/003-planning-process.md` §2.5 (retained live-trial evidence); `tests/corpus_runner.rs`
(existing opt-in live lane); `tests/browser_live_smoke.rs` (existing `live-smoke` shape).

## Objective

Give the bot-challenge posture a repeatable, per-system number, so a future change is judged
against a recorded baseline rather than an anecdote.

The 2026-12-01 comparison could not compare scores at all. The third-party benchmark is
network-dependent, and the probe from this egress returned `200` on all three Anubis hosts with
the solver disabled — meaning no wall was presented, so those results say nothing about coverage.
Every claim about which walls eggsearch clears is currently unsourced.

## Contract and invariants

- The sweep is a diagnostic, never a gate. It is not wired into `make check`, not run in CI, and
  never cited as an acceptance criterion for another milestone.
- It compiles into the default build and skips by default: `#[ignore]` plus the `live-smoke`
  feature, matching the existing opt-in lanes.
- It issues one request per URL per run, with no retry beyond the product's own behaviour, and a
  bounded worker count. It must not become a crawler.
- It writes nothing inside the repository. A report path inside the work tree is refused.
- A score is not a product claim: it is egress-specific, dated, and stated as an observation.

## Expected production changes

| File | Change |
|---|---|
| `tests/bot_challenge_sweep.rs` | New opt-in suite: system/URL/expected-phrase table, bounded execution, per-system scoring, failure reasons from the existing `FetchError` display. |
| `docs/test-inventory.md` | New suite row, counts, and the "diagnostic, never a gate" statement. |
| `architecture/testing.md` | Placement-table entry for the new suite. |
| `skills/eggsearch-dev/SKILL.md` | The command and its opt-in status. |
| `Makefile` | Optional convenience target that runs only the sweep; it must not join `check`. |

No production-source change is expected.

## Work packages

### WP1 — Suite skeleton and table (M)

`#![cfg(feature = "live-smoke")]`, every test `#[ignore]`. A module-level table of
`(system, url, expected_phrase)`. Starter size: at most two URLs per system across Cloudflare,
Akamai, DataDome, PerimeterX, AWS WAF, and Anubis — twelve entries maximum. An entry is added only
with a recorded initial observation (date, egress class, outcome) in the plan's evidence note; an
entry is removed, not worked around, if an origin objects.

The expected phrase must be a phrase the real page contains and a block page does not. No entry may
assert on a wall page's own text.

### WP2 — Execution and scoring (M)

Run with a bounded worker pool (four), one request per URL, the shipped default transport and
timeouts. A URL passes when the expected phrase appears case-insensitively in the extracted text.
Record for each failure the existing bounded `FetchError` display, which already names the kind.

Print per-system `passed/total`, an overall score, and the failure list. Total runtime estimate in
the plan's header, so an operator knows what they are starting.

### WP3 — Evidence report (S)

`--report <path>`: write a machine-readable bundle outside the repository containing the UTC
date, the egress identity class (not a bare IP), the resolved config digest, the version string, per
URL outcome, and failure reasons. Refuse a path inside the work tree. This satisfies
`plans/003-planning-process.md` §2.5: a cited observation must be retained under a named path,
and only the path, identifiers, and date appear in a closure record.

### WP4 — Baseline record (S)

Run once on the candidate and record the output as a dated baseline in the plan's evidence note,
clearly labelled egress-specific. Do not tune the table until the score looks good; the point is a
stable measurement, not a flattering one.

## Ordering and dependencies

WP1, WP2, WP3, then WP4. Dependencies: hard — none. Interface — M059 (its acceptance is the first
consumer: the stackoverflow URL must move from fail to pass), ADR-0019 (what the sweep may claim
about identity and solving).

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features live-smoke --test bot_challenge_sweep -- --list
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features live-smoke --test bot_challenge_sweep -- --ignored --nocapture
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

The `--list` run proves the suite compiles without network. Only the `--ignored` run touches the
network, and it is never part of `make check`.

## Acceptance criteria

- The suite is present, compiles in the default and `live-smoke` builds, and is skipped unless
  `--ignored` is passed.
- `--ignored` prints per-system and overall scores plus bounded failure reasons.
- An in-repository `--report` path is refused with a clear message.
- `make check` does not run the sweep and is unaffected.
- The dated baseline is recorded, labelled egress-specific, with its report path named.

## Stop conditions and non-goals

Stop if the sweep would need network in CI, a committed capture, or a retry loop to produce a
number.

Do not change classification, provider defaults, or the transport here — M059 and the TLS decision
own those. Do not add a comparison against a third-party tool's published score; those numbers are
measured from a different egress and are not comparable.
