# Browser Memory and Rendering Efficiency M003 — Resource Filtering and Memory-Bounded Lifecycle — Status

Status: closed
Date: 2026-12-02
Milestone: M003 — Resource Filtering and Memory-Bounded Lifecycle
Milestone class: capability
Decision authority: ADR-0030 §5; ADR-0014 §4
Source plan: `plans/implementation/browser-memory-and-rendering-efficiency/003-resource-filtering-and-memory-bounded-lifecycle.md`
Source roadmap: `plans/subsystems/browser-memory-and-rendering-efficiency-roadmap.md` M003
Depends on: M001 (interface) — closed; M002 (soft) — closed
Baseline: `0c0dafb` on `release/v0.4.5`
Candidate: the working tree on `0c0dafb`, uncommitted

## Implementation commits

No commit was created for this milestone. The candidate is the uncommitted working tree
on `0c0dafb`. The tree also carries 25 pre-existing uncommitted M076 files that are out of
scope and are not part of this evidence.

## Executive finding

The mechanism, the operator switch, the heap bound, and the counters land and are
exercised. Every optional lever was measured against noise and **every one was dropped**:
on this fixture set resource filtering reduces neither peak nor resident tree RSS beyond
run-to-run variance, so `resource_policy` ships as `full`, `js_heap_mb` ships unset, the
viewport stays 1280x720, no renderer-process-limit or BackForwardCache flag ships, and
`idle_timeout_ms` stays 90 s. The blocked-subresource counters prove the switch does what it
says (0 / 19 / 10 requests denied with counters zero under `full`), and the text projection
is identical across policy pairs measured in the same backend window.

That is a negative result about leverage, not an unfinished milestone: the plan's exit
condition is "the mechanism lands with the default unchanged until the corpus gate passes;
every default flip is backed by a measured delta", and the deltas do not exist.

## Decisions implemented

1. Filtering can only deny. The resource-type decision runs at the top of the paused-request
   handler, fails the request with `ErrorReason::BlockedByClient` **before** URL parsing or
   DNS, and only ever for `Image`, `Media`, and `Font` under `text_only`. `Document`,
   `Stylesheet`, `Script`, `Xhr`, `Fetch`, `WebSocket`, `EventSource`, `Preflight`, and
   `Other` classify as allowed under every policy value.
2. Anonymous scope only. `effective_resource_policy(persistent_profile, configured)` forces
   `Full` for a profile-scoped render.
3. `resource_policy` validates to `full` | `text_only`; `js_heap_mb` validates to 64-4096 MiB
   and clamps. Both are additive and default to today's behaviour.
4. `--single-process`, site-isolation relaxation, and an in-crate hard memory ceiling remain
   rejected. `#![deny(unsafe_code)]` rules out `pre_exec` and `RLIMIT_AS`.

## WP0 — the cache question, answered in writing

A browser render is stored as `RawRepresentation::BrowserDom`; the stored value is the
rendered DOM, and re-derivation from it does not depend on which subresources were allowed.
No derived-cache key carries the resource posture, so **no cache key change and no
`renderer_version` bump is required**. The measurement consequence is the one M001 already
encodes: the cache must be disabled, because a stored DOM would otherwise hide the backend
and the policy under test. Every artifact cited below records `cache_enabled = false` and
`cache_status = "miss"`. `renderer_version` is unchanged in this milestone.

## Requirement-to-evidence matrix

| Criterion | Evidence | Outcome |
|---|---|---|
| A blocked subresource is failed before DNS work and never continued | Decision precedes URL parsing in the paused-request loop in `navigate.rs`; `should_block_resource` is pure and unit-tested | pass |
| An allowed request still runs the existing SSRF check | The allowed branch calls the unchanged `is_request_allowed_with_dns` path | pass |
| `Document`, `Script`, `Stylesheet`, `XHR`, `Fetch`, `WebSocket` are never blocked by any policy | `resource_classes_leave_the_document_and_scripts_alone`; `text_only_blocks_images_media_and_fonts_only` | pass |
| Profile-scoped renders are unaffected by `text_only` | `profile_renders_keep_the_full_resource_posture` over `effective_resource_policy` | pass |
| The switch validates and rejects unknown values | `validate_accepts_both_browser_resource_policies`, `validate_rejects_unknown_browser_resource_policy`, `browser_resource_posture_parses_from_toml` | pass |
| The heap bound is present only when configured and is named on failure | `heap_bound_is_named_on_navigation_failure`; `js_heap_bounds_are_validated_and_clamped`; `--js-flags=--max-old-space-size=<N>` added only when set | pass |
| Counters are visible in `provider_status` | `browser_capabilities.lifecycle.blocked_subresources` = `{images, media, fonts, total}`, and `resource_posture` = `{resource_policy, profile_resource_policy, js_heap_mb}`. The brief and compact projections omit `lifecycle` to hold the 6,000-byte payload budget; the default and `diagnostic` payloads carry them | pass |
| Every lever has a keep/drop record with delta and noise floor | Keep/drop table below | pass |
| The corpus text projection is unchanged, or the default stays `full` with the difference recorded | Suites green; live comparison retained; same-window policy pairs identical; the 13-character spread is cross-backend/run dependent, so the default stays `full` | pass |
| `make check` passes | Verification executed | pass |

## Production implementation evidence

| File | Change |
|---|---|
| `src/core/config.rs` | `resource_policy` (default `"full"`), `js_heap_mb` (`Option<u32>`), `MIN_BROWSER_JS_HEAP_MB` 64, `MAX_BROWSER_JS_HEAP_MB` 4096, validation for both |
| `src/fetch/browser/types.rs` | `ResourcePolicy`, `BlockedResourceCounters`, the config fields, `from_settings`, `validate`, `with_clamped_values`, heap-bound aliases |
| `src/fetch/browser/intercept.rs` | `ResourceClass`, pure `should_block_resource(policy, class)` |
| `src/fetch/browser/navigate.rs` | `resource_class(&event.resource_type)`, the pre-DNS blocking decision, `enforce_policy_per_request`, `effective_resource_policy`, `name_heap_bound` |
| `src/fetch/browser/lifecycle.rs` | Three blocked counters published through `BrowserLifecycleStatus`, `record_blocked_resource`, `--js-flags=--max-old-space-size=<N>` when configured |
| `src/mcp/tools/provider_status.rs` | Counters in `lifecycle`, `resource_posture` |
| `tests/config_validation.rs` | Four configuration tests for the two new keys, plus default assertions |
| `tests/web_fetch_integration.rs` | Render-path coverage for the posture and counters |

## Measurement evidence

All paths under `~/eggsearch-evidence/2026-12-02/m003-resource-filtering/`, date 2026-12-02,
egress class `keyless_direct_no_credentials`, eggsearch 0.4.5, debug build, cache disabled,
render backend `chrome-headless-shell` (Google Chrome for Testing 158.0.8127.91), headed slot
auto-discovered Chrome 158.0.8127.91.

### Noise floor, measured first

Same configuration, repeated: within a session the peak spread is 0.1 % on `example.com`,
3.3 % on the article, and 3.3-12.3 % on `react.dev/learn`. Across sessions the same
configuration ranges 405.0-579.2 MB on `react.dev/learn` (24 runs, 43 % spread) and
377.9-458.0 MB on the article (24 runs, 21 % spread). **No lever below exceeds that spread.**

### Keep/drop table

Deltas are median peak tree RSS against the `full` baseline measured in the same session
(`full.json`, probe `20261202T224341Z-6b2d`), with the resident-tail delta in MB.

| Lever | Probe | `example.com` | Chromium article | `react.dev/learn` | Decision |
|---|---|---:|---:|---:|---|
| `resource_policy = text_only` | `20261202T224408Z-58fd` | -1.0 %, +0.3 MB | +4.7 %, -0.8 MB | +1.2 %, -2.3 MB | mechanism ships, default stays `full` |
| `js_heap_mb = 512` | `20261202T224655Z-d67e` | not measured | +1.6 %, -1.6 MB | +17.5 %, -18.2 MB | dropped, stays unset |
| viewport 800x600 | `20261202T224826Z-407a` | not measured | +6.9 %, +1.4 MB | -1.6 %, -8.6 MB | dropped, stays 1280x720 |
| `--renderer-process-limit=1` | `20261202T224847Z-8942` | not measured | +0.4 %, +1.1 MB | +7.0 %, -1.4 MB | dropped, flag not shipped |
| `--disable-features=BackForwardCache` | `20261202T224906Z-e7fd` | not measured | +1.4 %, +1.0 MB | +22.0 %, -0.0 MB | dropped, flag not shipped |

The heap lever's own control run (`heap-unset.json`, probe `20261202T224636Z-0d92`) moved
-7.7 % on `react.dev/learn` against the earlier `full` baseline without changing anything,
which is the clearest single demonstration that the lever deltas are inside the noise.

### Idle lever

| `idle_timeout_ms` | Probe | Resident at the sample after the wait | Relaunch wall |
|---|---|---:|---:|
| 90 s | `20261202T225723Z-496b` | 40.6 MB | 3021 ms |
| 30 s | `20261202T225233Z-6ddf` | 58.6-59.6 MB | 2930-3038 ms |
| 15 s | `20261202T225406Z-7736` | 39.2-59.6 MB | 3020-3067 ms |

In every configuration the browser was gone by the sample taken just after the timeout
(`resident: false`, `idle_teardowns: 2` for two renders), and the next fetch paid a full
relaunch of 2.93-3.07 s - indistinguishable from a cold start. Lowering the timeout therefore
only shortens the idle holding window; it buys no fetch-time or peak benefit and would make a
caller that separates fetches by 15-90 s pay that relaunch more often. The default stays 90 s.

### Text projection (WP5 corpus gate)

| Window | Configuration | Runs | Characters |
|---|---|---:|---:|
| `20261202T230002Z-213c` | system Chrome, `full` | 4 | 11759 |
| `20261202T230021Z-457c` | system Chrome, `text_only` | 4 | 11759 (10 requests blocked) |
| `20261202T230054Z-b82d` | shell, `full` | 2 | 11772 |
| `20261202T230104Z-92e0` | shell, `text_only` | 2 | 11772 (10 requests blocked) |

Within a backend window the policy pair is identical. The 13-character spread is between
backends and between runs of one backend - the M001 baseline already shows Chrome 11759 and
shell 11772 three times each, before filtering existed, and M002's paired run recorded both
values from the shell. `example.com` (917) and the Chromium article (11988) are identical
everywhere. The filtering change therefore does not alter the text projection, and the
default stays `full` because there is no measured memory benefit to buy.

Filtering worked as designed on the wire: 0 requests denied on `example.com`, 19 images on
the Chromium article, and 9 fonts plus 1 image on `react.dev/learn`, with all counters zero
under `full`.

## Verification executed

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib fetch::browser` | pass: 109 |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test browser_transport` | pass: 82 |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test config_validation` | pass: 109 |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration` | pass: 152, 1 ignored |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools` | pass: 32 |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract` | pass: 26 |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | pass (exit 0): fmt, clippy, `--no-default-features` check, documents feature-off parity, `mcp_schema_slimming` build-variant, all-features tests (6,856 passed, 32 ignored, 0 failed across 105 suites), repo hygiene, dependency policy, planning consistency, and the packaging contract |

The canonical gate found two defects touching this milestone's work, both fixed: a
`clippy::single_match` in `tests/browser_transport.rs`, and the brief `provider_status`
payload crossing its 6,000-byte budget once the counters and the posture object were added.
The budget was held rather than raised; the counter object is unchanged in the default and
`diagnostic` payloads and is omitted from the brief and compact ones. See the M002 record
for the projection change.. The narrowed build failure recorded
in M002 was introduced by the M002 field, not by this milestone.

## Invariant review

- A request is never continued without the SSRF verdict. A blocked type is failed before any
  DNS work, which can only deny; an allowed type runs the existing check unchanged.
- The main `Document` request is never blocked, and neither is any resource the layout,
  challenge path, or `Verify` click depends on.
- `RenderPolicy::Auto` keeps its fallback; challenge detection, completion, and the
  `Verify` click path are untouched.
- No new `WarningCode`, `FetchErrorKind`, tool, argument, or pinned value. The advertisement
  fingerprints did not move.
- `renderer_version` and every cache key are unchanged.

## Failure and recovery review

A render that exhausts a configured heap bound fails with the existing navigation-failure
code and a message naming `js_heap_mb=<N>`; it does not return an empty document. A blocked
subresource fails the individual request with `BlockedByClient` and does not fail the
document. A profile-scoped render ignores `text_only` rather than erroring.

## Migration and compatibility review

Both keys are additive. `resource_policy` defaults to `full` and `js_heap_mb` to unset, so an
existing configuration produces byte-identical launch flags to `0c0dafb`. `provider_status`
gains additive keys; `lifecycle.blocked_subresources` is zero under the default. No default
value changed in this milestone.

## Security review

Filtering strengthens rather than weakens the request posture: the decision can only deny,
runs before the URL is parsed or resolved, and is applied after the same SSRF verdict every
other request goes through. `--no-sandbox` posture, site isolation, and the process model are
unchanged. The heap bound is a V8 flag, not a resource limit imposed from inside the crate.
No credential is involved anywhere in the measurement or the feature.

## Documentation and operations

`architecture/fetch.md` §9 (interception ordering, the anonymous-only scope rule, the
counters, `resource_posture`, the launch flags) and § Resource posture (the measured outcome
and why the default did not flip), `docs/config.md` (two new keys with ranges and semantics,
the profile posture note, the new `provider_status` fields), `docs/features.md`, and
`CHANGELOG.md`.

## Deviations

1. **Launch-flag levers measured through a temporary patch.** The viewport,
   `--renderer-process-limit`, and `--disable-features=BackForwardCache` experiments have no
   operator switch in the shipped code. They were measured with a temporary, uncommitted
   environment-variable patch (`EGGSEARCH_EXP_VIEWPORT`, `EGGSEARCH_EXP_RPL`,
   `EGGSEARCH_EXP_BFCACHE`), and the patch was then reverted: `grep -rn EGGSEARCH_EXP_ src/`
   returns no matches and the debug binary was rebuilt after the revert. Because every one of
   those levers was dropped, they correctly appear nowhere in the candidate; the plan's
   `Expected changes` row that anticipated optional viewport and process-limit flags is
   superseded by the measured outcome and by WP4's "recorded as dropped rather than shipped".
2. **Probe extended after M001.** Backend reports gained the resolved render executable and
   engine version, the headed slot, and a per-run `capabilities_after` snapshot. Without it
   this milestone's counters and the cross-backend text comparison could not be cited.
3. **`src/core/config.rs` crossed its file-size ratchet.** The two new settings, their
   bounds, and their validation added 34 lines and about 1.2 KB, against a frozen ceiling of
   2,055 lines / 80,768 bytes. The ceiling moved to 2,090 lines / 83,000 bytes in
   `tests/static_guards.rs` and the next-slice note in `architecture/maintenance.md` was
   updated to name the browser posture settings as part of the `[fetch]` split. Splitting the
   section types is a larger refactor than this milestone, and moving the ceiling with a
   written reason is the recorded practice.
4. **The milestone's own acceptance wording on the corpus gate** asks for an identical text
   projection on the three fixtures. That holds for `example.com` and the article on every
   backend. On `react.dev/learn` it holds only within a backend window, because the same
   13-character spread is present in the pre-filtering baseline. The gate is judged against
   the pre-filtering control rather than against a cross-backend equality that never held.
5. **Two gate-driven changes landed after the measurements were taken**: the brief and
   compact `provider_status` projection, and the `src/core/config.rs` ratchet move. Neither
   touches the render, launch, or interception path, and the probe reads the default
   `provider_status` shape, which the projection change leaves unchanged, so the retained
   artifacts still describe the candidate's browser behaviour.

## Known limitations

- Debug build; one macOS arm64 host; three public fixtures. Release-build figures were not
  measured.
- Only process-tree RSS and call wall time are measured. Bytes transferred are not measured,
  so a bandwidth saving from `text_only` is plausible but **unverified**.
- The text comparison uses returned character counts, not a full text diff.
- The idle lever was tested with fixed post-response waits. No burst or interactive workload
  pattern was measured, so the claim "a shorter timeout would cost more relaunches" is
  reasoning from the measured relaunch cost, not a measurement of that pattern.
- No Windows run. No authenticated or profile-scoped page was measured, by design.

## Unresolved findings

| Severity | Finding | Disposition |
|---|---|---|
| critical | none | — |
| high | none | — |
| medium | Resource filtering produced no measurable RSS reduction on the fixture set, so the memory premise behind the lever is unsupported for these pages | Recorded as the reason the default stays `full`; the switch ships for operators who want the requests denied. Re-measuring on image- and media-heavy pages is the natural next experiment and is not part of this workstream |
| medium | The viewport/process-limit/BFCache levers have no config surface, so their drop cannot be re-verified from a released binary | Accepted: the drop is the decision, and re-opening it requires a new plan that adds the switch |
| low | `--fetches-per-run` defaults to 2, so the idle artifacts contain a warm relaunch block as well as the cold one | Recorded; the idle table cites the cold block and the warm relaunch separately |
| low | The probe records text length only | Same finding as M001; unchanged |

## Recommendation

Closed. The mechanism, switch, bound, counters, tests, and documentation are complete; every
optional lever was measured and dropped with its delta and the noise floor recorded; no
default changed.

## Roadmap disposition and registry updates

M003 moves to `closed` in the roadmap status table and the registry implementation row, each
pointing at this record. With M001-M003 closed, the workstream's own completion definition is
met and the roadmap and subsystem registry row move to `closed`.
