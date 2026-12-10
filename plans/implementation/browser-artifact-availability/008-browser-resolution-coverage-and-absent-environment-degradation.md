# M008 — Browser Resolution Misses the Chrome-for-Testing Layout, Classifies a Renamed Headless Shell as Headed, and Has No Executable Lane for a Host With Neither

Status: closed
Date: 2026-12-09
Owner: browser resolution in `src/fetch/browser/discover.rs`, and the absent-browser contract it serves
Subsystem: browser artifact availability and render bounds
Planning baseline: `1fc478462523793d57a926155d0b7861069eb64f` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-125-g1fc4784`), clean working tree
Predecessor (closed, not reopened): M006 (absent-browser degradation contract), ADR-0024 (browser-enabled wheels and absent-browser degradation), and ADR-0030 (browser rendering backend selection and resource posture). This plan corrects resolution and degradation behaviour those milestones did not cover; it does not reopen them.
Registered by: the 2026-12-09 canonical-gate review of the M037–M041 tree, together with the host observation recorded below.

Hard dependency: M007 (`plans/implementation/browser-artifact-availability/007-browser-version-probe-robustness.md`). Both correct `src/fetch/browser/discover.rs`, and the resolution order cannot be trusted while a transient probe failure can demote a candidate.

Why `ready`: the gaps are named, reproducible, and confined to one module; the ADR-0030 decision constrains the design to a narrow space; and the host observation below is recorded as a dated fact rather than a promise.

## Source roadmap and milestone

`plans/subsystems/browser-artifact-availability-roadmap.md` (active). This is M008.

## Long-term requirements

- `plans/000-long-term-specification.md` `6: the artifact must work on the operator's host, and the operator must be told what to do when it cannot.
- `plans/000-long-term-specification.md` `7: a capability that is unavailable says so, accurately, and actionably.
- `plans/003-planning-process.md` ``2.5, 7: retained observations are cited, including the environment facts that changed under the milestone.

## Applicable ADRs

- ADR-0014: discovery uses an already-present Chrome/Chromium; no download, install, or update; an explicitly configured invalid path fails deterministically.
- ADR-0024: the absence of a browser is a supported state with a degradation contract.
- ADR-0030 `Decision 2: the resolution order is fixed by decision — full Chrome/Chromium candidates for the headed slot, and full Chrome/Chromium *followed by* `chrome-headless-shell` for the render slot. This plan keeps that order exactly and widens only the set of places each candidate family is looked for.
- ADR-0030 `Decision 4: a host with only a headless shell still renders and refuses profiles honestly.

## Primary class

Capability, on the degradation boundary of an existing capability. The behaviour an operator already has must not change; the behaviour on the hosts that were never exercised must become defined.

## Current implementation evidence at `1fc4784`

### A1 — the host changed under the previous session, and the record must say so

On 2026-12-09 both a full Chrome and a headless shell are present on this host, where neither was present earlier in the same session. Measured:

| Executable | Path | Reported version |
|---|---|---|
| Google Chrome | `/usr/bin/google-chrome` | `Google Chrome 159.0.8154.58` |
| `chrome-headless-shell` | `/opt/chrome-headless-shell-linux64/chrome-headless-shell`, reached through the `/usr/local/bin/chrome-headless-shell` symlink | `Google Chrome for Testing 160.0.8195.19` |

`chromium-browser` and `chrome` are still absent from `PATH`. `~/.local/bin/chromium` is a symlink to a Playwright Chrome build.

The consequence for planning is the important part: **this host can no longer prove the neither-present paths.** Any claim about behaviour with no Chrome and no shell must now be established by construction — a deterministic lane, a fixture, or a documented reason — and not by observing the host. That is the gap this milestone closes.

### A2 — the fixed-path table misses the layout the official distribution installs

`headless_shell_paths` (`src/fetch/browser/discover.rs:191`) lists `/usr/bin/chrome-headless-shell`, `/usr/local/bin/chrome-headless-shell`, `/opt/homebrew/bin/chrome-headless-shell`, and `/opt/chrome-headless-shell/chrome-headless-shell`. The Chrome for Testing archive unpacks to `chrome-headless-shell-linux64/chrome-headless-shell`, so the fourth entry names a directory layout that does not exist for that distribution. On this host the binary is found anyway, because `find_in_path` (`:303`) resolves the `chrome-headless-shell` PATH name (`:16`, `:105`) through the `/usr/local/bin` symlink. A host that unpacks the official archive outside `PATH`, or that installs the shell without a `/usr/local/bin` symlink, resolves no shell at all — and the render slot falls back to full Chrome, which is the ADR-0030 order working as designed, but the operator loses the `0.35–0.42` memory posture the shell exists to provide.

`linux_candidates` (`:173`) has the same shape: it names `/usr/bin/google-chrome-stable`, `/usr/bin/google-chrome`, `/usr/bin/chromium`, `/usr/bin/chromium-browser`, and `/snap/bin/chromium`. Chrome for Testing packages install elsewhere — the archive layout observed on this host is `/opt/chrome-headless-shell-linux64/` — so the equivalent full-Chrome paths are candidates, not facts. WP2 establishes which paths to add from the distributions' own layouts and records the ones it adds.

`CHROME_PATH_NAMES` (`:10`) is `google-chrome-stable`, `google-chrome`, `chromium`, `chromium-browser`. The name `chrome` is absent even though a package commonly installs its binary under that name, and the Chrome for Testing distribution is not represented at all. Which names are worth adding is WP2's question to answer from the distributions' own layouts, not an assumption this plan records as fact.

### A3 — the family classification reads the file name, so a renamed shell is offered as a headed browser

`detect_family` (`:260`) lowercases `path.file_name()` and classifies: `is_headless_shell_name` (`:277`) requires both "headless" and "shell"; otherwise a name containing "chrome" is `Chrome` and one containing "chromium" is `Chromium`. `try_validate` (`:206`) then sets `headed_capable = family != BrowserFamily::HeadlessShell`, and `discover_headed_browser` (`:39`) offers any headed-capable candidate to the headed slot.

The classification therefore depends on the *name* the binary is reached through, not on what it is. A headless-only build reached through a `chromium`-named symlink — the shape a Playwright or package-manager install produces — is classified `Chromium`, is marked headed-capable, and is offered as the headed executable. `browser-login` and every persistent-profile launch then target a binary that cannot open a window, and the reported reason ("no headed Chrome/Chromium executable was found") is false in both directions: a headed browser was found, and it cannot run headed.

The version output cannot repair this on its own, and the plan must not assume it can: on this host the headless shell reports `Google Chrome for Testing 160.0.8195.19`, which a full Chrome for Testing build also reports. The two are not separable by product string alone.

`~/.local/bin/chromium` on this host points at a full Playwright Chrome, so the current classification is right by accident; the defect is latent, and a host with the shell installed under a `chromium`-shaped name hits it.

### A4 — the neither-present host has no executable lane

The `browser-absence` CI lane (`.github/workflows/ci.yml:43`) runs four deterministic selections: `browser_absent` library tests, `browser_absent` CLI tests, the feature-absent CLI error test, and the browser launch-failure contract test. All of them use the `mock` feature. None of them runs discovery against a host on which no browser executable exists, so no lane proves what `discovery_reason` (`:148`) reports when every candidate is absent, that the render and headed slots are distinguished from each other, or that the HTTP path still serves content in that state.

`discovery_reason` has exactly two sentences for absence: the render slot gets `"no Chrome/Chromium executable was found; install Chrome/Chromium or set [fetch.browser].executable"` and the headed slot gets `"no headed Chrome/Chromium executable was found; install Chrome/Chromium or set [fetch.browser].headed_executable"`. On a host with neither present, both slots report absence, but the operator is not told that a headless shell would have served the render slot, which is the single most useful thing to tell an operator in that state.

### A5 — on a browserless host the profile-lock contract is never reached

`src/mcp/tools/web_fetch.rs:419-435` consults the browser slot before the profile branch that begins at `:437`. A profile-scoped request on a host with no browser is therefore refused with the browser-unavailable error, and the profile lock is never consulted.

The suite `tests/web_fetch_integration.rs:4863` `web_fetch_profile_lock_contention_rejected` holds a profile lock (`:4877`) and asserts that the refusal names the contention (`:4900-4903`, "busy" or "locked"). On a host with a browser the profile branch is reached and the assertion holds. On a host with no browser the assertion sees the browser-unavailable message instead and fails. That is how this test failed in the 2026-12-09 canonical gate, where the recorded message was `expected lock contention error, got: no headed Chrome/Chromium executable was found; install Chrome/Chromium or set [fetch.browser].headed_executable` (`tests/web_fetch_integration.rs:4900`). The failure was environmental, and it disappeared once a browser was present on the host.

The behaviour is defensible — a request cannot render without a browser, whatever the state of the profile — but it is incidental, untested, and unstated. With the browser now present on this host (A1), the test no longer distinguishes the two cases, and the browserless host is exactly the environment this milestone is about. The precedence between the two reasons must be defined and asserted rather than inherited from the order of two checks.

### A6 — the explicit-path escape hatch is correct and must stay correct

`explicit_path` (`src/fetch/browser/discover.rs:62`) short-circuits auto-discovery, and `validate_explicit` (`:66`) maps an invalid configured path to `ExplicitPathInvalid`. AGENTS.md requires that an invalid explicit browser path is `ExplicitPathInvalid` and never falls back to auto-discovery. Any widening of the candidate lists must preserve that.

## Objective

1. Discovery resolves the layouts operators actually install, including a Chrome for Testing archive unpacked outside `PATH`, for both the shell and full Chrome.
2. The headed slot only ever receives a browser that can actually run headed, whatever name it is reached through.
3. The neither-present host is a defined, executable state: the render slot and the headed slot report distinct and actionable reasons, the HTTP path still serves content, and the explicit-path override still fails deterministically.
4. The resolution order, the recognised layouts, and the degradation table are written down once, in one place.
5. The precedence between the browser-availability reason and the profile-lock reason is defined and tested, so a browserless host's refusal names the cause that actually applies.

## Non-goals

- Do not change the ADR-0030 resolution order. Full Chrome/Chromium stays ahead of `chrome-headless-shell` for the render slot.
- Do not add, remove, or repurpose a configuration key. `[fetch.browser].executable` and `[fetch.browser].headed_executable` keep their meanings.
- Do not download, install, or bundle a browser.
- Do not change the launched flags, the profile handling, or the render lifecycle.
- Do not adopt Lightpanda; ADR-0030 `Decision 7 records it as a non-goal of this workstream.
- Do not change the advertised tool schema. Any `provider_status.browser_capabilities` addition is additive and moves no advertised byte.
- Do not make the shell the automatic render backend on a host that has full Chrome. The memory posture is an operator choice through configuration, exactly as ADR-0030 `Decision 3 requires.

## Options considered

- **Widen the fixed-path tables with the Chrome for Testing layouts, and widen the PATH-name list (chosen).** It is additive, it costs nothing at runtime, and it closes the gap between what the distribution installs and what discovery looks for.
- **Classify the family from the canonicalised path, keeping the name rule as the fallback (chosen).** The canonical target of a symlink carries the real binary's name, so a `chromium`-named link to `chrome-headless-shell` is classified as a shell. The original path is still what gets reported and launched. The product string stays a secondary signal only, because the shell and full Chrome share it.
- **Derive the headed capability from a launch probe (rejected).** Launching a browser to find out whether it can run headed is expensive, needs a display, and turns discovery into a side effect. It also contradicts ADR-0030 `Decision 1, which keeps a profile session on a stack that can reproduce it.
- **Add a `[fetch.browser].family` configuration key (rejected).** It moves a decision the resolver can make, and it grows the configuration surface for a case a canonicalised name already settles.
- **A deterministic neither-present lane with a hidden executable directory (chosen for A4).** The lane must be hermetic: it cannot depend on what the host happens to have installed, which is exactly the mistake this host's change would otherwise hide. A fixture directory with no browser, and a hermetic `PATH`, give the lane a host that genuinely has neither.
- **Rely on the host observation of A1 as evidence for the absent case (rejected).** The host no longer proves it. A dated observation that the host changed is evidence that the previous observation no longer holds, which is precisely why the lane is needed.

## Invariants that cannot regress

- The ADR-0030 resolution order is unchanged: full Chrome/Chromium before `chrome-headless-shell` for the render slot; full Chrome/Chromium for the headed slot.
- A host with only full Chrome behaves exactly as it does today: both slots resolve to the same binary and the launch flags are unchanged.
- A host with only a headless shell still renders, and `browser-login` and persistent-profile launches still return the named headed-unavailable reason rather than launching a binary that cannot show a window.
- An explicit invalid `[fetch.browser].executable` still returns `ExplicitPathInvalid` and never falls back to auto-discovery.
- The absence of a browser never turns into a hard failure of an HTTP fetch: the `auto` policy escalates only when rendering is warranted and warns when it cannot.
- No advertised tool schema byte moves, and no tool, argument, or alias is added.
- No browser download, install, or update.

## Expected production changes

- `src/fetch/browser/discover.rs`: the candidate tables gain the Chrome for Testing layouts and the missing PATH names; `detect_family` classifies on the canonicalised target with the current name rule as the fallback; the reason strings distinguish the render-slot absence from the headed-slot absence, and name the shell as the remedy for the render slot.
- `src/fetch/browser/types.rs`: any additive discovery state or family value the chosen design needs.
- `src/mcp/state.rs` and `src/mcp/tools/provider_status.rs`: the additive `browser_capabilities` reporting, if the reason vocabulary changes.
- `tests/browser_transport.rs`: the resolution fixtures for each layout, the renamed-shell headed-refusal test, and the neither-present lane.
- `.github/workflows/ci.yml`: a hermetic neither-present lane, if the local test selection is not already hermetic.
- `architecture/fetch.md`, `docs/features.md`, `docs/config.md`: the resolution order, the recognised layouts, and the degradation table, in one place.

## Migration and compatibility

No configuration change and no behaviour change on a host that already resolves a browser. A host whose browser was previously invisible to discovery — an official Chrome for Testing archive outside `PATH`, a shell without a `/usr/local/bin` symlink, a `chrome`-named package — now resolves it, which is the point of the milestone. A host with neither now receives a more specific reason; the reason text is a diagnostic, not a contract, but any test asserting an exact sentence is updated in the same change.

## Ordered work packages

1. **WP1 — Record the environment.** Retain, outside the repository, the executable inventory of a representative host: which candidates resolved, which did not, what each reported version said, and the date. Record the 2026-12-09 host change as a dated fact.
2. **WP2 — Widen the candidate tables.** Add the Chrome for Testing layouts for both families and the missing PATH names. Prove each addition resolves a real installation and that no existing candidate changes position in the order.
3. **WP3 — Classify on the canonicalised target.** Resolve the canonical target for classification, keep the reported path unchanged, and prove that a shell reached through a `chromium`-named symlink is refused by the headed slot with the named reason.
4. **WP4 — Sharpen the absence reasons.** Give the render slot and the headed slot distinct, actionable sentences, and name the shell as the remedy when only the shell is missing.
5. **WP5 — Build the neither-present lane.** A hermetic lane in which no browser executable is reachable: discovery reports absence for both slots, the HTTP path still returns content, an explicit invalid path still yields `ExplicitPathInvalid`, and an explicit valid path is honoured. The lane also covers the profile-lock precedence: a profile-scoped request on a browserless host refuses with the browser-unavailable reason, and the profile-lock contention contract (`tests/web_fetch_integration.rs:4863`) is asserted on a host that has a browser.
6. **WP6 — Document.** Write the resolution order, the recognised layouts, and the degradation table in one place, and make the operator documentation agree.
7. **WP7 — Verification and record.** Run the focused suites, the lane, and the canonical gate; write the closure record and update the registry and roadmap.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test browser_transport
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --lib browser_absent
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --bin eggsearch browser_absent
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --lib browser_launch_failure_is_named_and_does_not_repeat_http
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Lane verification: the neither-present lane must run hermetically, with a hermetic `PATH` and no browser reachable, and must pass on a host that has both Chrome and a shell installed. A lane that only passes on a browserless host does not prove the contract.

## Static guards and docs to update

- `tests/browser_transport.rs` owns the discovery, family, and slot tests.
- `tests/static_guards.rs` owns the repository-wide guard inventory; add a guard that the ADR-0030 order is still full Chrome before the shell for the render slot, so a future candidate-list edit cannot silently invert it.
- `architecture/fetch.md` owns the browser discovery and lifecycle description.
- `docs/features.md` and `docs/config.md` own the operator-facing discovery order and degradation table.

## Acceptance criteria

1. A Chrome for Testing archive unpacked outside `PATH` is resolved for both the shell and full Chrome, and the resolution order is unchanged.
2. A headless shell reached through any name — including a `chromium`-named symlink — is never offered to the headed slot, and the refusal carries the named reason. A test proves it.
3. A full Chrome reached through any name is still offered to the headed slot, and a host with only full Chrome still resolves both slots to the same binary.
4. In the hermetic neither-present lane: the render slot and the headed slot report distinct and actionable reasons, the HTTP path returns content, `auto` does not escalate, an explicit invalid path yields `ExplicitPathInvalid` without falling back, and an explicit valid path is honoured.
5. The lane passes on a host that has both Chrome and a shell installed, which is the configuration this host is now in.
6. The resolution order, the recognised layouts, and the degradation table are documented in one place, and a guard pins the order.
7. The precedence between the browser-availability reason and the profile-lock reason is defined, documented, and asserted in both environments: a browserless host refuses with the browser reason, and a host with a browser refuses a locked profile with the contention reason.
8. No advertised tool schema byte moves, and no tool, argument, alias, or configuration key is added.
9. `make check` exits 0, and the closure record, registry row, and roadmap row read `closed`.

## Stop conditions

- If the resolution order cannot be widened without changing ADR-0030 `Decision 2, stop and record the conflict. The order is an accepted decision and a change to it needs its own decision, not a plan edit.
- If the canonicalised classification cannot be established without launching the browser, stop. Discovery must stay side-effect free.
- If the neither-present lane cannot be made hermetic on a hosted runner, stop and record the finding rather than shipping a lane that depends on the runner's browser inventory.
- Do not weaken the headed-slot guarantee to accommodate a shell. A shell that cannot run headed stays out of the headed slot.
- Do not claim the absent-host behaviour from the 2026-12-09 host observation. The host now has both browsers; only the lane proves the absent case.

## Required closure evidence

- The WP1 environment inventory, dated, with the candidate list and the resolved paths, retained under `~/eggsearch-evidence/2026-12-09/m008/`.
- The WP5 lane transcript, taken on a host that has both Chrome and a shell installed.
- The WP2 and WP3 test transcripts showing each new layout resolving and the renamed shell being refused.
- The focused suite results and the `make check` log with `GATE_EXIT: 0`, retained in the same directory.
- `plans/closure/browser-artifact-availability/008-status.md`, plus the registry and roadmap updates.
