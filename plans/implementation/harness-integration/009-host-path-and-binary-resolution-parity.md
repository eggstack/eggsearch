# M009 — Host Path and Binary Resolution Parity for Existing and New Harnesses

Status: closed

Date: 2026-12-19

Owner: integrations subsystem maintainers

Subsystem: harness integration (corrective addendum)

Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5` (M001–M006 uncommitted working tree; no code changed in this review)

Registered by: 2026-12-19 post-closure review of M001–M006.

Predecessor (closed, not reopened): M001 (`plans/implementation/harness-integration/001-adapter-registry-cli-and-readback.md`; closure `plans/closure/harness-integration/001-status.md`), M003 (`003-wave-1a-native-cli-harnesses.md`), M004 (`004-wave-1b-config-and-interactive-harnesses.md`), M005 (`005-wave-2a-json-config-harnesses.md`), and M006 (`006-wave-2b-config-and-print-only-harnesses.md`) for the affected target declarations.

Why ready: the three defects are reproduced from the current target table, path resolver, and native command builder. The compatibility direction is fixed by M001's existing-seven preservation: keep the baseline macOS paths for the existing three and the documented per-harness paths for new adapters; no new product decision is needed.

## Source roadmap and milestone

`plans/subsystems/harness-integration-corrective-addendum.md` M009.

## Long-term requirements

- `plans/000-long-term-specification.md` §6: existing `integrate <client>` invocations stay valid; scope is explicit and never silently redirected; never register ephemeral build binaries.
- `plans/001-terminology-and-domain-model.md` §6: per-platform path resolution and availability stay truthful for local client setup.
- `plans/003-planning-process.md` §7: cite the predecessor, list each defect, explain missed verification, and add regression tests.

## Applicable ADRs

- ADR-0031 decision 1: the adapter registry owns per-scope targets, config paths, path-override rules, native templates, and readback capability.
- ADR-0031 decision 5: availability is separate from mutability; strict JSON apply works without the harness binary, while native apply requires the selected binary.
- ADR-0031 Migration and compatibility: existing seven ids and invocations stay valid; existing CodeGG, Cursor, and OpenCode writes keep their backup and behaviour; path resolution is per adapter and honors documented environment overrides; tests use injected temporary roots.
- ADR-0031 decision 6: only argv arrays, no shell, bounded process execution. This plan changes program-resolution input to the bounded helper, not the helper contract.

## Primary class

Invariant. A declared adapter path or binary must resolve to the documented location, preserve the existing-seven baseline, and invoke the binary that availability selected.

## Defects in scope

| # | Severity | Defect | Anchor | Observed |
|---|---|---|---|---|
| 1 | High | Existing `codegg`, `zed`, and `opencode` macOS config paths moved to `~/.config` | Baseline `git show HEAD:src/integrations/common.rs` `config_path`; `src/integrations/paths.rs:80-91`; `docs/integrations.md:121-124` | At `5691e54`, the baseline `config_path` uses `dirs::config_dir()` for `codegg`, `zed`, and `opencode` (macOS `~/Library/Application Support`). `HostEnv::config_root` returns `$XDG_CONFIG_HOME` or `~/.config` on every Unix, so the same existing user config is no longer found and a new write would target a different directory. The M001 closure claims existing-seven migration; its tests use temporary Linux roots and never assert the macOS branch. |
| 2 | High (Windows) | Availability and executable checks ignore Windows extensions/`PATHEXT` | `src/integrations/paths.rs:363-390` | `command_available` checks only `dir.join(name)` and `is_executable` is `is_file` on Windows. Standard registry entries such as `codex`, `claude`, `code`, `gemini`, and `opencode` resolve to `.cmd`/`.exe` shims on Windows, so they are reported unavailable; native-only adapters fail or strict-JSON fallback is chosen incorrectly, and readback/probe helpers use the unextended name. All current fixtures are POSIX executables. |
| 3 | Medium | VS Code advertises `code-insiders` but spawns `code` | `src/integrations/registry.rs:210-220`; `src/integrations/vscode.rs:27`; `src/integrations/native.rs:27` | `registry.rs` declares `["code", "code-insiders"]`; `first_available_binary` can report `code-insiders`, and `select_strategy` chooses `native-cli`, but `vscode::command` emits a hardcoded `code` as argv[0]. With only `code-insiders` installed, availability and preview are true/`native-cli`, yet apply spawns a missing `code`. The fake test only creates `code`. |

## Why the original verification did not catch these

- All contract tests run on Linux with injected temporary roots. `HostEnv::config_root`'s macOS branch is not selected, and no test asserts the baseline `dirs::config_dir()` mapping for the existing three. The closure's "existing-seven migration" evidence was the legacy ids and report fields, not a per-OS path comparison.
- Fake harness executables are extensionless POSIX scripts; no test injects `PATHEXT` or creates `.cmd`/`.exe` shims. The platform branch in `command_available`/`is_executable` is compiled only on host platform, so Windows path resolution is invisible in the Linux gate. The closure explicitly records fixture-only verification and no live Windows probes, but did not record the untested resolution gap.
- The VS Code test installs only the first binary (`code`); no test writes a `code-insiders`-only fake bin, and no structural test checks that a native command's program token belongs to the adapter's selected binary. The registry table and the command module were verified separately.

## Objective

1. Preserve the baseline macOS config root for the existing three: `codegg`, `zed`, and `opencode` resolve under `~/Library/Application Support` on macOS, as `dirs::config_dir()` did at `5691e54`. New adapters keep their documented per-harness targets (for example `~/.config/amp/settings.json` and `~/.config/goose/config.yaml` on Unix); do not globally move every adapter to the macOS Application Support root.
2. Resolve Windows command names using `PATHEXT` (with the standard `.COM;.EXE;.BAT;.CMD` fallback order) and an explicit extension, capture `PATHEXT` in `HostEnv`, and distinguish documented display tokens from the resolved spawn path so availability, probes, readback, and actual bounded process spawn all use the executable Windows can run. On Unix, keep the executable-bit check.
3. Pass the selected binary through native command construction for VS Code so `code-insiders` is invoked when it is the first available binary; keep `code` preferred when both exist, keep readback `unavailable` for VS Code, and keep the manual/report argv truthful.
4. Update the path/availability/env and VS Code matrix documentation to state the actual platform rules.

## Non-goals

- Do not change adapter ids, scopes, transports, strategy precedence, schema renderers, or config formats.
- Do not add dependencies; `PATHEXT` parsing is local and hand-rolled, and the existing `dirs`, `tempfile`, and bounded helpers remain the only relevant dependencies.
- Do not register ephemeral `target/debug`/`target/deps` paths or allow a shell; all native invocations stay argv arrays through bounded helpers.
- Do not change OpenClaw/Hermes capability probes or OpenCode native readback shape in this plan; M008 owns OpenCode readback.

## Expected production changes

- `src/integrations/paths.rs`: add a platform-aware config-root helper for the existing-three baseline (macOS `~/Library/Application Support`, Windows `%APPDATA%`, other Unix `$XDG_CONFIG_HOME`/`~/.config`), use it for `codegg`/`zed`/`opencode` targets, and keep `config_root()` for documented new-adapter paths; capture and expose `PATHEXT`; add a command resolver returning the matched path/name, used by `command_available`, `first_available_binary`, and all bounded spawn/probe/readback entry points.
- `src/integrations/vscode.rs`, `src/integrations/native.rs`, and `src/integrations/plan.rs`: pass the selected binary into VS Code's command builder; prefer `code` then `code-insiders` according to the adapter order; preserve the report's documented command shape and manual guidance.
- `src/integrations/bounded.rs` and `src/integrations/execute.rs`/`readback.rs`: resolve the program before spawning without changing argv arrays, timeouts, output caps, stdin bounds, or no-shell behavior; keep display argv/manual recovery readable.
- `docs/integrations.md` and `architecture/integrations.md`: document the existing-three macOS root, new-adapter config-root paths, `PATHEXT` resolution, and VS Code `code`/`code-insiders` selection.
- `tests/integrations_contract.rs` and unit tests in `src/integrations/paths.rs`: add platform-parameterized resolver tests on every host (temp dirs, simulated `HOME`/`XDG_CONFIG_HOME`/`APPDATA`/`PATHEXT`, macOS/Linux/Windows cases) covering existing-three macOS paths, new-adapter documented paths, `.exe`/`.cmd`/`.bat` shims, explicit extensions, extension order, missing binaries, and Windows `is_executable` semantics; add a VS Code-only `code-insiders` fixture that asserts `available`/preview/apply invoke `code-insiders` and succeed, while existing `code` tests remain; add a structural contract check that a native command's program token comes from the adapter's selected binary.

## Regression coverage and verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --features mock --test integrations_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib integrations
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_links
python3 packaging/check-planning-consistency.py
```

Closure requires the canonical `make check`. Pure resolver tests run on every host; a live Windows/macOS harness probe is not required and, if not run, must be stated as unverified in the closure record. A `#[cfg(windows)]` integration check for real `.cmd` spawn may be added but must not be claimed unless actually run on Windows.

## Acceptance and stop conditions

- Existing `codegg`, `zed`, and `opencode` macOS targets resolve to the baseline `~/Library/Application Support` location; new adapters keep documented paths (`~/.config/...` where documented); Linux XDG/`~/.config` and Windows `%APPDATA%` behavior stays correct.
- Simulated Windows PATH resolution finds `codex.cmd`/`code.cmd`/`codex.exe` etc., chooses `PATHEXT` order, and the bounded spawn path receives the resolved executable; Unix executable-bit behavior is unchanged; no shell or ephemeral path is introduced.
- With only `code-insiders` available, `integrate list`/preview/apply report and invoke `code-insiders` successfully; with both, `code` remains preferred; readback stays `unavailable`.
- Focused suites, lib tests, static guards, docs links, planning consistency, and canonical gate pass with recorded counts; any unrun Windows/macOS live probe is explicitly marked unverified.
- Stop if the fix would move new adapters' documented `~/.config` paths to Application Support on macOS or would require a new dependency; isolate the legacy root instead. Stop if `PATHEXT` resolution cannot be tested without a host-specific path.

## Required closure evidence

- Exact candidate and changed-file list; platform-parameterized unit/contract tests and the VS Code `code-insiders` fixture outcomes; focused suite/static guard/docs link/planning consistency results; canonical gate log.
- Updated docs showing per-OS paths and binary resolution; explicit statement of whether a live Windows/macOS host probe was run and retained, or marked unverified.
