# Harness Integration M007 — Documentation and Test-Surface Truth for Preview Probes and the Integration Contract — Status

Status: closed
Date: 2026-12-19
Milestone: M007 — Documentation and test-surface truth for preview probes and the integration contract
Decision authority: ADR-0031 (accepted 2026-12-18)
Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`
Candidate: uncommitted working tree above `933b876` (`plans: register harness integration corrective plans`) on `release/v0.4.5`; no implementation commit was created.

## Candidate and changes

The candidate is the integrated M001–M010 working tree above `933b876`; M001–M006 remain uncommitted as before. M007 changes documentation, tests, and static guards only. The production edits present in the same candidate belong to M008–M010 and the pre-existing M001–M006 stack.

- `docs/integrations.md`: states that preview without `--apply` writes no files and opens no network connection, OpenClaw and Hermes capability detection may run bounded `--help` probes when the binary is on `PATH`, `integrate list` never invokes native commands, and `--apply` is required for mutation; also carries the shared readback, package-path, binary-resolution, and backup wording delivered by M008–M010.
- `README.md`: aligns the preview paragraph with no-write preview plus bounded capability probes and updates the harness matrix readback/binary rows.
- `docs/test-inventory.md`: marks `integrations_contract` as `mock`-gated, records 23 tests, updates the measured 7,351 all-features and 7,297 mock counts (32/6 ignored), and records 91 static guards.
- `skills/eggsearch-dev/SKILL.md`: marks `tests/integrations_contract.rs` as `mock`-gated and keeps both the `--all-features` and `--features mock` contract commands.
- `architecture/integrations.md` and `architecture/testing.md`: mark `integrations_contract` as `mock`-gated, correct the preview-probe, OpenClaw fallback, and HTTP explicit-override wording, and record the new guard and unit/contract coverage.
- `tests/integrations_contract.rs`: preview capability probe log test, HTTP explicit `--executable` rejection test, and OpenClaw strict-fallback assertion; shared M008–M010 additions are listed in their records.
- `tests/static_guards.rs`: new `integration_contract_feature_gate_and_preview_probe_docs_match` guard; the M010 writer-guard adjustment is recorded in M010.

## Requirement-to-evidence matrix

| Criterion | Evidence | Outcome |
|---|---|---|
| Preview never writes files or opens a network connection; OpenClaw/Hermes may run only bounded `--help` probes; `integrate list` invokes no native commands; `--apply` remains required for mutation | `preview_capability_probes_only_bounded_help_and_never_mutates`, `integrate_list_reports_full_additive_inventory`, `unknown_harness_unsupported_scope_and_list_apply_fail_closed`; preview paragraph in `docs/integrations.md` | pass |
| `integrations_contract` is marked `mock`-gated in the inventory, dev skill, and architecture documents; both feature commands remain valid; source gate is read by a guard | `integration_contract_feature_gate_and_preview_probe_docs_match` reads the first line `#![cfg(feature = "mock")]` and the documented gate cells; focused suites pass under both `--all-features` and `--features mock` | pass |
| OpenClaw readback fallback detail and HTTP explicit-override wording match the executable branches | `openclaw_capability_drift_json_fallback_and_readback`, `ephemeral_executable_override_is_rejected_for_http_preview_and_apply`; corrected readback and executable paragraphs | pass |
| Guard fails closed on a reverted documentation claim | Temporary mutation of the `integrations_contract` inventory gate to `None` made `integration_contract_feature_gate_and_preview_probe_docs_match` fail with the row error; the row was restored immediately | pass |
| Docs, measured counts, planning consistency, and canonical gate pass | Verification table below; log `~/eggsearch-evidence/2026-12-19/harness-integration/gate-final.log` | pass |

## Verification on the candidate

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract` | pass: 23 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --features mock --test integrations_contract` | pass: 23 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib integrations` | pass: 31 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards` | pass: 91 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_links` | pass: 11 passed |
| `python3 packaging/check-planning-consistency.py` | pass |
| `cargo test --locked --all-features -- --list` / `-- --list --ignored` (and `--features mock`) | 7,351 tests / 32 ignored; 7,297 / 6 (2026-12-19) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | pass: 105 test-binary result blocks, 7,323 passed, 0 failed, 32 ignored; log ends `GATE_EXIT: 0` |

## Limitations

- Verification is fixture-only and keyless using deterministic fake CLIs and temporary roots; no live harness probe was run or retained.
- The candidate is an uncommitted working tree above `933b876`; no implementation commit SHA exists for this candidate.

## Recommendation

Close this milestone. M007 documentation/test-surface corrections and the fail-closed guard pass with no production behavior change. No live harness probe was run, and no claim is made that a running harness session loaded or exercised eggsearch.
