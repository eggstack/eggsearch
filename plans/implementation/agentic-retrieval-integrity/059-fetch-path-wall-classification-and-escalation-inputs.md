# M059 — Fetch-Path Wall Classification and Escalation Inputs

Status: closed
Date: 2026-12-01
Subsystem: agentic retrieval integrity
Milestone class: capability (correctness; upstream reachability)
Baseline: commit `b61fe92548ddf245f2d107f401bdb9f9467f133c` (`origin/main`, released as 0.4.5)
Corrects: none closed. Extends M022 (fetch-side classification) and M049 (non-success block
classification) to the general fetch path.
Decision authority: ADR-0017 (fetch-path challenge resolution); ADR-0019 §1–§2 (script-completed
interstitials); `architecture/engines.md` § Scraper Fidelity and § Challenge solving;
`plans/003-planning-process.md` §7. User approval of the 2026-12-01 sharp-search comparison.

References: `plans/000-long-term-specification.md` §2; ADR-0006; ADR-0009; ADR-0010; ADR-0019;
`architecture/fetch.md`; `docs/test-inventory.md`; `tests/web_fetch_integration.rs`;
`src/fetch/client.rs`; `src/fetch/challenge.rs`; `src/fetch/classify.rs`.

## Objective

Let the general fetch path classify a bot wall that arrives with a non-success status, and route
it to the mechanism that can actually clear it, without widening the set of statuses that render
unconditionally.

Today the fetch path decides a refusal from the status code alone. `src/fetch/client.rs:559-561`
returns `FetchError::HttpStatus(status, String::new())` for every status outside `200..300`, so
the body is discarded before `challenge::detect` or `classify_response` can see it, and
`is_browser_gated_status` admits only `429` and `5xx`. A wall served as `403` — the most common
refusal shape for Cloudflare, DataDome, PerimeterX, and Akamai — is therefore neither classified
nor escalatable, even when a browser is installed and available.

## Evidence (2026-12-01, this egress)

Release binary `eggsearch 0.4.5`, macOS arm64, no configuration file, keyless defaults.
Google Chrome is installed at `/Applications/Google Chrome.app`.

| URL | System | Observed |
|---|---|---|
| `https://stackoverflow.com/questions/11227809/…` | Cloudflare | `Error: fetch failed: http_status: HTTP error: 403`, no text, repeatable |
| `https://www.npmjs.com/package/react` | Cloudflare | `200`, correct description |
| `https://lore.kernel.org/lkml/` | Anubis | `200`; also `200` with `[search.challenge] enabled = false`, so no wall was presented |
| `https://sourceware.org/bugzilla/describecomponents.cgi?product=glibc` | Anubis | `200` |
| `https://trac.ffmpeg.org/wiki/Encode/H.264` | Anubis | `200`; also `200` with the solver disabled |

The three Anubis hosts prove nothing about solver coverage and must not be cited as such: the
control with the solver disabled returned the same `200`, so this egress was not challenged.
Only the stackoverflow `403` is a mechanism observation, and it is reproducible.

Mechanism:

- `src/fetch/client.rs:559-561` — `if !(200..300).contains(&status) { return Err(FetchError::HttpStatus(status, String::new())); }`.
  The empty string is the discarded body.
- `src/fetch/challenge.rs` — `detect`/`detect_html` and `is_browser_gated_status` (`429 | 500..=599`).
- `src/fetch/browser/escalation.rs:44` — `gated_status` accepts only what
  `is_browser_gated_status` admits, and only under `RenderPolicy::Auto`.
- `src/fetch/classify.rs:172` — `browser_rendering_is_warranted` is marker-driven, but it runs on a
  `200`-class response only, because a non-2xx never becomes one.

### Why the existing coverage missed it

The behaviour is pinned as intended. `tests/web_fetch_integration.rs:3797`
(`web_fetch_render_auto_no_escalate_403`) asserts `"403 should return an error, not escalate"`,
and `:6769` loops `[402, 403, 404]`. The status list was chosen to stop wasteful browser launches
on genuine denials, and "never render a 403" was correct for `402`/`404` but over-broad for `403`,
which carries both denials and script-completed walls.

M049 already established the corrected rule for the engine path — read the body on a non-success
status, and classify a matching marker as `blocked` rather than `http_status` — via
`read_search_body`. The fetch path was not brought along. This plan closes that asymmetry one step
further: the fetch path must distinguish a **challenge it can clear** from a **block it cannot**.

## Contract and invariants

- Keep the nine advertised tools, twelve callable names, aliases, accepted arguments, providers,
  default sets, and trust framing unchanged. No advertised schema or description change, so no
  fingerprint re-pin is expected.
- Keep `FetchErrorKind::HttpStatus` as the wire kind for every unclassified non-success response.
  Its rendered message must stay byte-identical for that case: `http_status: HTTP error: <status>`.
- `402` and `404` behaviour is unchanged: error, no render, no body read beyond the existing
  limits.
- A response whose body carries a **challenge** marker may escalate under `RenderPolicy::Auto`
  only. A response whose body carries a **block** marker never escalates and reports `blocked`.
- `RenderPolicy::HttpOnly` escalates nothing and solves nothing, as today.
- The sniffed body prefix is untrusted: it is never logged, never attached to an error message,
  never cached, and never serialized into diagnostics. Cookie and token values cannot reach
  `provider_status` through it.
- Every read stays bounded: the existing body cap governs, and the sniff adds its own ceiling.
- Tests stay keyless and network-independent.

## Expected production changes

| File | Change |
|---|---|
| `src/fetch/client.rs` | On a non-success status, read a bounded prefix of an HTML body before constructing the error, and classify it. |
| `src/fetch/challenge.rs` | Split script-completed verification from interactive challenge: `challenge-platform` and `cf-chl` alone are script-completed, not interactive. Add the fetch-side block markers. |
| `src/fetch/classify.rs` | Align `is_interactive_challenge` with the same split so the two classifiers cannot disagree. |
| `src/fetch/browser/escalation.rs` | `gated_status` also accepts a classified challenge wall, not only `429` and `5xx`. |
| `tests/web_fetch_integration.rs` | Replace the blanket `403` assertions with the three-way matrix. |
| `docs/test-inventory.md`, `architecture/fetch.md` | Record the new disposition and the narrowed "never render" rule. |

No CLI, configuration, provider, packaging, or dependency change is expected.

## Work packages

### WP1 — Bounded non-success body sniff (M)

Read at most `WALL_SNIFF_BYTES` (proposal: 8192) of the body when the status is `202`, `403`,
`405`, or `429`, the content type is HTML, and the body has not already been consumed. Classify
the prefix, then construct exactly one of:

- `HttpStatus(status, "challenge page detected (<kind>) on HTTP <status>")` for a challenge,
- `HttpStatus(status, "blocked by <marker> on HTTP <status>")` for a block page,
- `HttpStatus(status, String::new())` for everything else — byte-identical to today.

Rationale for reusing the variant instead of adding one: M049's precedent keeps the wire kind
stable, and no new `FetchErrorKind` is introduced.

### WP2 — Script-completed vs interactive, in both classifiers (M)

`challenge::is_interactive` currently matches `challenge-platform`, which Cloudflare emits on its
non-interactive JS challenge as well as on the Turnstile widget. Because
`classify::is_interactive_challenge` carries the same marker, a Cloudflare page classifies as
interactive and is never waited on. Until this is split, WP1 changes nothing for the single most
common wall.

Rule: `cf-turnstile`, `g-recaptcha`, `h-captcha`, `hcaptcha.com`, `recaptcha/api`, and the three
"verify you are human" titles stay interactive. `challenge-platform` and `cf-chl` alone, with none
of the widget markers present, are `ChallengeKind::Verification` — script-completed, eligible for
the existing render-and-wait path. Both classifiers must agree, and a test must assert that they do
for every fixture used by the other.

### WP3 — Header signals (S)

Read two response headers before deciding: `x-amzn-waf-action: challenge` (AWS WAF, answered as
`202` or `405`) and `cf-mitigated: challenge` (Cloudflare). Either one classifies the response as
a script-completed wall regardless of body markers, because the body is a script-only shell in
both cases. Absent headers change nothing.

### WP4 — Contract, tests, documentation (M)

Replace the pinned assertions rather than deleting them:

- `web_fetch_render_auto_no_escalate_403` becomes three tests: challenge body escalates once and
  serves; block body returns `blocked` with zero browser launches; markerless body returns
  `http_status` unchanged.
- The `[402, 403, 404]` loop keeps `402` and `404` and moves `403` to the matrix above.
- A negative control asserts the rendered error string for a markerless `403` is still exactly
  `http_status: HTTP error: 403`.
- `docs/test-inventory.md` row for `web_fetch_integration` names the three-way matrix;
  `architecture/fetch.md` states the narrowed rule.

## Ordering and dependencies

1. WP2 first — it is what makes WP1 meaningful for Cloudflare, and it is independently testable.
2. WP1, then WP3.
3. WP4 last, in the same change, because it changes a pinned contract.

Dependencies: hard — none. Interface — M049 (active: the engine-path classification rule this
mirrors), M055 (active: owns `render_suspected` and the sparse-page signal; see non-goals),
ADR-0017. Soft — M058 (active), same subsystem.

## Verification

Focused, on the candidate:

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib 'fetch::challenge'
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib 'fetch::classify'
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib 'fetch::browser::escalation'
```

Canonical gates:

```bash
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
git diff --check
```

Supplemental only: a live re-probe of the stackoverflow URL after the gate. Do not make network
access a CI requirement; if the probe cannot reproduce its shape, record it as unverified.

## Compatibility and migration

- A caller that relied on `403` never rendering now receives a rendered page for a
  challenge-bearing `403` under `auto`. That is the intended correction and belongs in
  `CHANGELOG.md`.
- A markerless `403` is unchanged in status, kind, message, and behaviour.
- No stored snapshot, cache entry, or snapshot key changes. A previously unreadable URL simply
  starts succeeding.
- Browser launches can increase for origins that serve challenge-bearing `403`s; the existing
  origin concurrency caps and circuit breaker bound that, and a block page never reaches them.

## Acceptance criteria

- A mocked `403` carrying a `challenge-platform` body escalates exactly once under `auto` and
  returns the served content with `browser_escalated: true`.
- A mocked `403` carrying a network-block body returns the classified block error and launches no
  browser.
- A mocked `403` with no markers returns `http_status: HTTP error: 403` byte-identically.
- `402` and `404` behave exactly as before, and `http_only` still never escalates.
- Every existing Anubis and ALTCHA solve path is unchanged, and no generic block page reaches the
  solver.
- `make check` and the planning consistency check pass on the candidate.
- A closure record at `plans/closure/agentic-retrieval-integrity/059-status.md` records the
  candidate SHA, requirement-to-evidence mapping, tests and gates, deviations, and residual risks.

## Stop conditions and non-goals

Stop and ask if the repair needs a new `FetchErrorKind`, a new warning code, a tool, alias,
argument, provider, or default-set change, or an advertised-schema change that re-pins the
fingerprint.

Do not implement a user-agent fallback ladder. Presenting a link-preview crawler's identity is a
named third party under ADR-0019 §5 and is not authorised here.

Do not add the link-count "sparse page" signal. It belongs to M055's outstanding WP2
(`render_suspected`), which already owns the thin-page decision, and two milestones must not both
own it. M059 consumes that decision if and when it lands.

Do not escalate `402`, do not retry an unclassified refusal, and do not treat a network block as
a solvable challenge — M049's controls showed a browser receives the same block.
