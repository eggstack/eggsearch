# Browser Memory and Rendering Efficiency M002 — Anonymous Render Backend — Status

Status: closed
Date: 2026-12-02
Milestone: M002 — Anonymous Render Backend: `chrome-headless-shell`
Milestone class: capability
Decision authority: ADR-0030 (accepted); ADR-0014 §4-§5; ADR-0019 §5; ADR-0024
Source plan: `plans/implementation/browser-memory-and-rendering-efficiency/002-anonymous-render-backend-headless-shell.md`
Source roadmap: `plans/subsystems/browser-memory-and-rendering-efficiency-roadmap.md` M002
Depends on: M001 (interface) — closed
Baseline: `0c0dafb` on `release/v0.4.5`
Candidate: the working tree on `0c0dafb`, uncommitted

## Implementation commits

No commit was created for this milestone. The candidate is the uncommitted working tree
on `0c0dafb`. The tree also carries 25 pre-existing uncommitted M076 files that are out
of scope and are not part of this evidence.

## Executive finding

Anonymous rendering is served by whichever executable the render slot resolves, and a
`chrome-headless-shell` is now a first-class render candidate. `browser-login` and
persistent-profile renders resolve a separate headed slot that never adopts a headless-only
binary, and a host without one gets a named `browser_unavailable` reason instead of a
launch. On the paired measurement the shell used 34.7-41.5 % of the reference peak and
38.0-41.5 % of the reference resident tree, comfortably inside the 0.60 gate, with identical
returned text length on two of three fixtures. The plan's ad-hoc "20-30 % faster" claim was
**not** reproduced: the harness measures -19.4 % to +7.5 % wall time depending on fixture.

## Decisions implemented

1. Two slots, one resolution order. Render slot: `[fetch.browser].executable` -> auto-discovery
   of Chrome/Chromium, then `chrome-headless-shell`. Headed slot:
   `[fetch.browser].headed_executable` -> `[fetch.browser].executable` when that binary is
   headed-capable -> auto-discovery of Chrome/Chromium only.
2. Profile renders use the headed slot, by decision. No compatibility test was run and none
   is claimed; a profile session is served by a headed-capable browser because a state
   reached on one stack is not evidence about another.
3. A degraded headed slot reuses `browser_unavailable` with a message naming the requirement.
   The `FetchErrorKind` taxonomy is unchanged. ADR-0030 §4's illustrative
   `browser_headed_unavailable` code was deliberately not adopted.
4. Family detection gains `BrowserFamily::HeadlessShell`; a filename containing both
   `headless` and `shell` is headless-only. `BrowserLifecycle` re-checks the capability as a
   second guard, so a lifecycle built from the wrong slot refuses a profile launch.

## Requirement-to-evidence matrix

| Criterion | Evidence | Outcome |
|---|---|---|
| Chrome only: identical executable for both slots, identical flags, no new failure mode | `headed_slot_falls_back_through_a_headed_capable_render_executable`; `--headless=new` still passed when `headed_capable`; `BrowserConfig::from_settings` unchanged | pass |
| Both present: anonymous and explicit renders use the shell | `render_slot_accepts_a_headless_shell_explicit_executable`; the paired measurement's shell backend rendered all three fixtures through the real `web_fetch` path | pass |
| Both present: `browser-login` and profile renders use Chrome | `slots_carry_a_distinct_render_and_headed_executable`; the shell backend's artifact records `headed_executable` as the auto-discovered `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome` | pass |
| Shell only: anonymous renders work | measurement backends with `headless_only: true` rendered `example.com` (917 chars), the Chromium article (11988), and `react.dev/learn` (11772) with `browser_escalated: false` and `cache_status: "miss"` | pass |
| Shell only: `browser-login` returns the named reason and creates no profile | `persistent_profile_refuses_a_headless_only_executable`; `browser_login` resolves the headed slot before creating a profile and the "profile created without a browser" branch was removed | pass |
| Shell only: a profile render is refused with the same reason | profile renders construct their lifecycle from the headed discovery and fail closed with `browser_unavailable: <reason>` | pass |
| Paired peak and resident ratios at or below 0.60 per fixture | `~/eggsearch-evidence/2026-12-02/m002-anonymous-render-backend/paired.json`, probe `20261202T224015Z-a454`: peak 0.348 / 0.408 / 0.347, resident 0.405 / 0.415 / 0.380 | pass |
| `provider_status` names both slots and their headless-only state | `render_executable`, `headed_executable`, `headed_unavailable_reason` present in every report including the not-compiled and not-discovered states. The brief and compact projections reduce each slot to its executable path plus `render_headless_only` / `headed_headless_only`, drop the constant `profile_resource_policy`, and omit `lifecycle`, which keeps the brief payload at 5,843 bytes | pass |
| No pinned fingerprint, tool name, argument, or `FetchErrorKind` changes | `tests/mcp_tool_contract` 26 passed; the pins at `tests/mcp_tool_contract.rs:722,735` did not move | pass |
| Host with no browser behaves as before | `browser_transport` absence tests (`capability_report_no_browser`, `orchestration_browser_availability_no_discovery`) pass; the CI `browser-absence` lane was not run in this session | partial (see Unresolved findings) |
| `make check` passes | recorded in Verification executed | pass |

## Production implementation evidence

| File | Change |
|---|---|
| `src/fetch/browser/types.rs` | `BrowserDiscovery.headed_capable`, `is_headless_only()`, `BrowserFamily::HeadlessShell`, `BrowserSlot`, `BrowserSlots`, `BrowserDiscoveryState::NotHeadedCapable` |
| `src/fetch/browser/discover.rs` | `discover_render_browser`, `discover_headed_browser`, `discover_browser_slots`, `browser_slot_report`, shell candidates, headed-only filtering; render-slot reason strings kept byte-identical |
| `src/fetch/browser/lifecycle.rs` | Launch from an explicit executable plus capability; `--headless=new` only when headed-capable; `BrowserLaunchError::HeadedUnavailable` for a profile launch on a headless-only build |
| `src/core/config.rs` | `[fetch.browser].headed_executable` (optional) |
| `src/mcp/state.rs` | `browser_headed_discovery_state`, `browser_headed_discovery()`, `browser_unavailable_reason(headed)` |
| `src/mcp/tools/{web_fetch,web_fetch_options,web_fetch_escalation,common}.rs` | Availability and reason routing by slot; a profile request routes to the headed slot |
| `src/commands/{browser_login,browser_profiles}.rs` | Headed-slot resolution before profile creation; named reason and no profile when absent |
| `src/mcp/tools/provider_status.rs` | Additive `render_executable`, `headed_executable`, `headed_unavailable_reason`; `compact_browser_capabilities` reduces the object inside the brief and compact projections |
| `tests/browser_transport.rs` | Six unix-only two-slot discovery tests and `fake_browser_executable` |

## Measurement evidence

Retained under `~/eggsearch-evidence/2026-12-02/m002-anonymous-render-backend/`, probe
identifier `20261202T224015Z-a454`, date 2026-12-02, egress class
`keyless_direct_no_credentials`, eggsearch 0.4.5, debug build, cache disabled, three
repeats per fixture, both backends in one session.

Reference: `Google Chrome 158.0.8127.91`. Candidate: `Google Chrome for Testing 158.0.8127.91`.

| Fixture | Reference peak median (max) MB | Shell peak median (max) MB | Peak ratio | Reference resident median MB | Shell resident median MB | Resident ratio |
|---|---:|---:|---:|---:|---:|---:|
| `example.com` | 969.0 (969.4) | 336.9 (337.1) | 0.348 | 591.0 | 239.2 | 0.405 |
| Chromium article | 1011.8 (1073.1) | 412.4 (413.7) | 0.408 | 617.0 | 256.3 | 0.415 |
| `react.dev/learn` | 1313.2 (1334.0) | 456.1 (552.3) | 0.347 | 677.6 | 257.4 | 0.380 |

Ratios of maxima: 0.348 / 0.386 / 0.414 peak and 0.365 / 0.378 / 0.380 resident. Every
figure is a debug build on one macOS arm64 host; release-build figures were not measured.

Wall time, same session: shell 2480 / 2863 / 2153 ms against Chrome 2308 / 3554 / 2548 ms,
i.e. +7.5 % on the trivial page and -19.4 % / -15.5 % on the two content pages. The M001
baseline shows the same shape (-13.1 % / -10.3 % / +7.7 %). **The plan's research claim of
"20-30 % faster" is not reproduced by the harness**; the measured range is -19 % to +8 %.

Text projection: `example.com` 917 and the Chromium article 11988 characters on both
backends. `react.dev/learn` returned 11772 characters on the shell and 11759 on Chrome in
the M001 baseline; M003's follow-up pairs show the same split and also 11759 from the shell
on some runs, so the difference is page/run dependent rather than a stable backend
difference. It is not a capability loss for this milestone and it is recorded as a known
limitation rather than explained away.

## Verification executed

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib fetch::browser` | pass: 109 |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test browser_transport` | pass: 82 |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test provider_routing provider_status` | pass: 50; the brief and compact budget tests included |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools` | pass: 32 |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract` | pass: 26 |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test keyless_core` | pass: 24 |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | pass (exit 0): fmt, clippy, `--no-default-features` check, documents feature-off parity, `mcp_schema_slimming` build-variant, all-features tests (6,856 passed, 32 ignored, 0 failed across 105 suites), repo hygiene, dependency policy, planning consistency, and the packaging contract |

The canonical gate found three defects in this milestone's own work, all now fixed: a
`clippy::single_match` in `tests/browser_transport.rs`; the new
`browser_headed_discovery_state` initialisers were not behind `#[cfg(feature = "browser")]`,
so `cargo check --no-default-features` failed with four errors; and the additive
`browser_capabilities` detail pushed the brief `provider_status` payload to 6,245 bytes
against its 6,000-byte agent budget (`tests/provider_routing.rs`). The budget was held and
the payload reduced, rather than the bound raised: brief and compact now carry the slot
paths and headless-only flags, drop the constant `profile_resource_policy`, and omit
`lifecycle`, giving 5,843 bytes with the full shape unchanged in the default and
`diagnostic` payloads. All three findings existed only in the working tree and none reached
a commit.

## Invariant review

- Per-request re-validation is untouched: no change to `intercept.rs` in this milestone.
- Anonymous launches remain incognito with a fresh ephemeral `--user-data-dir` and one
  context per render; the shell sees the same flag set minus `--headless=new`.
- The user agent still presents the detected major, never a `Headless` token.
- An explicit `render = "browser"` still never degrades to an HTTP fetch; the headed slot's
  absence fails the request with a named reason.
- No advertised value, tool name, argument, or fingerprint changed.

## Failure and recovery review

A host with no headed slot fails `browser-login` before creating a profile directory, so no
half-created profile is left behind. A profile request on such a host returns
`browser_unavailable` with the headed reason rather than launching a binary that cannot
serve it. `RenderPolicy::Auto` still falls back to the HTTP document with a warning when
rendering is unavailable.

## Migration and compatibility review

`[fetch.browser].executable` keeps its meaning (the render executable). `headed_executable`
is additive and optional; unset means the documented fallback chain. An operator who pointed
`executable` at a full Chrome keeps that binary for `browser-login` through the fallback.
`provider_status.browser_capabilities` gains additive keys; no consumer test asserted an
exact key set.

## Security review

The change moves executable selection, not the trust boundary. `--no-sandbox` posture is
unchanged. A configured-but-invalid path in either slot stops that slot with
`ExplicitPathInvalid` and never falls back to auto-discovery, so a typo cannot silently
select a different binary. No new crate, no bundled browser, no new artifact.

## Documentation and operations

`architecture/fetch.md` §9 (two slots, discovery order, lifecycle flags, no-Chrome table row),
`docs/config.md` (the new key, full discovery order including the shell, the degradation row
for a headed-only profile request, the `provider_status` fields and their brief-projection
shape), `docs/features.md`
(two-slot paragraph, shell limitation), `docs/installation.md` (a headless shell cannot open
a headed login), and `CHANGELOG.md`.

## Known limitations

- Debug build, one host, three public fixtures.
- Profile-scoped rendering on a headless-only host is refused by decision; no compatibility
  experiment was performed, and none is claimed.
- `react.dev/learn` text length varies by 13 characters across backends and runs. The cause
  was not isolated to a specific hydration or DOM difference; only the length is recorded.
- The CI `browser-absence` lane is the regression control for the no-browser host and was not
  executed in this session; the local absence tests and the absence-shaped unit states are the
  substitute evidence.

## Unresolved findings

| Severity | Finding | Disposition |
|---|---|---|
| critical | none | — |
| high | none | — |
| medium | The plan's `Current implementation evidence` states the shell is "20-30 % faster"; the harness measures -19 % to +8 % | Recorded here rather than edited into the plan, because a closed plan is not silently amended. The roadmap and registry do not repeat the claim |
| medium | The new `ServerState` field was initially not feature-gated, so the narrowed build failed | Fixed in this milestone; recorded because it shows the feature-off parity stage is load-bearing |
| low | The hosted absence lane was not run | Substitute evidence recorded above; the lane runs in CI on the next push |
| low | `react.dev/learn` text length differs by 13 characters across backends and runs | Recorded as page/run dependence; M003 shows the same spread within one backend |

## Recommendation

Closed. The capability is delivered, measured inside the gate, and documented; the residual
items are a corrected latency claim and a not-run hosted lane, neither of which is a
capability defect.

## Roadmap disposition and registry updates

M002 moves to `closed` in the roadmap status table and the registry implementation row, each
pointing at this record.
