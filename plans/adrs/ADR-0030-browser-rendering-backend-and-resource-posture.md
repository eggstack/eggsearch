# ADR-0030: Browser Rendering Backend Selection and Resource Posture

Status: accepted
Date: 2026-12-02
Decision owners: project maintainers
Accepted: 2026-12-02 by maintainer instruction ("lets go with your recommendations on this, don't pursue lightpanda")
Affected subsystems: fetch and extraction; browser rendering; provider diagnostics; installation and deployment; release qualification.
Related: `plans/000-long-term-specification.md` §6, §7; `plans/002-long-term-roadmap.md`; ADR-0006; ADR-0014 §4-§5; ADR-0019 §5; ADR-0024; `plans/subsystems/browser-memory-and-rendering-efficiency-roadmap.md` M001-M003.

## Context and forces

ADR-0014 accepted browser rendering into the default artifact and bounded it with idle teardown, a session request cap, and honest failure codes. Its own qualification recorded the cost: **1,202,784 KiB peak process-tree RSS** for the browser arm against 24,096 KiB for the PDF arm. That figure is the dominant memory cost of the product, and it is paid by the full Chrome browser the lifecycle launches.

Rendering is escalation, not the hot path: `policy = "auto"` performs HTTP first and escalates only for a JavaScript shell, a non-interactive verification page, or a gated status. But when it does escalate, the cost is 30-40x the HTTP baseline, and the process stays resident for up to `idle_timeout_ms` (90 s default) afterwards.

Two facts constrain any answer.

1. **Persistent profiles need a headed browser.** `browser-login` launches the discovered executable with no `--headless` (`src/commands/browser_login.rs:130-161`), and a headless-only build has no headed mode.
2. **The browser is never bundled.** ADR-0014 and ADR-0024 keep Chrome a system runtime dependency; the crate ships no browser and no second artifact. Any backend choice must work with whatever the host provides.

A 2026-12-02 measurement on this repository (retained at `~/eggsearch-evidence/2026-12-02/browser-memory/`) compared three configurations through the real `web_fetch` browser path with the cache disabled:

| Configuration | Peak tree RSS (trivial page) | Peak (text article) | Peak (SSR app) |
|---|---:|---:|---:|
| System Chrome 158 | 945.8 MB | 1067.9-1085.8 MB | 1305.8 MB |
| `chrome-headless-shell` 158 | 337.1 MB | 407.3-450.5 MB | 564.5 MB |
| Lightpanda 1.1.0-nightly | 27.6 MB | not measured (CLI hang) | 25.5 MB |

The headless shell also returned 20-30 % faster and needed **no change to the CDP path**: `[fetch.browser].executable` already accepted it, because `--version` reports `Google Chrome for Testing 158.0.8127.91`, which satisfies the discovery product check and yields major 158.

Lightpanda is 7-20x lighter again, but it has no CSS pipeline: it fetched 2 of Chrome's 24 requests and produced an unstyled document in which every CSS-hidden menu is page text (+2.8 % `innerText` on the test article). Its screenshots are text-layout previews, not renders. It is AGPL-3.0, nightly-only, has no native Windows build, and requires glibc.

## Considered alternatives

1. **Keep one full Chrome for everything.** No change, no risk, no saving. Rejected: the measured 2.6x is available without touching the CDP implementation.
2. **Use `chrome-headless-shell` for every launch.** Simplest selection rule. Rejected: it removes headed login and therefore persistent profiles, which is a capability regression, not an optimisation.
3. **Two executables: a render executable and a headed executable.** **Selected.** Anonymous rendering prefers a headless-only Chromium build; profiles and `browser-login` require a headed-capable browser; a host with only Chrome behaves exactly as today.
4. **Adopt Lightpanda as the anonymous backend.** Rejected for now, and recorded as a non-goal rather than a deferred milestone. The memory case is genuine, but the retrieval-fidelity loss, the unlicensed-redistribution risk under AGPL-3.0, the nightly-only compatibility surface, and the absent Windows build are not offset by a saving the headless shell already delivers within the existing contract.
5. **Delegate rendering to a remote browser service.** Rejected: it changes the trust boundary (page content and cookies leave the host), contradicts ADR-0002's ownership of dynamic fetch, and adds an availability dependency the project has consistently refused.
6. **Bundle a Chromium build with the release.** Forbidden by `plans/000-long-term-specification.md` §6 and ADR-0014 §4.

## Decision

1. **Two browser slots.** Browser resolution produces a *render executable* and a *headed executable*. The render executable serves anonymous escalation and explicit `render = "browser"`. The headed executable serves `browser-login` and persistent-profile launches. A profile-scoped render is served by the headed executable, so a profile session never runs on a stack that cannot reproduce it.
2. **Resolution order.** `[fetch.browser].executable` remains the explicit render executable, so existing configuration keeps its meaning. A new optional `[fetch.browser].headed_executable` names the headed one. When either is unset, auto-discovery fills it: full Chrome/Chromium candidates for the headed slot, and full Chrome/Chromium followed by `chrome-headless-shell` for the render slot.
3. **A host with only Chrome is unchanged.** Both slots resolve to the same binary, the launch flags are the ones shipped today, and no new failure mode appears.
4. **A host with only a headless shell still renders, and refuses profiles honestly.** Anonymous escalation and explicit rendering work. `browser-login` and persistent-profile launches return a named reason (a new stable code, e.g. `browser_headed_unavailable`) instead of launching a binary that cannot show a window, and never silently fall back to an HTTP fetch.
5. **Resource posture is unchanged by default until it is qualified.** The filtering mechanism and its operator switch may land first; the anonymous-scope default changes only when a corpus gate shows the extracted text is unaffected. Stylesheets and scripts are never blocked. Site isolation, `--no-sandbox` semantics, per-request SSRF interception, and the process model stay as they are: `--single-process` and site-isolation relaxation are rejected for a surface that renders hostile pages.
6. **No new artifact, dependency, tool, argument, or preset.** The shell is a system runtime dependency in the same sense as Chrome; nothing is bundled and no crate is added. The MCP surface is untouched. The advertisement fingerprints pinned at `tests/mcp_tool_contract.rs:722,735` are unchanged by this decision, because they cover the tool advertisement, not `provider_status` response bodies.
7. **Lightpanda is a non-goal of this workstream.** It may be re-evaluated only under a new ADR with its own retrieval-quality and security qualification.

## Consequences and tradeoffs

- **Memory.** Anonymous rendering moves from 946-1306 MB peak to 337-565 MB for the measured fixtures, and the resident tail falls proportionally. Persistent-profile rendering keeps the full-Chrome cost, which is correct: a profile session is the one case that needs the full browser.
- **Latency.** The shell measured 20-30 % faster on the same fixtures. Cold start remains ~2 s for either backend.
- **Capability.** No loss for anonymous rendering. The old-headless stack is a `//content` wrapper, so chrome-layer features (extensions, some browser UI behaviour) are absent; none is used by the fetch path. Headed login is preserved by the second slot.
- **Diagnostics.** `provider_status.browser_capabilities` must name which executable serves which slot and whether it is headless-only; today a single `browser_family` cannot express the split. This is response-side only.
- **Deployment.** Operators gain a way to cut browser memory by installing a second binary; nothing becomes mandatory. Documentation must state that a headless shell alone cannot create profiles.
- **Measurement.** Every claim in this ADR comes from a debug build on one host. The milestone plans require a paired, same-session comparison before any ratio is treated as a result.

## Migration and compatibility

- Existing `[fetch.browser].executable` keeps its meaning; no key is removed or repurposed.
- Hosts without the shell are unaffected: discovery finds the same Chrome it finds today.
- `provider_status` additions are additive keys; any test that asserts an exact key set is updated in the same change, and no pinned advertisement value moves.
- Cached browser renders are stored as `RawRepresentation::BrowserDom` (`src/mcp/tools/web_fetch.rs:567`) with no backend dimension. The stored value is the rendered DOM, and re-derivation is backend-independent, so no cache-key change is required; a measurement must still bypass the cache so a stored DOM cannot mask the backend under test.

## Verification and status

Status is **accepted**. Acceptance is a decision, not evidence. The gates live in `plans/subsystems/browser-memory-and-rendering-efficiency-roadmap.md` and its milestone plans, and each is candidate-specific:

1. Discovered render and headed executables resolve correctly on: Chrome only, both, and shell only.
2. `browser-login` with only a shell returns the named reason and creates no profile.
3. Paired same-session peak and resident RSS for the fixture set, with the ratio gate the plan states.
4. The extraction corpus and browser-dependent suites are unchanged by filtering.
5. `make check` and the `browser-absence` CI lane stay green.
