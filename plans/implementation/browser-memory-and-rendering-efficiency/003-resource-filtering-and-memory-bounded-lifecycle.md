# M003 — Resource Filtering and Memory-Bounded Lifecycle

Status: closed
Date: 2026-12-02
Subsystem: browser memory and rendering efficiency
Milestone class: capability
Baseline: commit `0c0dafb` on `release/v0.4.5`. The uncommitted M076 working tree is out of scope.
Source roadmap: `plans/subsystems/browser-memory-and-rendering-efficiency-roadmap.md` M003
Depends on: M001 (interface — measurement harness), M002 (soft — the backend under test)
Closure: `plans/closure/browser-memory-and-rendering-efficiency/003-status.md`
References: ADR-0030 §5; ADR-0014 §4; `src/fetch/browser/navigate.rs`; `src/fetch/browser/intercept.rs`; `src/fetch/browser/lifecycle.rs`; `src/fetch/browser/types.rs`; `src/core/config.rs`; `docs/config.md`; `architecture/fetch.md` §9.

## Objective

Stop paying for bytes a text-only render never reads, and bound the resident tail, with every lever measured on this host before it becomes a default.

## Non-goals

- Blocking stylesheets or scripts. Layout-dependent scripts and challenge detection depend on both.
- `--single-process`, site-isolation relaxation, or any `--no-sandbox` change.
- A hard memory ceiling enforced inside the crate: `#![deny(unsafe_code)]` rules out `pre_exec` and `RLIMIT_AS`.
- Lightpanda or any non-Chromium engine.
- Changing escalation policy, cache policy, the tool surface, or the browser backend (M002 owns that).
- Filtering profile-scoped renders. A profile render exists to reproduce a state; it keeps the full resource posture.

## Current implementation evidence

- `block_media` sets only `--autoplay-policy` (`lifecycle.rs:261`), and `docs/config.md` describes it as "Block media autoplay". No resource of any type is blocked.
- The interceptor continues every request whose URL passes `is_request_allowed_with_dns`; it has no resource-type input (`navigate.rs`, `intercept.rs`).
- `Fetch.requestPaused` carries `resourceType`; the 2026-12-02 CDP run observed `Document`, `Script`, `Stylesheet`, and `Image` values.
- On the article fixture Chrome paused 24 requests: 1 document, 2 stylesheets, 4 scripts, **17 images**. The text projection uses none of the 17.
- Lifecycle bounds today: `idle_timeout_ms` 90 s default (floor 5 s), `max_requests` 100, one restart, concurrency 1. No subresource counters exist.
- `createTarget` requests a 1280x720 viewport (`navigate.rs`); nothing tunes it.
- Third-party measurement of image blocking on a low-image page showed a negligible RSS change (540 → 539 MB), which is exactly why every lever here is measured rather than assumed.

## Invariants

- A request is never continued without the SSRF verdict. A blocked type is failed **before** any DNS work, which can only deny; an allowed type runs the existing check unchanged.
- The main `Document` request is never blocked. Neither are `Script`, `Stylesheet`, `XHR`, `Fetch`, `WebSocket`, `EventSource`, or `Preflight`.
- `RenderPolicy::Auto` keeps its fallback: an unrenderable page still returns the HTTP document with a warning.
- Challenge detection, completion, and the `Verify` click path are unchanged.
- Extraction output for the corpus is unchanged; a difference is a failed gate, not a tolerance to absorb quietly.
- No new `WarningCode`, `FetchErrorKind`, tool, argument, or pinned value.

## Expected changes

| Area | Change |
|---|---|
| `navigate.rs` | Resource-type decision in the paused-request handler; counters; optional heap flag plumbed at launch |
| `intercept.rs` | A pure predicate for the blocked-type decision, unit-tested without a browser |
| `lifecycle.rs` | Heap flag, optional viewport and process-limit flags, blocked-subresource counters in status |
| `types.rs`, `core/config.rs` | `resource_policy`, `js_heap_mb`, and the measured lifecycle values, each with validation and clamping |
| `src/mcp/tools/provider_status.rs` | Blocked-subresource counters |
| `docs/config.md`, `docs/features.md`, `architecture/fetch.md` §9 | The posture, the scope rule, and the measured defaults |

## Compatibility and migration

- `[fetch.browser].resource_policy` is additive and defaults to `"full"` until the corpus gate passes; an operator can opt into `"text_only"` immediately.
- `[fetch.browser].js_heap_mb` is additive and unset by default.
- A default change to `idle_timeout_ms` is a behaviour change and is recorded as such; the floor and the documented range stay.
- `provider_status.browser_capabilities.lifecycle` gains counters; existing fields keep their meaning.

## Work packages

### WP0 — Decide the cache question in writing (P1, S)

Confirm that browser renders stored as `RawRepresentation::BrowserDom` are unaffected by filtering changes because the stored value is the DOM, and record that a measurement must bypass the cache. If any derived-cache key would need a bump, stop and return a decision rather than bumping `renderer_version` silently.

Acceptance: a written record in the plan or closure naming the answer and the evidence.

### WP1 — Resource-type decision (P1, M)

Add a pure predicate over the paused request's `resourceType` and the effective policy, applied before DNS work and only ever denying. Failed requests use `Fetch.failRequest` with `BlockedByClient`. Counters increment per blocked type.

Acceptance: unit tests cover every resource type; a blocked image is failed without a DNS lookup; an allowed request still runs the existing SSRF check; the document request is never blocked.

### WP2 — Operator switch and scope (P1, S)

`resource_policy = "full" | "text_only"`, validated, applied to anonymous scope only; a profile-scoped render forces `"full"` and the response or capability report says so.

Acceptance: configuration tests cover both values and an invalid value; a profile render is unaffected by `"text_only"`.

### WP3 — Heap bound (P2, S)

`js_heap_mb` maps to `--js-flags=--max-old-space-size=<N>` with a floor and a ceiling; unset means the flag is absent. A render that fails because the heap was exhausted maps to an existing failure code with a message naming the bound.

Acceptance: the flag is present only when configured; an exhausted render returns a named error rather than an empty document.

### WP4 — Measured experiments (P1, M)

Run each lever against the M001 harness on the fixture set, three repeats, compared with the M002 baseline in the same session:

| Lever | Values measured |
|---|---|
| `resource_policy` | `full` vs `text_only` |
| `js_heap_mb` | unset vs 512 |
| Viewport | 1280x720 vs 800x600 |
| `--renderer-process-limit=1` | off vs on |
| `--disable-features=BackForwardCache` | off vs on |
| `idle_timeout_ms` | 90 s vs 30 s vs 15 s, reporting resident tail and relaunch cost |

Acceptance: a keep/drop decision per lever with its delta and the noise floor; a lever that does not exceed the noise is recorded as dropped rather than shipped.

### WP5 — Corpus gate (P1, M)

Run the extraction and browser suites, and a live three-fixture text comparison with `full` against `text_only`. The text projection must be identical on fixtures whose content is not image-gated; any difference is recorded with the page and the mechanism.

Acceptance: `tests/web_fetch_integration`, `tests/browser_transport`, and the corpus suites pass; the live comparison is retained; a difference either blocks the default flip or is recorded as an accepted, explained change with the default left `full`.

### WP6 — Defaults and documentation (P2, S)

Flip a default only where WP4 and WP5 support it, and document each with its measurement.

Acceptance: every default change names the artifact and the delta; unchanged defaults record why.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib fetch::browser
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test browser_transport
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 make check
make browser-memory-check
```

## Static guards and documentation

- `tests/static_guards.rs` must stay green; the interceptor must keep its fail-closed ordering, which the guard suite covers indirectly through the fetch policy tests.
- Update `architecture/fetch.md` §9 (interception ordering, the scope rule, the counters), `docs/config.md` (two new keys and every changed default), and `docs/features.md`.

## Acceptance criteria

- A blocked subresource is failed before DNS work and never continued; an allowed one still runs the SSRF check.
- `Document`, `Script`, `Stylesheet`, `XHR`, `Fetch`, and `WebSocket` are never blocked by any policy value.
- Profile-scoped renders are unaffected by `text_only`.
- Every lever has a keep/drop record with its measured delta and the noise floor.
- The corpus text projection is unchanged, or the default stays `full` with the difference recorded.
- Counters are visible in `provider_status`.
- `make check` passes.

## Stop conditions

Stop and return a decision if: `resourceType` is missing from the paused event on the supported browser builds; a filtering change alters extraction on the corpus beyond the recorded comparison; a counter or key would move a pinned value; or the heap flag turns ordinary page loads into failures at the value being considered.

## Closure evidence required

The measurement artifact with probe identifiers; the keep/drop table with deltas; the corpus results and the live text comparison; every default change with its evidence; `make check` on the exact candidate; and a statement of which levers were dropped and why.
