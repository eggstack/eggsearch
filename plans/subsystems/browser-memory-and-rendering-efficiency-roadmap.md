# Browser Memory and Rendering Efficiency Roadmap

Status: closed

Long-term references:

- `plans/000-long-term-specification.md` §6, §7
- `plans/001-terminology-and-domain-model.md` §1
- `plans/002-long-term-roadmap.md`

Related ADRs:

- `plans/adrs/ADR-0030-browser-rendering-backend-and-resource-posture.md` (accepted; the decision this workstream executes)
- `plans/adrs/ADR-0014-browser-artifact-availability-and-render-bounds.md` (§4 bounded lifecycle, §5 honest failure codes)
- `plans/adrs/ADR-0019-broadened-challenge-coverage-and-browser-identity.md` (§5 browser identity)
- `plans/adrs/ADR-0024-browser-enabled-wheels-and-absent-browser-degradation.md` (absent-browser degradation)
- `plans/adrs/ADR-0006-keyless-deterministic-retrieval-and-optional-extraction.md`

## 1. Purpose and ownership boundary

Owns the memory and latency cost of the browser rendering path, and the selection of the executable that serves it. It does not own the decision to render: escalation policy, challenge completion, and the HTTP-first contract stay with the fetch subsystem and the agentic retrieval workstream.

In scope: which executable serves anonymous rendering, how it is discovered and reported, which subresources a text-only render is allowed to fetch, and the bounds that decide how long a browser stays resident.

Out of scope: the CDP client itself (`chromiumoxide`), extraction and rendering of the DOM, browser identity, challenge solving, proxy routing, PDF, and any alternative engine.

## 2. Work classification

- **Invariant.** Per-request SSRF interception, per-render isolation, timeout and concurrency bounds, honest failure codes, and the absence of any silent HTTP fallback in place of a requested render.
- **Capability.** Anonymous rendering served by a cheaper executable without losing anonymous rendering; a resource posture that a text-only caller can rely on.
- **Infrastructure.** A repeatable measurement harness and its recorded baseline.
- **Polish.** Diagnostic detail in `provider_status`; documentation of the two-executable layout.

## 3. Invariants that cannot regress

- Every browser request is re-validated before it is continued; a policy failure fails closed and is never continued.
- One render is one browser context; anonymous renders never share a context.
- `RenderPolicy::Auto` never errors; a render that cannot be served returns the HTTP document plus a structured warning and `browser_escalated: false`.
- An explicit `render = "browser"` or `browser_profile` request never degrades to an HTTP fetch.
- The advertised tool surface, its fingerprints, and the input-schema parity contract are unchanged.
- No browser binary and no new crate dependency enters the repository or a release asset.
- `--single-process`, site-isolation relaxation, and any change to `--no-sandbox` posture are rejected.

## 4. Non-goals

- Lightpanda or any non-Chromium engine. Recorded as a non-goal in ADR-0030 §7; re-evaluation requires a new ADR.
- Bundling a browser, or shipping a second artifact or feature-suffixed binary.
- Blocking stylesheets or scripts for a rendered page.
- A hard per-process memory ceiling enforced from inside the crate: `#![deny(unsafe_code)]` rules out `pre_exec` and `RLIMIT_AS`, so a hard ceiling remains operator guidance (cgroup, container limit).
- Changing escalation policy, cache policy, or the tool surface.

## 5. Current state

M001, M002, and M003 are closed, so this section records the delivered state; the pre-work measurements below are retained as the baseline the milestones were judged against.

Rendering is escalation and bounded as before: one `BrowserLifecycle` per process, idle teardown at 90 s (floor 5 s), `max_requests` 100 per session, one restart, global and per-origin concurrency of 1, per-navigation browser context isolation, and a per-request SSRF interceptor.

Delivered by this workstream:

- A repeatable harness, `scripts/browser_memory_probe.py` plus `make browser-memory-check`, outside every required gate because CI has no browser.
- Two executable slots. `[fetch.browser].executable` is the render slot and accepts a `chrome-headless-shell`; the optional `[fetch.browser].headed_executable` is the headed slot and never adopts a headless-only binary. `browser-login` and persistent-profile renders use the headed slot and fail with a named `browser_unavailable` reason when the host has none.
- A resource-posture switch and its counters: `[fetch.browser].resource_policy` (`full` | `text_only`), `[fetch.browser].js_heap_mb`, and `blocked_subresources` in `provider_status`.
- A measured negative result on leverage. On the fixture set the shell used 34.7-41.5 % of the reference peak and 38.0-41.5 % of the reference resident tree, while resource filtering moved peak tree RSS by -1.0 % to +4.7 % and the resident tail by at most 2.3 MB - inside the run-to-run spread. Every optional lever measured (filtering, heap bound, viewport, renderer-process-limit, BackForwardCache, shorter idle timeout) was therefore dropped and the shipping defaults are unchanged.

Post-work paired figures, the keep/drop table with its noise floor, and the retained probe identifiers are in `plans/closure/browser-memory-and-rendering-efficiency/`.

Measured baseline, 2026-12-02, debug build, cache disabled, retained at `~/eggsearch-evidence/2026-12-02/browser-memory/`:

| Configuration | Peak tree RSS | Resident after 2 s |
|---|---:|---:|
| System Chrome 158 (trivial / article / SSR) | 945.8 / 1067.9-1085.8 / 1305.8 MB | 720.1 / 679.6 / 682.4 MB |
| `chrome-headless-shell` 158 (same fixtures) | 337.1 / 407.3-450.5 / 564.5 MB | 240.2 / 256.1 / 259.5 MB |
| eggsearch HTTP-only baseline | 31.9 MB | — |

On the article fixture Chrome paused 24 requests: 1 document, 2 stylesheets, 4 scripts, and **17 images**. The shell rendered the same page through the same CDP code path with no source change.

## 6. Target architecture

Two resolved executables behind one lifecycle abstraction:

```text
[fetch.browser].executable        -> render slot  (anonymous render, explicit render)
[fetch.browser].headed_executable -> headed slot  (browser-login, persistent profiles)
auto-discovery fills either slot when unset
```

The render slot prefers a headless-only Chromium build when one is present; the headed slot requires a headed-capable browser. Both are reported separately in `provider_status.browser_capabilities`. Resource filtering is a decision inside the interceptor, applied after the SSRF verdict, scoped to anonymous renders, and observable through counters.

## 7. Dependency graph

```text
M001 measurement harness and baseline        (infrastructure)
   |
   +-- interface --> M002 render backend: headless shell   (capability)
   |                     |
   |                     +-- soft --> M003
   |
   +-- interface --> M003 resource filtering and lifecycle (capability)
```

- **hard:** none.
- **interface:** M001 exposes the probe invocation and its artifact schema; M002 and M003 are measured against it.
- **soft:** M003 and M002 both move the same numbers, so they are measured independently and reported together at closure.
- **operational:** the ratio gates require a host with both binaries; CI has no browser and stays out of the measurement path.

## 8. Milestones

### M001 — Browser memory and latency measurement harness

Class: infrastructure. Depends on: none.

Objective: make the RSS and latency comparison repeatable, documented, and retained, so M002 and M003 are judged against evidence rather than an ad-hoc session.

Deliverable boundary: an opt-in probe under `scripts/`, one `make` target outside `check`, an artifact schema, and a recorded baseline. No production-code change.

User value: an operator or maintainer can reproduce the numbers this workstream cites, on their own host, with one command.

Exit conditions: two backends measured on the fixture set with repeats, peak/resident/cold/warm recorded, artifacts retained under a dated evidence path, and the command documented.

### M002 — Anonymous render backend: `chrome-headless-shell`

Class: capability. Depends on: M001 (interface).

Objective: anonymous rendering is served by a headless-only Chromium build when the host provides one, while headed profiles and login keep a headed-capable browser, and both are reported honestly.

Deliverable boundary: discovery and capability model, launch and identity handling, headed resolution for `browser-login`, diagnostics, tests, and a paired measurement. No new tool, argument, preset, or dependency.

User value: rendering costs roughly a third of the memory it costs today on the fixtures, on hosts that install the second binary, with no loss of anonymous capability.

Exit conditions: all three discovery combinations behave as ADR-0030 §3-§4 states; the paired ratio gate passes; `make check` and the `browser-absence` lane are green; the profile-compatibility question is answered with evidence, not assumed.

### M003 — Resource filtering and memory-bounded lifecycle

Class: capability. Depends on: M001 (interface), M002 (soft).

Objective: stop paying for bytes a text-only render never reads, and bound the resident tail, with each lever measured rather than assumed.

Deliverable boundary: a resource-type decision in the existing interceptor, an operator switch and scope rule, a V8 heap bound, lifecycle bounds, counters, and a corpus gate that decides whether the anonymous default flips.

User value: less memory and bandwidth per escalated render, and a shorter tail after the last render.

Exit conditions: the mechanism lands with the default unchanged until the corpus gate passes; every default flip is backed by a measured delta; extraction output on the corpus is unchanged.

## 9. Cross-cutting requirements

- **Storage and migration.** No schema change. `RawRepresentation::BrowserDom` entries carry no backend dimension and need none, because the stored value is the rendered DOM; measurements must bypass the cache.
- **Protocol and compatibility.** No MCP tool, argument, preset, or advertised-schema change. `provider_status` gains additive keys; the advertisement fingerprints at `tests/mcp_tool_contract.rs:722,735` must not move.
- **Security and authorization.** Filtering runs after the SSRF verdict and can only ever deny more, never continue a request policy denied. No site-isolation or process-model relaxation. A headless-only executable must not silently serve a profile request.
- **Failure, timeout, recovery.** A render failure keeps today's taxonomy; new reasons are added only where a request cannot be served, and `auto` still degrades to the HTTP document with a warning.
- **Observability.** `provider_status.browser_capabilities` names the render and headed executables and reports blocked-subresource counters once filtering exists.
- **Performance and resources.** Every claimed reduction is a paired, same-session measurement with repeats; a debug-build figure is labelled as such.
- **Documentation and operations.** `docs/config.md`, `docs/features.md`, and `architecture/fetch.md` §9 describe the two slots and the resource posture; installation docs state that a headless shell cannot create a profile.

## 10. Verification strategy

`make check` for every milestone. The measurement harness is opt-in and never part of `check`, because CI has no browser. Browser behaviour is covered by the existing mock-backed suites and the `browser-absence` lane; the live measurement is retained as closure evidence with its probe identifiers, date, version, and egress class.

## 11. Risks and decision points

- **The shell is a different stack.** Old headless is a `//content` wrapper; a page may behave differently. Mitigation: the rendering contract and the shell share the same CDP path, and the corpus suites gate any extraction change.
- **Profile compatibility is answered by design, not by assumption.** A profile-scoped render is served by the headed slot, so a profile session never runs on a stack that cannot reproduce it. The residual risk is a host whose only browser is a shell: it renders anonymously and refuses profiles with a named reason.
- **Filtering can change page behaviour.** Scripts that wait on image loads, and layout-dependent scripts, can observe blocked requests. The corpus gate is the decision point, not an assumption.
- **Measurement noise.** Browser RSS varies with page and host; the plan requires repeats and a paired comparison, and treats a single run as insufficient.
- **Decision point:** if the shell cannot be served without weakening an invariant, M002 stops and returns to ADR-0030 alternative 1 rather than negotiating the invariant.

## 12. Completion definition

The workstream is complete when anonymous rendering on a host that provides both binaries is measured at or below the ratio gate with no capability loss; `browser-login` and profiles are served by a headed-capable browser with a named reason when none exists; the resource posture has either flipped on corpus evidence or stayed off with the measurement recorded; and every milestone has a closure record naming its candidate.

## 13. Milestone status

| Milestone | Class | Status | Implementation plan | Closure record |
|---|---|---|---|---|
| M001 | infrastructure | closed | `plans/implementation/browser-memory-and-rendering-efficiency/001-browser-memory-measurement-harness.md` | `plans/closure/browser-memory-and-rendering-efficiency/001-status.md` |
| M002 | capability | closed | `plans/implementation/browser-memory-and-rendering-efficiency/002-anonymous-render-backend-headless-shell.md` | `plans/closure/browser-memory-and-rendering-efficiency/002-status.md` |
| M003 | capability | closed | `plans/implementation/browser-memory-and-rendering-efficiency/003-resource-filtering-and-memory-bounded-lifecycle.md` | `plans/closure/browser-memory-and-rendering-efficiency/003-status.md` |
