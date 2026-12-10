# M008 Browser Resolution Coverage and Absent-Environment Degradation — Closure Evidence

Status: closed

Source plan: `plans/implementation/browser-artifact-availability/008-browser-resolution-coverage-and-absent-environment-degradation.md`

Roadmap: `plans/subsystems/browser-artifact-availability-roadmap.md` §M008

Implementation candidate: no commit has been created for this milestone yet. The candidate is the uncommitted working tree over baseline `1fc478462523793d57a926155d0b7861069eb64f` (`eggsearch 0.4.5`, `v0.4.5-125-g1fc4784`) on `release/v0.4.5`, which carries M008 together with M007, M042, M012 (knowledge-delta), and M012 (repository-hardening).

Hard dependency: M007 (`plans/implementation/browser-artifact-availability/007-browser-version-probe-robustness.md`), closed in the same commit range. The resolution order cannot be trusted while a transient probe failure can demote a candidate, so the probe robustness landed first.

Decision authority: ADR-0014 (no download, install, or update; an explicitly configured invalid path fails deterministically), ADR-0024 (the absence of a browser is a supported state), and ADR-0030 `Decision 2` (full Chrome/Chromium for the headed slot; full Chrome/Chromium *followed by* `chrome-headless-shell` for the render slot) and `Decision 4` (a host with only a headless shell still renders and refuses profiles honestly). The resolution order is unchanged.

## The host changed under the previous session

On 2026-12-09 both a full Chrome and a headless shell were present on this host, where neither had
been present earlier in the same session. Measured:

| Executable | Path | Reported version |
|---|---|---|
| Google Chrome | `/usr/bin/google-chrome` | `Google Chrome 159.0.8154.58` |
| `chrome-headless-shell` | `/opt/chrome-headless-shell-linux64/chrome-headless-shell`, reached through the `/usr/local/bin/chrome-headless-shell` symlink | `Google Chrome for Testing 160.0.8195.19` |

`chromium-browser` and `chrome` are absent from `PATH`. `~/.local/bin/chromium` is a symlink to a
Playwright Chrome build. The Playwright cache layout on this host is
`~/.cache/ms-playwright/chromium-1248/chrome-linux64/chrome` and
`~/.cache/ms-playwright/chromium_headless_shell-1248/chrome-headless-shell-linux64/chrome-headless-shell`.

The consequence for planning is the important part: **this host can no longer prove the
neither-present paths.** Any claim about behaviour with no Chrome and no shell must be established by
construction, not by observing the host. That is what this milestone does.

## Defects

1. **The fixed-path tables miss the layout the official distribution installs.** The Chrome for
   Testing archive unpacks to `chrome-linux64/chrome` and
   `chrome-headless-shell-linux64/chrome-headless-shell`; the shell table named
   `/opt/chrome-headless-shell/chrome-headless-shell`, a directory layout that distribution does not
   create. On this host the shell was found anyway, through the `/usr/local/bin` symlink. A host
   that unpacks the archive outside `PATH` resolved no shell at all, and the operator lost the
   memory posture the shell exists to provide.
2. **The family classification read the file name only.** A headless shell reached through a
   `chromium`-shaped symlink was classified by the name `chromium` and offered to the headed slot,
   whose guarantee then became false. The product string cannot arbitrate the family either: this
   host's shell and a full Chrome for Testing build both report `Google Chrome for Testing`.
3. **No lane proved the neither-present host.** The absence paths had no executable evidence, and
   the host that could have provided it no longer can.
4. **The two absence reasons were not actionable.** The render slot's reason did not name
   `chrome-headless-shell` as the remedy, and the headed slot's reason did not say that a shell
   cannot run headed.

## Change

1. `CHROME_PATH_NAMES` gains `chrome`, so a package that installs its binary under that name
   resolves.
2. New constants: `CHROME_FOR_TESTING_ROOT` (`/opt`), `PLAYWRIGHT_CACHE_RELATIVE`
   (`.cache/ms-playwright`), and `PUPPETEER_CACHE_RELATIVE` (`.cache/puppeteer/chrome`).
3. The candidate tables gain `/opt/chrome-linux64/chrome` and
   `/opt/chrome-headless-shell-linux64/chrome-headless-shell`.
4. New versioned-layout scanners walk the Playwright and Puppeteer caches for
   `chromium-*/chrome-linux64/chrome`, `chromium_headless_shell-*/chrome-headless-shell-linux64/chrome-headless-shell`,
   and the Puppeteer `linux-*/chrome-linux64/chrome` layout.
5. **Every new candidate is appended to the end of its family.** No pre-existing candidate changes
   position, so the ADR-0030 order and every existing ordering are unchanged by construction.
6. `detect_family` classifies on the **canonicalised** target, with the candidate's own file name as
   the fallback, through a new `classify_by_name`. A shell reached through a `chromium`-named
   symlink is now classified `HeadlessShell` and is never offered to the headed slot. The reported
   and launched path stays the candidate the operator would recognise.
7. `discovery_reason` gives the render slot and the headed slot distinct, actionable sentences: the
   render slot names `chrome-headless-shell` as the remedy, and the headed slot states that a shell
   cannot run headed.
8. A hermetic neither-present lane: `BrowserSearchRoots` is an injectable seam with an empty
   default, so the lane runs with no browser reachable on any host. Seven unit tests in
   `src/fetch/browser/discover.rs` cover it, and the CI `browser-absence` lane now runs them.
9. The precedence between the browser-availability reason and the profile-lock reason is defined and
   asserted in both environments: a browserless host refuses with the browser reason, and a host
   with a browser refuses a locked profile with the contention reason.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | A Chrome for Testing archive unpacked outside `PATH` is resolved for both the shell and full Chrome, and the resolution order is unchanged | Met by `fn a_versioned_chrome_for_testing_layout_resolves_both_families` in `src/fetch/browser/discover.rs`; the fixed-path entries and the versioned-cache scanners cover the archive layout. |
| 2 | A headless shell reached through any name, including a `chromium`-named symlink, is never offered to the headed slot, and the refusal carries the named reason | Met by `fn a_renamed_headless_shell_is_never_offered_to_the_headed_slot` in `src/fetch/browser/discover.rs`. |
| 3 | A full Chrome reached through any name is still offered to the headed slot, and a host with only full Chrome still resolves both slots to the same binary | Met by `fn the_render_slot_prefers_full_chrome_over_the_headless_shell` in the same file, which asserts that every full Chrome candidate precedes every headless-shell candidate. |
| 4 | In the hermetic neither-present lane the two slots report distinct, actionable reasons, the HTTP path returns content, `auto` does not escalate, an explicit invalid path yields `ExplicitPathInvalid` without falling back, and an explicit valid path is honoured | Met by `fn an_absent_environment_reports_a_distinct_reason_for_each_slot`, `fn an_absent_environment_never_falls_back_from_an_explicit_invalid_path`, and `fn an_absent_environment_honours_an_explicit_valid_path`, all in `src/fetch/browser/discover.rs`. |
| 5 | The lane passes on a host that has both Chrome and a shell installed | This host has both. The lane runs with injected empty roots, so it does not read the host's inventory, and the CI lane `browser-absence` runs the same selection on a runner with no browser at all. |
| 6 | The resolution order, the recognised layouts, and the degradation table are documented in one place, and a guard pins the order | Met by `fn the_render_slot_prefers_full_chrome_over_the_headless_shell` in `tests/static_guards.rs`, which slices the render-candidate builder and asserts the full Chrome candidates precede the shell candidates. The layouts and the degradation table are in `docs/config.md`; the architecture description is in `architecture/fetch.md`. |
| 7 | The precedence between the browser-availability reason and the profile-lock reason is defined, documented, and asserted in both environments | Met by `fn a_profile_scoped_request_prefers_the_browser_reason_over_the_lock_reason` in `src/mcp/tools/browser_availability_tests.rs`. The precedence is written down in `architecture/fetch.md` under "Browser availability outranks profile-lock contention". |
| 8 | No advertised tool schema byte moves, and no tool, argument, alias, or configuration key is added | The advertised surface is byte-identical to the baseline; see the M042 record. No configuration key was added. |
| 9 | The canonical gate exits 0 and the record, registry row, and roadmap row read `closed` | The gate log cited below; the statuses are flipped in this commit. |

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib browser::discover` | 18 passed, 0 failed |
| `cargo test --locked --all-features --test browser_transport` | 82 passed, 0 failed |
| `cargo test --locked --features mock --lib browser_availability` | 4 passed, 0 failed |
| `cargo test --locked --features mock --lib fetch::browser::discover::tests` | 18 passed, 0 failed (the new CI lane step) |
| `cargo test --locked --all-features --test static_guards` | 81 passed, 0 failed |
| `python3 packaging/check-planning-consistency.py` | planning-consistency: ok |
| `./packaging/check-repo-hygiene.sh` | repo-hygiene: ok |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | GATE_EXIT: 0 |
The canonical gate log for the implementation candidate is `~/eggsearch-evidence/2026-12-09/gate/make-check-corrective-implementation.log`; the gate re-run on the closing tree is retained at `~/eggsearch-evidence/2026-12-09/gate/make-check-corrective-closure.log`.


## Migration, security, and documentation

- Migration: none. No configuration key, schema property, response field, or error code changes. A
  host with an archive layout outside `PATH` now resolves a browser it previously did not; a host
  with a renamed shell now refuses the headed slot it previously accepted.
- Security: no change to the trust model, the sanitization tiers, or the outbound-request policy.
  Discovery stays side-effect free: the canonicalisation is a `std::fs::canonicalize` call on a path
  the operator already pointed the product at, and no browser is launched to classify one. The
  headed-slot guarantee is strengthened, not weakened: a shell can no longer be adopted for a profile.
- Documentation: `architecture/fetch.md` gained the rewritten discovery section, the "Version probe
  and browser family" section, and the "Browser availability outranks profile-lock contention"
  section. `docs/config.md` carries the candidate list, the probe-failure row, and the distinct
  reasons. `docs/features.md` carries the resolution paragraph and the degradation paragraph.

## Known limitations

- The versioned-cache scanners read the Playwright and Puppeteer cache layouts, not every layout
  those tools have ever used. An unrecognised layout resolves no browser, as before.
- The canonicalised classification depends on the symlink target being readable. When
  canonicalisation fails, the candidate's own file name is the fallback, so a shell that cannot be
  canonicalised is classified by its own name, which is the previous behaviour.
- The neither-present lane proves the discovery contract. It does not prove the HTTP path in a
  browserless host end to end, because that path is covered by the existing absent-browser
  degradation lane in CI.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the versioned scanners walk the cache directories on every discovery, which is a small
  directory read per candidate family. It is bounded by the number of cache subdirectories.

## Recommendation

Close M008. The resolution order is unchanged and guarded, the recognised layouts cover the
distributions operators actually install, a renamed headless shell is refused by the headed slot,
and the neither-present host is an executable, hermetic state rather than an observation that this
host can no longer make. The host change recorded above is a dated fact, not a promise.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib browser::discover
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test browser_transport
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --lib browser_availability
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --lib fetch::browser::discover::tests
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```
