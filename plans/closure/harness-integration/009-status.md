# Harness Integration M009 — Host Path and Binary Resolution Parity — Status

Status: closed
Date: 2026-12-19
Milestone: M009 — Host path and binary resolution parity
Decision authority: ADR-0031 (accepted 2026-12-18)
Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`
Candidate: uncommitted working tree above `933b876` (`plans: register harness integration corrective plans`) on `release/v0.4.5`; no implementation commit was created.

## Candidate and changes

The candidate is the integrated M001–M010 working tree above `933b876`; M001–M006 remain uncommitted as before. This record covers M009.

- `src/integrations/paths.rs`: adds host-independent `HostPlatform`, `baseline_config_root()` for the existing `codegg`/`zed`/`opencode` macOS root, Windows `PATHEXT` capture and resolution with `.COM;.EXE;.BAT;.CMD` fallback, explicit-extension and case-insensitive Windows lookup, `ResolvedCommand`, `resolve_command()`, `first_available_command()`, and platform-parameterized unit tests; Amp keeps the literal `~/.config/amp/settings.json` path.
- `src/integrations/plan.rs`: carries `RenderSpec.native_program`, selects the first available command, uses the resolved path for OpenClaw/Hermes capability probes, and passes the selected binary token into native command builders.
- `src/integrations/native.rs`, `src/integrations/codex.rs`, `src/integrations/claude.rs`, `src/integrations/vscode.rs`: native add/remove builders use the selected binary token; VS Code no longer hardcodes `code`.
- `src/integrations/execute.rs`, `src/integrations/bounded.rs`, `src/integrations/readback.rs`: native apply, probes, and readback spawn the resolved executable path; reports, argv display, and manual recovery keep the selected documented token; bounded helpers take an explicit spawn program.
- `src/integrations/common.rs`: unit test pins VS Code native command use of the selected binary.
- `tests/integrations_contract.rs`: `vscode_invokes_selected_binary_and_prefers_code_when_both_are_available` covers a `code-insiders`-only fixture and `code` preference when both exist.
- `docs/integrations.md`, `architecture/integrations.md`, `README.md`, `docs/test-inventory.md`, `skills/eggsearch-dev/SKILL.md`, `architecture/testing.md`: document per-OS config roots, `PATHEXT`/explicit-extension resolution, VS Code binary selection, and the focused test/guard counts.

## Requirement-to-evidence matrix

| Criterion | Evidence | Outcome |
|---|---|---|
| Existing `codegg`, `zed`, and `opencode` keep the baseline macOS `~/Library/Application Support` root; new adapters keep documented paths (`~/.config` on Unix, `%APPDATA%` on Windows); Amp stays literal | `integrations::paths::tests::config_roots_preserve_existing_three_and_new_adapter_paths` (macOS/Linux/Windows platform parameters) | pass |
| Windows resolution honors captured `PATHEXT` order, explicit extensions, and case-insensitive lookup; Unix keeps the executable-bit check; resolved paths are used for availability, probes, readback, and spawn while reports/manual commands keep the documented token | `windows_pathext_resolution_orders_extensions_and_captures_explicit_names`, `windows_adapter_selection_reports_first_declared_installed_binary`, `unix_resolution_requires_executable_bit`; `paths.rs`, `bounded.rs`, `execute.rs`, `readback.rs`, and `plan.rs` | pass |
| VS Code with only `code-insiders` reports available/preview/apply using `code-insiders`; both present keeps `code` preferred; readback stays unavailable; report argv is truthful | `vscode_invokes_selected_binary_and_prefers_code_when_both_are_available`; `integrations::common::tests::vscode_native_command_uses_the_selected_binary` | pass |
| Path/availability/env/VS Code matrix documentation matches platform rules; no new dependency; existing adapters and guards stay green | Updated docs; focused suites and canonical gate below | pass |

## Verification on the candidate

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib integrations` | pass: 31 passed (includes paths and common unit tests) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract` | pass: 23 passed (includes the VS Code `code-insiders` selection test) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --features mock --test integrations_contract` | pass: 23 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards` | pass: 91 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_links` | pass: 11 passed |
| `python3 packaging/check-planning-consistency.py` | pass |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | pass: 105 test-binary result blocks, 7,323 passed, 0 failed, 32 ignored; log ends `GATE_EXIT: 0` |

## Limitations

- Verification is fixture-only and keyless using deterministic fake CLIs and temporary roots; no live harness probe was run or retained.
- The candidate is an uncommitted working tree above `933b876`; no implementation commit SHA exists for this candidate.

## Platform verification disclosure

Platform-parameterized unit tests run on the Linux CI host with simulated `HostPlatform`, `HOME`, `XDG_CONFIG_HOME`, `APPDATA`, and `PATHEXT`. No live Windows or macOS host probe was run or retained. Real Windows `.cmd`/`.exe` spawn, Windows case-insensitive file resolution on a Windows filesystem, and a live macOS harness invocation using the baseline root remain unverified on those hosts; only the fixture and pure resolver tests above were executed.

## Recommendation

Close this milestone. The existing-three macOS root, Windows `PATHEXT`/explicit-extension resolution, selected-binary spawn path, and VS Code `code-insiders` behavior are fixture- and unit-tested without new dependencies; live Windows/macOS host probes remain explicitly unverified.
