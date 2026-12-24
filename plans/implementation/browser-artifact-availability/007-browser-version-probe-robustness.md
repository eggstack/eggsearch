# M007 — A Browser Version Probe Failure Is Indistinguishable From an Absent Browser, So a Loaded Host Discovers Chrome as Missing

Status: closed
Date: 2026-12-09
Owner: browser discovery in `src/fetch/browser/discover.rs`, and the bounded process runner it depends on
Subsystem: browser artifact availability and render bounds
Planning baseline: `1fc478462523793d57a926155d0b7861069eb64f` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-125-g1fc4784`), clean working tree
Predecessor (closed, not reopened): M006 (absent-browser degradation contract) and ADR-0024 (browser-enabled wheels and absent-browser degradation). This plan corrects a discovery defect those did not cover; it does not reopen them.
Registered by: the 2026-12-09 canonical-gate review of the M037–M041 tree. Evidence: the retained gate log `~/eggsearch-evidence/2026-12-09/gate/make-check-committed-attempt1-flaky-browser-probe.log` and the retained excerpt `~/eggsearch-evidence/2026-12-09/corrective-plans/gate-failure-excerpts.txt`.

Why `ready`: the defect is a false negative with two identified causes, both inside a bounded, owned surface, and the reproduction harness is already written and retained. No product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/browser-artifact-availability-roadmap.md` (active). This is M007, the first of two browser milestones registered on 2026-12-09. M008 (`plans/implementation/browser-artifact-availability/008-browser-resolution-coverage-and-absent-environment-degradation.md`) is the resolution and degradation corrective and depends on this one.

## Long-term requirements

- `plans/000-long-term-specification.md` `6: the installed artifact's behaviour on an operator's host must be predictable, and a capability must not report itself unavailable for a reason that is not the capability's.
- `plans/002-long-term-roadmap.md`: rendering is escalation from a hot HTTP path; discovery is on the path of every render.
- `plans/003-planning-process.md` ``2.5, 7: retained observations are cited; corrective work is a new plan.

## Applicable ADRs

- ADR-0014 (Browser Artifact Availability and Render Bounds): discovery uses an already-present Chrome/Chromium, and an explicitly configured invalid path fails deterministically. Nothing here changes that.
- ADR-0024 (Browser-Enabled Wheels and Absent-Browser Degradation): the absence of a browser is a supported state. This plan makes sure that state is entered only when the browser is actually absent.
- ADR-0030 (Browser Rendering Backend Selection and Resource Posture): the two-slot model and its resolution order are unchanged by this plan.

## Primary class

Correctness. The defect makes an installed browser report as absent, which is a capability-availability error at the seam the product promises to report accurately.

## Current implementation evidence at `1fc4784`

### A1 — a failed probe and a missing browser produce the same answer

`src/fetch/browser/discover.rs:206` `try_validate` checks that the path exists, is a file, and is executable, and then calls `run_version` (`:209`). When `run_version` returns `None`, `try_validate` returns `CandidateValidation::Invalid` — the same value it returns for a path that is not a browser at all. `discover_candidates` (`:109`) then skips that candidate and continues to the next one, so a probe failure is indistinguishable from a candidate that is simply not there.

`run_version` (`:283`) returns `None` for four distinct reasons: the command did not exit successfully (`:288`), the probe timed out (`:289`), or stdout or stderr was truncated at the 8 KiB and 1 KiB caps (`:290-291`). The call is bounded at `VERSION_PROBE_TIMEOUT = 5 s` (`:281`).

`discovery_reason` (`:148`) then reports the render slot as `"no Chrome/Chromium executable was found; install Chrome/Chromium or set [fetch.browser].executable"` and the headed slot as `"no headed Chrome/Chromium executable was found…"`. When the true cause is a transient probe failure, that reason is false: the operator is told to install a browser they already have.

### A2 — the probe's spawn path can fail under memory pressure

`run_version` (`:287`) runs the probe through `crate::process::run_bounded_command` (`src/process.rs:12`). That runner installs `configure_new_session` (`src/process.rs:276`), whose `pre_exec` closure calls `libc::setsid` (`:282-283`). A `pre_exec` closure disables the standard library's `posix_spawn` fast path, so every probe is a `fork()` plus `exec()` of the full parent address space. When the fork cannot allocate, the spawn fails and `run_bounded_command_impl` reports `CommandTermination::SpawnFailed` (`src/process.rs:164`, variant at `:106`); `run_version` sees a non-success status and returns `None`, which A1 turns into "not a browser".

The session and process-group semantics exist for a reason — a browser launch must be killable as a group on timeout, and `src/mcp/tools/web_fetch.rs` relies on that. A `--version` probe has no child process tree, no profile, and no page; it does not need a new session.

### A3 — the false negative is measured

Under 11 GB of allocated memory pressure on the same host, the `browser_transport` suite took 13–16 s against 0.55 s idle, and the headed-slot discovery test failed 1 of 10 runs; it failed 0 of 10 runs when the host was idle, and 8 of 8 runs when the test was run in isolation.

The retained gate log records the shape of the failure. `make-check-committed-attempt1-flaky-browser-probe.log` fails `headed_slot_falls_back_through_a_headed_capable_render_executable` with `left: "/home/sugarwookie/.local/bin/chromium"` and `right: "/tmp/.tmpGBJH8G/google-chrome"` — the fake browser the test wrote into its own temporary directory was not probed successfully, so discovery fell through to a browser on the host. A separate run failed `slots_carry_a_distinct_render_and_headed_executable` with `left: None` against `right: Some("…/chrome-headless-shell")`. Both failures point the same way: the probe of a known-good executable did not succeed, and the candidate was silently skipped.

### A4 — the same shape affects the render slot

`discover_render_browser` (`:32`) walks `render_candidates` (`:84`) through `discover_candidates` (`:109`). A candidate whose probe transiently fails is skipped exactly like a candidate that does not exist. If every candidate's probe fails transiently, the render slot reports `NotFound` and every render request is refused with the "install Chrome/Chromium" reason. On a host where the first candidate is the only installed browser, one unlucky probe demotes the whole host.

## Objective

1. A version probe that cannot turn an installed browser into "not found" because of a transient spawn or scheduling failure.
2. When the probe genuinely cannot run, a distinct, named outcome that is reported as such — never as "no browser is installed".
3. The browser launch path keeps its session and process-group semantics unchanged.

## Non-goals

- Do not change the candidate order, the candidate lists, or the slot model. Those belong to M008.
- Do not change how the browser is launched, its flags, its profile handling, or its timeouts.
- Do not add, remove, or repurpose a configuration key.
- Do not download, install, or bundle a browser.
- Do not change any advertised tool schema. If a new discovery state is added, it is additive on `provider_status.browser_capabilities` and its reason string, and it moves no advertised byte.
- Do not weaken the process bounds: every probe stays capped in time and in output size.

## Options considered

- **Run the version probe without a new session (chosen).** The probe needs no process group, so it should not pay for one. A bounded runner variant that does not install `configure_new_session` keeps the std `posix_spawn` fast path, removes the `fork()` of the parent address space, and keeps the timeout and output caps. The browser launch keeps the session runner unchanged.
- **Distinguish "the probe failed" from "this is not a browser" (chosen).** A spawn failure, a timeout, and a truncated output become their own discovery state with their own reason, so `provider_status.browser_capabilities.reason` names the real cause and the caller is not told to install a browser it already has.
- **Retry the probe once on a spawn failure (accepted only as a supplement).** A single bounded retry covers a transient fork failure, but it must not become an unbounded wait and must not mask a real absence. It is a complement to the primary fix, not a substitute for it.
- **Probe every candidate twice (rejected).** Doubling the cost of every discovery call to cover a race that the primary fix removes is the wrong trade.
- **Treat a probe failure as "browser present, version unknown" (rejected).** That would advertise a browser whose identity is unverified, and the headed slot's guarantee depends on knowing which binary it is. M008 owns the identity rules; this plan must not guess.

## Invariants that cannot regress

- The version probe stays bounded: at most `VERSION_PROBE_TIMEOUT` of wall clock and the existing 8 KiB stdout and 1 KiB stderr caps.
- The browser launch path keeps `configure_new_session`, its process-group kill, and its timeout behaviour unchanged.
- An explicit `[fetch.browser].executable` that is invalid still returns `ExplicitPathInvalid` and never falls back to auto-discovery.
- `NotFound` continues to mean "no candidate resolved", and it continues to name the configuration key that would fix it.
- No advertised tool schema byte moves.

## Expected production changes

- `src/process.rs`: a bounded runner variant that does not create a session, alongside the existing session-preserving runner. Both keep the timeout, the output caps, and the process-group kill semantics appropriate to their use.
- `src/fetch/browser/discover.rs`: `run_version` distinguishes a spawn failure, a timeout, and a truncated output; `try_validate` no longer collapses them into "invalid"; `discover_candidates` no longer silently skips a candidate whose probe failed for a reason other than "not a browser".
- `src/fetch/browser/types.rs` and `src/mcp/state.rs`: the additive discovery state and its reason string, if the chosen design needs one.
- `src/mcp/tools/provider_status.rs`: the additive reason surfaced through `browser_capabilities`.
- `tests/browser_transport.rs`: the focused tests for the new outcomes and the mutation that proves the old collapse is gone.

## Migration and compatibility

No configuration, schema, or response-shape change for any caller that sees a healthy host. The only visible change is that a host whose probe failed now reports a probe failure instead of an absent browser, and a healthy host stops being reported as absent under load. `provider_status.browser_capabilities.reason` gains one more possible sentence; any test asserting an exact reason set is updated in the same change.

## Ordered work packages

1. **WP1 — Reproduce and retain.** Re-take the failure under the retained pressure harness (`11 GB allocated, `CARGO_BUILD_JOBS=1`) and record the failing rate of the discovery tests, the suite wall clock, and the child-spawn error. Retain the transcript outside the repository.
2. **WP2 — Add the probe-failure outcome.** Give the probe's failure modes their own discovery state and reason, and stop collapsing them into `Invalid`. Record the new `provider_status.browser_capabilities.reason` sentences.
3. **WP3 — Make the probe fork-free.** Add the bounded no-session runner and use it for the version probe and the `which` lookup, leaving the browser launch on the session runner. Measure the probe's latency before and after.
4. **WP4 — Verify under pressure.** Re-run the harness. The discovery tests must fail 0 of 10 under the same pressure where they failed 1 of 10 before, and the suite wall clock must return near its idle value.
5. **WP5 — Focused suites and gate.** Run the browser suites, the `browser-absence` lane's test selection, and the canonical gate.
6. **WP6 — Closure.** Write the closure record and update the registry, the roadmap, and the closure index.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test browser_transport
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --lib browser_absent
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --bin eggsearch browser_absent
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --no-default-features --bin eggsearch browser_not_compiled_cli_request_has_stable_code
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --lib browser_launch_failure_is_named_and_does_not_repeat_http
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Under-pressure re-verification: run the retained harness (`11 GB allocated) and repeat the discovery tests ten times. The retained before-transcript from WP1 is the comparison.

## Static guards and docs to update

- `tests/browser_transport.rs` owns the discovery and slot tests.
- `tests/static_guards.rs` owns the repository-wide guard inventory; add a guard that the session-preserving runner stays attached to the browser launch and is not reused for short probes by accident.
- `architecture/fetch.md` owns the browser lifecycle and discovery description.
- `docs/features.md` and `docs/config.md` own the operator-facing discovery and degradation tables, updated by M008 if the wording changes there.

## Acceptance criteria

1. Under the retained pressure harness, the browser discovery tests fail 0 of 10 runs, where the same harness produced 1 of 10 before, and the suite's wall clock returns to its idle order of magnitude.
2. A probe that cannot spawn produces a distinct, named outcome, and `provider_status.browser_capabilities.reason` names the probe failure rather than an absent browser. A test asserts the distinction.
3. The version probe does not create a new session or process group; the browser launch still does. A test asserts the two paths use different runners, and the browser launch's process-group kill is still covered.
4. The probe stays bounded by `VERSION_PROBE_TIMEOUT` and the existing output caps, and the bound is unchanged.
5. `NotFound` still means "no candidate resolved" and still names the configuration key; `ExplicitPathInvalid` still fails deterministically.
6. The `browser-absence` CI lane's four test selections stay green, and no advertised tool schema byte moves.
7. `make check` exits 0, and the closure record, registry row, and roadmap row read `closed`.

## Stop conditions

- If the no-session runner cannot keep the timeout and the output caps, stop and record it. The bounds are not negotiable; a probe without a bound is a hang.
- If the no-session runner would weaken the browser launch's process-group kill, stop. The launch keeps `configure_new_session`.
- If distinguishing the probe failure requires changing an advertised schema, an error code, or a tool inventory, stop and record the requirement rather than shipping the change.
- Do not lower the pressure-harness threshold to make the suite pass. The harness is the reproduction, and it stays as it is.
- Do not claim the load-induced failure is fixed on the strength of an idle run. The measurement must be taken under the same pressure that produced the failure.

## Required closure evidence

- The WP1 before-transcript and the WP4 after-transcript: the harness parameters, the failing rate, and the suite wall clock, retained under `~/eggsearch-evidence/2026-12-09/m007/`.
- The focused suite results and the `make check` log with `GATE_EXIT: 0`, retained in the same directory.
- The before/after probe latency measurement.
- `plans/closure/browser-artifact-availability/007-status.md`, plus the registry and roadmap updates.
