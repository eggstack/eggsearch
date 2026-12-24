# M038 — A Non-SERP 2xx Body Must Be Classified as Blocked, Not as a Structural Break

Status: closed
Date: 2026-12-09
Owner: the `blocked` versus `parse_error` outcome boundary for a search engine that returns a 2xx page which is not a result page
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `1613907d0a9adfe810fc7d3d63175ab6b47a3685` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree, binary `target/debug/eggsearch`
Predecessor (closed, not reopened): M013, M026, M034. This plan corrects an outcome boundary; it does not reopen any of them.
Registered by the 2026-12-09 agent trial r12 against `1613907`, retained at `~/eggsearch-evidence/2026-12-09/agent-trial-r12/`. Probe ids: `s_cve_only`, `s_ghsa_upper`, `s_ghsa_lower2`, `sec_cve`, `ws_basic`.

Why `ready`: the classification seam is one function, the defect is reachable by code inspection plus one retained payload, and the acceptance test is a held-payload fixture. WP1 must capture the body before the fix is written; that capture is a bounded step with a stated stop condition, not an open product decision.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M038.
Trial evidence: `~/eggsearch-evidence/2026-12-09/agent-trial-r12/`, one JSON per probe.

## Long-term requirements

- `AGENTS.md` § Conventions, "Keyless HTML scraping is first-class": the required shape is four outcomes — results, explicit empty state, structural break, blocked page — enforced by `finalize_scrape()`. A blocked page reported as a structural break is a correctness defect, not a degraded mode.
- `plans/000-long-term-specification.md` §§2, 7: an outcome must name what was observed, so an agent can choose between retrying and switching provider.
- `plans/003-planning-process.md` §§2.5, 7: retained observations are cited; corrective work is a new plan.

## Applicable ADRs

- ADR-0006 (Keyless Metasearch and Deterministic Retrieval with Optional Extraction): HTML engines are the shipped default, so their outcome vocabulary is the product contract.
- ADR-0009 (Bounded Challenge Solving) and ADR-0019 (Broadened Challenge Coverage, Browser Completion, and Browser-Like Identity): a challenge that cannot be solved is `blocked` with a bound, never a parse failure.
- ADR-0022 (Nine-Tool Surface After Repository-Read Consolidation): no surface change.

## Primary class

Invariant. The four-outcome contract is already stated; one route violates it.

## Current implementation evidence at `1613907`

### A1 — a 2xx body with no result container is reachable as `parse_error`

`src/meta/engines/response.rs:65-80` sends every non-2xx response to `classify_search_failure`, and that function (`:14-54`) can return only `Blocked`, `RateLimited`, or `BadStatus`. A `ParseFailed` therefore cannot be produced by any non-2xx response: it can only come from a 2xx body that `read_search_body` returned verbatim at `:69-70` and that `brave::parse` (`src/meta/engines/brave.rs:104`) then failed to match against `result_container: "div[data-type='web']"` (`brave.rs:24`).

Probe `s_cve_only` (`cve_id: CVE-2021-44228`) published:

```
[parse_error] engine 'brave' parse failed: result container 'div[data-type='web']' missing
[title=Private Search Engine - Brave Search digest=cda3628bff55957b]
```

Probe `s_ghsa_upper` carried **both** outcomes for the same engine in one response — a `[parse_error] ... result container ... missing` entry and a `[blocked] engine 'brave' blocked: challenge page detected (Verifying you're not a bot) on HTTP 429` entry — so the same engine, in the same call, produced a structural break on one attempt and a block on another.

### A2 — the 2xx body is not the SERP

The document title in A1 is `Private Search Engine - Brave Search`. Nine direct requests to `https://search.brave.com/search?q=...` from the same host in the same window, with the engine's own `DEFAULT_USER_AGENT` (`src/meta/engines/mod.rs:901`) and a browser `Accept-Language`, returned HTTP 429 with `<title>Brave Search</title>` and the marker `Verifying you're not a bot` present in the body every time. The 2xx body carrying the A1 title was **not captured**: no request in the trial reproduced it.

That makes the mechanism code-proven and the body unretained. The plan's WP1 closes that gap before the fix is written, and the acceptance test cannot be written until it is closed.

### A3 — the identity signals that would separate the two cases are already in the engine

`brave.rs:18-21` holds `STATUS_CHALLENGE_MARKERS` (`Verifying you're not a bot`, `Switch to traditional captcha`), which are matched against the raw body only for a non-2xx status by `classify_search_failure`. `brave.rs:30-35` holds the `blocked_markers` that `finalize_scrape` applies to rendered text. Neither set is consulted for a 2xx body that contains no result container, because `read_search_body` returns a 2xx body before any classification runs. A SERP also carries the query echo and the engine's own SERP title; the observed title carries neither.

## Objective

1. Capture and retain at least one 2xx non-SERP body for `brave` as a held fixture, with its status, final URL, headers of interest, and SHA-256.
2. Classify a 2xx body that is not a result page as `blocked` (with the deciding signal named) rather than as a structural break, while keeping a genuine markup drift a `parse_error`.
3. Make the discrimination rule explicit and deterministic: a body is a structural break only when it presents the engine's result-page identity (its SERP title or query echo) and still misses the container; a body without that identity is an interstitial and is `blocked`.
4. Apply the same rule to every engine that can serve an interstitial with 2xx, driven by shared code rather than a per-engine copy, without changing the selectors.

## Non-goals

- Do not change any result-container selector or snippet selector.
- Do not add a browser dependency, enable rendering, or change the render path.
- Do not change `finalize_scrape`'s four outcomes.
- Do not add an engine, provider, tool, alias, argument, or default.
- Do not weaken `parse_error` as the signal for genuine drift; a changed SERP must still report a structural break.
- Do not reopen M009, M013, M025, or M028.

## Options considered

- **Identity gate on a 2xx body with no container (chosen).** The observed title is a positive signal, the SERP title/query echo is the counter-signal, and both are available without new I/O.
- **Treat every 2xx with no container as blocked (rejected).** It would hide genuine drift, which is the failure the four-outcome contract exists to make visible.
- **Add `Private Search Engine - Brave Search` to `blocked_markers` (rejected as the only fix).** It fixes one spelling of one engine and leaves the next interstitial variant misclassified.
- **Re-use `STATUS_CHALLENGE_MARKERS` for 2xx bodies (chosen in part).** It is the same evidence, currently gated on status; the fix is to consult it for 2xx bodies that lack result-page identity, not to remove the status gate.

## Invariants that cannot regress

- The four outcomes stay four; no new outcome name and no new `WarningCode`.
- A genuine SERP-shape change still yields `parse_error` with the engine, the missing container, and the digest.
- A solved challenge still yields results; an unsolved one still yields `blocked` with its bound.
- No advertised tool, argument, provider, or default moves; `tools/list` stays at nine names.

## Expected production changes

- `src/meta/engines/response.rs`: add the 2xx identity gate and the classification helper, so a body without result-page identity is classified as `blocked` with the deciding signal in the reason.
- `src/meta/engines/brave.rs`: declare whatever identity signal the gate needs (SERP title shape or query echo) beside the existing marker sets.
- `src/meta/engines/mod.rs`: keep `finalize_scrape` unchanged; the new discrimination happens before it on the no-container path.
- `tests/fixtures/`: the captured 2xx body, its metadata, and a genuine-drift fixture so the negative case stays pinned.

## Migration and compatibility

An engine that previously reported `parse_error` for an interstitial now reports `blocked`. That is the intended correction and it changes a warning's `error_class`, not an advertised schema. Any test that pins the old classification on an interstitial fixture is a fixture bug and moves with the evidence.

## Ordered work packages

1. **WP1 — Capture the body.** Reproduce a 2xx non-SERP `brave` response, retain status, final URL, the headers used, and SHA-256 under `~/eggsearch-evidence/<date>/m038/` and as a test fixture, and record the request shape that produced it. If no request shape reproduces it, stop per the stop conditions.
2. **WP2 — Identity gate and classification.** Implement the gate on the no-container 2xx path, name the deciding signal in the reason, and keep the missing-container digest for the drift case.
3. **WP3 — Fixtures and guards.** Add the interstitial fixture (expects `blocked`) and a drift fixture (expects `parse_error`), and assert both through the same entry point `tests/engine_parse_conformance.rs` already uses.
4. **WP4 — Verification and record.** Run the conformance suite and the gate, measure the surface (unchanged), and write the closure record, registry row, and addendum row.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test engine_parse_conformance
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_search_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test dispatch_fault_injection
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-trial: required. Re-run probes `s_cve_only` and `sec_cve` and retain the warning list beside the `trial-r12` baseline, so the `blocked`-versus-`parse_error` ratio for the same engine is visible before and after.

## Static guards and docs to update

- `tests/engine_parse_conformance.rs` owns the four-outcome coverage per engine.
- `architecture/engines.md` § Scraper Fidelity, if the identity rule is stated there.
- `docs/provider-setup.md` only if the engine's failure vocabulary is documented per provider.
- `docs/test-inventory.md` only if a suite count changes.

## Acceptance criteria

1. A held 2xx interstitial fixture for `brave` classifies as `blocked`, and the reason names the deciding identity signal.
2. A held genuine-drift fixture for the same engine still classifies as `parse_error` with the missing container and digest.
3. No engine's result-container selector changed, and no new outcome name or `WarningCode` was introduced.
4. The classification is shared code, not a per-engine copy: adding the same interstitial shape for a second engine requires no new classification logic.
5. `tools/list` is unchanged, all nine tools advertised.
6. `make check` exits 0 and the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If no request shape reproduces a 2xx non-SERP body, stop and record the probe as unverified rather than writing a classifier against a body nobody captured. The surviving observation stays a record of the misclassification, not a mechanism claim.
- If the only reproducible 2xx body turns out to be a genuine SERP whose container changed, stop: that is drift, `parse_error` is correct, and this plan has no defect to correct.
- If the identity gate would need a network call, a rendering pass, or a new dependency to decide, stop and record the conflict.
- Do not delete the missing-container digest to make the interstitial case indistinguishable from drift.

## Required closure evidence

- The captured 2xx body, its metadata, and SHA-256 under `~/eggsearch-evidence/<date>/m038/`, with the request shape enumerated.
- Focused suite results and the `make check` log with `GATE_EXIT: 0`, retained under the same date directory.
- Live `s_cve_only` and `sec_cve` re-takes beside their `trial-r12` baselines.
- The advertised-surface measurement, unchanged.
- `plans/closure/mcp-tool-surface/038-status.md`, plus the registry and addendum updates.
