# M007 Browser Version-Probe Robustness — Closure Evidence

Status: closed

Source plan: `plans/implementation/browser-artifact-availability/007-browser-version-probe-robustness.md`

Roadmap: `plans/subsystems/browser-artifact-availability-roadmap.md` §M007

Implementation candidate: no commit has been created for this milestone yet. The candidate is the uncommitted working tree over baseline `1fc478462523793d57a926155d0b7861069eb64f` (`eggsearch 0.4.5`, `v0.4.5-125-g1fc4784`) on `release/v0.4.5`, which carries M007 together with M008, M042, M012 (knowledge-delta), and M012 (repository-hardening).

Decision authority: ADR-0014 (an already-present browser, and a deterministic refusal for an invalid explicit path) and ADR-0024 (the absence of a browser is a supported state) are unchanged. ADR-0030 (the two-slot model and its resolution order) is unchanged. No new ADR, tool, argument, schema property, configuration key, provider id, or dependency.

## Defect

A failed version probe was indistinguishable from an absent browser.

`try_validate` checked that the candidate exists, is a file, and is executable, and then ran `run_version`.
`run_version` returned `None` for four different reasons: the command did not exit successfully, the probe
timed out, stdout was truncated at the 8 KiB cap, or stderr was truncated at the 1 KiB cap. `None`
became `CandidateValidation::Invalid` — the same value as a path that is not a browser at all — and
`discover_candidates` silently skipped the candidate. The render slot then reported `NotFound` and
told the operator to install Chrome/Chromium, on a host that had Chrome installed.

## Root causes

1. **The collapse.** A probe failure and an absent candidate produced the same value, and the
   candidate was skipped without a word.
2. **The spawn path.** The probe ran through the bounded runner that installs `pre_exec`/`setsid`,
   which disables the standard library's `posix_spawn` fast path and forces a `fork()` of the parent
   address space. A `--version` probe has no child process tree, no profile, and no page; it does not
   need a new session.
3. **A spawn can fail transiently under memory pressure, with or without a session.** Measured on
   this host under 11 GiB of allocated pressure: with the no-session runner in place and the probe
   failure named, the browser transport suite still failed 3 of 10 runs, because the spawn itself
   failed. The plan recorded cause 2 as the whole cause; it was not. The remaining cause is the
   host's transient inability to start a process at all, and it needs its own remedy.

Cause 3 is a deviation from the plan's diagnosis, and it is disclosed here rather than folded into
the plan's story.

## Change

1. `src/process.rs`: `run_bounded_command_without_session` runs a bounded command without creating a
   session or a process group, alongside the existing session-preserving `run_bounded_command`.
   Both keep the timeout, the stdout and stderr caps, and the process-group kill appropriate to
   their use; the browser launch keeps `configure_new_session`. `BoundedCommandResult` now carries
   `spawn_error: Option<String>`, so a failed spawn can be named instead of being discarded.
2. `src/fetch/browser/discover.rs`: the probe returns `VersionProbe::Version` or
   `VersionProbe::Failed(reason)`, and the reasons are distinct: spawn failure, timeout, capture-cap
   breach, non-zero exit, empty output. The spawn failure carries the operating-system error text.
3. The probe retries a failed spawn up to `VERSION_PROBE_SPAWN_ATTEMPTS` (3) times with
   `VERSION_PROBE_SPAWN_RETRY_DELAY` (75 ms) between attempts. The added latency is bounded by two
   delays; the per-attempt bound stays `VERSION_PROBE_TIMEOUT` (5 s).
4. `try_validate` no longer collapses a probe failure into `Invalid`; it returns
   `CandidateValidation::ProbeFailed`. `discover_candidates` records the first probe failure and
   returns `BrowserDiscoveryState::ProbeFailed` rather than `NotFound`, and
   `validate_explicit` maps the explicit path through the same state.
5. `src/fetch/browser/types.rs`: `BrowserDiscoveryState::ProbeFailed { path, reason }` is the new
   additive state. `discovery_reason` names the probe failure, and the reason reaches
   `provider_status.browser_capabilities.reason` and the `web_fetch` browser-unavailable error
   through the existing reason plumbing.

The browser launch is unchanged: it still runs on the session-preserving runner with its
process-group kill.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | Under the retained pressure harness, the browser discovery tests fail 0 of 10 runs, where the same harness produced 1 of 10 before, and the suite's wall clock returns to its idle order of magnitude | 10 of 10 runs pass under 11 GiB of allocated pressure; the suite's in-binary time is 0.36-1.21 s against an idle 0.38 s. The before-transcript for the intermediate tree (3 of 10 failing) and the after-transcript are both retained under `~/eggsearch-evidence/2026-12-09/m007/`. |
| 2 | A probe that cannot spawn produces a distinct, named outcome, and the reason names the probe failure rather than an absent browser. A test asserts the distinction | Met by `fn a_probe_that_cannot_start_the_executable_is_named_and_retried` in `src/fetch/browser/discover.rs`; and `fn a_probe_failure_is_never_reported_as_an_absent_browser` in the same file. |
| 3 | The version probe does not create a new session or process group; the browser launch still does | Met by `fn the_browser_version_probe_is_fork_free_and_bounded` in `tests/static_guards.rs`. The guard requires both runners in `src/process.rs`, requires `configure_new_session` to remain, and requires the discovery module to use the no-session runner and not the session-preserving one. |
| 4 | The probe stays bounded by `VERSION_PROBE_TIMEOUT` and the existing output caps | The same guard pins `VERSION_PROBE_TIMEOUT` (5 s), the 8 KiB stdout cap, the 1 KiB stderr cap, the 3 spawn attempts, and the 75 ms retry delay. The retry adds at most 150 ms of latency and does not multiply the timeout bound. |
| 5 | `NotFound` still means "no candidate resolved" and still names the configuration key; `ExplicitPathInvalid` still fails deterministically | `NotFound` is still returned only when no candidate resolved and no probe failed; the reason text still names `[fetch.browser].executable`. `ExplicitPathInvalid` is unchanged and the existing tests `fn explicit_invalid_paths_never_fall_back_in_either_slot` and `fn discovery_invalid_explicit_path_returns_explicit_path_invalid` still pass in `tests/browser_transport.rs`. |
| 6 | The `browser-absence` CI lane's test selections stay green, and no advertised tool schema byte moves | The lane's five selections, including the new hermetic discovery lane, pass locally; the advertised surface is byte-identical (see the M042 record). |
| 7 | The canonical gate exits 0 and the record, registry row, and roadmap row read `closed` | The gate log cited below; the statuses are flipped in this commit. |

## Pressure-harness evidence

Host: 16 cores, 15 GB of RAM, Linux 6.8.0-149-generic. Harness: 44 chunks of 256 MiB allocated and
touched (11 GiB), `CARGO_BUILD_JOBS=1`, suite run ten times.

| Tree | Failing runs | Suite in-binary time |
|---|---|---|
| Baseline `1fc4784`, as measured by the plan's review | 1 of 10 | 13-16 s (the probe timed out) |
| This milestone without the bounded spawn retry | 3 of 10 | 0.35-5.41 s |
| This milestone as delivered | 0 of 10 | 0.36-1.21 s |
| Idle, no pressure | 0 of 10 | 0.38 s |

Retained transcripts:

- `~/eggsearch-evidence/2026-12-09/m007/browser_transport-pressure-before-spawn-retry.txt` — the
  3 of 10 failing runs, with the failing test names and the assertion values.
- `~/eggsearch-evidence/2026-12-09/m007/browser_transport-pressure-10x.txt` — the delivered tree,
  10 of 10 passing.
- `~/eggsearch-evidence/2026-12-09/m007/idle-baselines.txt` — the idle baselines.

The failing runs before the retry were the probe's spawn failing under pressure: the failing tests
were `slots_carry_a_distinct_render_and_headed_executable` and
`headed_slot_rejects_a_headless_shell_explicit_executable`, both of which probe a temporary fake
browser executable. An instrumented run confirmed the state directly:
`ProbeFailed { path: "…/chrome-headless-shell", reason: "the version probe could not start the browser executable" }`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib browser::discover` | 18 passed, 0 failed |
| `cargo test --locked --all-features --test browser_transport` | 82 passed, 0 failed |
| `cargo test --locked --features mock --lib browser_availability` | 4 passed, 0 failed |
| `cargo test --locked --features mock --lib fetch::browser::discover::tests` | the CI lane's hermetic discovery selection, 18 passed, 0 failed |
| `cargo test --locked --all-features --test static_guards` | 81 passed, 0 failed |
| `python3 packaging/check-planning-consistency.py` | planning-consistency: ok |
| `./packaging/check-repo-hygiene.sh` | repo-hygiene: ok |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | GATE_EXIT: 0 |
The canonical gate log for the implementation candidate is `~/eggsearch-evidence/2026-12-09/gate/make-check-corrective-implementation.log`; the gate re-run on the closing tree is retained at `~/eggsearch-evidence/2026-12-09/gate/make-check-corrective-closure.log`.


## Migration, security, and documentation

- Migration: none. No configuration key, schema property, response field, or error code changes. A
  host whose probe failed now reports a probe failure instead of an absent browser; a healthy host
  stops being reported as absent under load.
- Security: no change to the trust model, the sanitization tiers, or the outbound-request policy.
  The probe runs the operator's own configured executable with `--version`, as before; the runner
  change removes a process-group creation, it does not add a capability. The probe remains bounded,
  and the caps and the timeout are unchanged.
- Documentation: `architecture/fetch.md` gained the "Version probe and browser family" section, which
  records the no-session runner, the retry bound, the distinct failure reasons, and the canonicalised
  family classification. `docs/config.md` and `docs/features.md` state the retry and the named
  probe-failure outcome for operators.

## Known limitations

- The retry is a fixed three attempts with a fixed 75 ms delay. It absorbs the transient spawn
  failure measured under memory pressure; it does not absorb a host that cannot start processes at
  all, which still surfaces as a named probe failure.
- The probe's total wall clock is `VERSION_PROBE_TIMEOUT` plus up to two retry delays. The
  per-attempt bound is unchanged; the total is 150 ms larger than before.
- The failure mode under pressure is now a named error rather than a wrong answer, but it is still an
  error: on a host that cannot start a process, no browser is discovered.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the retry delay is a fixed constant rather than a backoff. The measurement supports three
  attempts; a longer backoff was not measured and is not claimed.

## Recommendation

Close M007. The probe failure is now its own named outcome, the probe no longer creates a session or
a process group, the browser launch keeps its group kill, and the retained pressure harness passes
10 of 10 runs where the intermediate tree failed 3 of 10. The plan's diagnosis was incomplete: the
session runner was not the only cause, and the bounded retry is the part that closes the
measurement. The deviation is recorded here.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib browser::discover
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test browser_transport
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --lib browser_availability
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```
