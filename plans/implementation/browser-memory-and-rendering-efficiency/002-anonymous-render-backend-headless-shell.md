# M002 — Anonymous Render Backend: `chrome-headless-shell`

Status: closed
Date: 2026-12-02
Subsystem: browser memory and rendering efficiency
Milestone class: capability
Baseline: commit `0c0dafb` on `release/v0.4.5`. The uncommitted M076 working tree is out of scope.
Source roadmap: `plans/subsystems/browser-memory-and-rendering-efficiency-roadmap.md` M002
Depends on: M001 (interface — the measurement harness and its artifact schema)
Closure: `plans/closure/browser-memory-and-rendering-efficiency/002-status.md`
References: ADR-0030; ADR-0014 §4-§5; ADR-0019 §5; ADR-0024; `src/fetch/browser/discover.rs`; `src/fetch/browser/lifecycle.rs`; `src/fetch/browser/types.rs`; `src/commands/browser_login.rs`; `src/mcp/tools/provider_status.rs`; `docs/config.md`; `docs/features.md`; `architecture/fetch.md` §9.

## Objective

Anonymous rendering is served by a headless-only Chromium build when the host provides one, at roughly a third of the memory the full browser uses, while persistent profiles and `browser-login` keep a headed-capable browser and every degraded case is named rather than silent.

## Non-goals

- Resource filtering, heap bounds, or lifecycle-tuning changes. Those are M003.
- A new tool, argument, preset, output-schema key, default, or `FetchErrorKind`.
- Bundling a browser, adding a crate, or shipping a second artifact.
- Any non-Chromium engine. Lightpanda is a non-goal of the workstream (ADR-0030 §7).
- Changing the escalation policy, the challenge path, or `--no-sandbox` posture.
- Profile renders on the headless shell. They are routed to the headed slot by decision; see "Decisions recorded".

## Current implementation evidence

- Discovery resolves one executable: explicit `[fetch.browser].executable`, else Linux well-known paths, macOS bundles, then `PATH` names `google-chrome-stable`, `google-chrome`, `chromium`, `chromium-browser` (`discover.rs`). `chrome-headless-shell` is not a candidate.
- Validation requires `path.exists()`, `is_file()`, an executable bit, a 5 s `--version` probe, `has_recognized_version_output` (product prefix plus a parsed major), and `parse_browser_major_version` (`profiles.rs:308`, first digit run).
- `chrome-headless-shell --version` prints `Google Chrome for Testing 158.0.8127.91`: the prefix check passes and the major is 158. Pointing `executable` at it rendered the fixture set through the real `web_fetch` path with **no source change**, including `--headless=new`, the user-agent override, per-render context isolation, and `Fetch` interception.
- `BrowserDiscovery { path, family, version, source }` (`types.rs`) carries no notion of headed capability, and `detect_family` classifies by filename: `chrome-headless-shell` reports `BrowserFamily::Chrome`.
- `BrowserLifecycle::launch` passes `--headless=new`, `--no-sandbox`, `--disable-default-args`, `--incognito` for anonymous mode, `--user-data-dir`, and a `--user-agent` built from the discovered major (`lifecycle.rs`). The shell tolerated all of them.
- `browser-login` launches `discovery.path` with no `--headless` (`browser_login.rs:130-161`), so a headless-only executable cannot serve it.
- `browser_capability_report(compiled, enabled, discovery)` reports one executable: `path_source`, `browser_family`, `browser_version`, `usable` (`discover.rs`).
- Browser renders are stored as `RawRepresentation::BrowserDom` (`src/mcp/tools/web_fetch.rs:567`) with no backend dimension in the raw key. The stored value is the rendered DOM and re-derivation is backend-independent, so no cache-key change is required; measurements must bypass the cache (M001 does).
- The advertisement fingerprints pinned at `tests/mcp_tool_contract.rs:722,735` cover the tool advertisement, not `provider_status` response bodies. Additive response keys do not move them.
- Measured 2026-12-02 (debug build, cache disabled): peak 337.1-564.5 MB against Chrome's 945.8-1305.8 MB on the same fixtures, 20-30 % faster. Retained at `~/eggsearch-evidence/2026-12-02/browser-memory/`.

## Decisions recorded

1. **Two slots, one resolution order.** Render slot: `[fetch.browser].executable` → auto-discovery (Chrome/Chromium first, then `chrome-headless-shell`). Headed slot: `[fetch.browser].headed_executable` → `[fetch.browser].executable` when that binary is headed-capable → auto-discovery of Chrome/Chromium only. The fallback through `executable` preserves today's behaviour for an operator who points it at a custom Chrome path.
2. **Profile renders use the headed slot.** A persistent-profile render never runs on a headless-only executable, because a profile session exists to reproduce a state that a different stack may not reproduce. This closes the profile-compatibility question by design rather than by assumption.
3. **A degraded headed slot reuses `browser_unavailable`.** The message names the headed requirement and the discovered executable. No new `FetchErrorKind` is introduced, so the documented 33-variant taxonomy is unchanged.
4. **Family detection gains a variant.** `chrome-headless-shell` reports a dedicated family rather than `Chrome`, because `provider_status` uses the family to describe the executable.

## Invariants

- Every browser request is still re-validated per request; nothing in this milestone touches `intercept.rs`.
- Anonymous mode still launches incognito with a fresh ephemeral `--user-data-dir` and one browser context per render.
- The user-agent continues to present the detected major, never a `Headless` token (ADR-0019 §5).
- A host with only Chrome behaves exactly as today: same binary for both slots, same flags, same diagnostics fields.
- An explicit `render = "browser"` never degrades to an HTTP fetch; a missing headed slot fails `browser-login` with a reason and creates no profile.
- No advertised value, tool name, argument, or pinned fingerprint changes.

## Expected changes

| Area | Change |
|---|---|
| `types.rs` | `BrowserDiscovery` gains a headed-capability flag; `BrowserFamily` gains a headless-shell variant; a resolved pair type for the two slots |
| `discover.rs` | Shell candidates for the render slot; headed-capable filtering for the headed slot; `browser_capability_report` describes both slots |
| `lifecycle.rs` | Launch from an explicit executable and capability flag instead of one discovery; omit `--headless=new` for a headless-only build; profile mode requires a headed executable |
| `browser_login.rs` | Resolve the headed slot; return the named reason when none exists |
| `src/mcp/tools/provider_status.rs` | Report render and headed executables separately with family, version, and headless-only flag |
| `src/fetch/browser/mod.rs` | Re-export the new types |
| `architecture/fetch.md` §9 | Discovery, lifecycle, identity, and the two slots |
| `docs/config.md`, `docs/features.md`, `docs/installation.md` | The new key, the resolution order, and the shell-only limitation |

## Compatibility and migration

- `[fetch.browser].executable` keeps its meaning (the render executable). No key is removed, renamed, or repurposed.
- `[fetch.browser].headed_executable` is optional; unset means the documented fallback chain.
- Absent-browser behaviour is unchanged: `browser_not_compiled_in`, `browser_disabled`, `browser_unavailable` keep their meanings, and `auto` still returns the HTTP document with a warning.
- `provider_status.browser_capabilities` gains additive keys; any test asserting an exact key set is updated in the same change.

## Work packages

### WP1 — Capability model (P1, S)

Add the headed-capability flag, the headless-shell family variant, and a resolved-pair type. `detect_family` recognises `chrome-headless-shell` by filename.

Acceptance: unit tests cover the three families and the capability flag; nothing else compiles differently.

### WP2 — Discovery of the two slots (P1, M)

Render slot: explicit → Chrome/Chromium candidates → `chrome-headless-shell` candidates (Linux paths, macOS bundle, `PATH` name). Headed slot: explicit → `executable` when headed-capable → Chrome/Chromium candidates only. A configured-but-invalid value keeps the existing `ExplicitPathInvalid` behaviour and never falls back.

Acceptance: discovery tests cover Chrome only, both present, shell only, explicit render with auto headed, and explicit invalid.

### WP3 — Launch (P1, M)

`BrowserLifecycle` is constructed from an explicit executable and capability rather than one discovery. Anonymous launch omits `--headless=new` for a headless-only build and keeps every other flag. Identity and ephemeral-directory behaviour are unchanged.

Acceptance: launch tests assert the flag set per capability; `browser_transport.rs` passes; a shell render returns content through `web_fetch`.

### WP4 — Headed routing (P1, S)

`browser-login` and profile launches resolve the headed slot. When it is absent, the command returns `browser_unavailable` with a message naming the requirement and the discovered executable, and creates no profile.

Acceptance: a shell-only configuration produces that reason and no profile directory; a Chrome-only configuration behaves as today.

### WP5 — Diagnostics (P2, S)

`provider_status.browser_capabilities` reports `render_executable` and `headed_executable`, each with family, version, source, and headless-only, plus `headed_unavailable_reason` when the slot is empty. Existing fields keep their meaning.

Acceptance: the three discovery combinations are asserted; no pinned fingerprint moves.

### WP6 — Tests and guards (P1, M)

Extend `tests/browser_transport.rs` and the discovery unit tests; keep the `browser-absence` CI lane green by configuring an invalid explicit path, which must still report `ExplicitPathInvalid`.

Acceptance: each new test fails when its change is reverted; the absence lane passes unchanged.

### WP7 — Paired measurement (P1, S)

Run the M001 harness in one session on the fixture set against system Chrome and the shell, three repeats each, and retain the artifact.

Acceptance: peak and resident ratios are at or below **0.60** per fixture on the paired run; the artifact names both engine versions. If a fixture exceeds the gate, record it and do not claim a reduction for that class.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib fetch::browser
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test browser_transport
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools provider_status
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test keyless_core
RUSTUP_TOOLCHAIN=1.89.0 make check
make browser-memory-check
```

## Static guards and documentation

- `tests/static_guards.rs` must stay green; no guard is expected to change.
- The absence lane in CI is the regression control for a host with no browser.
- Update `architecture/fetch.md` §9 (discovery, lifecycle, identity), `docs/config.md` (the new key and resolution order), `docs/features.md` (what rendering uses), and `docs/installation.md` (a shell alone cannot create a profile).

## Acceptance criteria

- Chrome only: identical executable for both slots, identical flags, no new failure mode.
- Both present: anonymous and explicit renders use the shell; `browser-login` and profile renders use Chrome.
- Shell only: anonymous and explicit renders work; `browser-login` returns the named reason and creates no profile; a profile render is refused with the same reason.
- Paired peak and resident ratios are at or below 0.60 per fixture.
- `provider_status` names both slots and their headless-only state.
- No pinned fingerprint, tool name, argument, or `FetchErrorKind` changes.
- `make check` passes.

## Stop conditions

Stop and return a decision if: any pinned fingerprint or advertised byte count moves; a new `FetchErrorKind` is needed; the shell cannot be launched under the existing flag and identity posture without weakening an invariant; or the two-slot resolution cannot preserve an operator's custom `executable` for `browser-login`.

## Closure evidence required

The paired measurement artifact path and probe identifiers; the three discovery combinations exercised with their observed codes; `make check` on the exact candidate; the absence lane result; and a statement that profile renders are served by the headed slot by decision, not by a compatibility test that was never run.
