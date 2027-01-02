# Harness Integration M011 — OpenCode Missing-Target Readback and M008/M009 Acceptance Evidence Correctives — Status

Status: closed

Date: 2026-12-19

Milestone: M011 — OpenCode missing-target readback and M008/M009 acceptance evidence correctives

Decision authority: ADR-0031 (accepted 2026-12-18)

Planning baseline: `933b87614eb33c00b23c26515d3fe23b99ae4ace` on `release/v0.4.5`

Candidate: uncommitted working tree above `933b876` (`plans: register harness integration corrective plans`) on `release/v0.4.5`; no implementation commit was created.

## Candidate and changes

The candidate is the integrated M001–M011 working tree above `933b876`; M001–M010 remain uncommitted as before. This record covers M011. M008 and M009 plans and closure records remain closed and untouched.

- `src/integrations/readback.rs`: OpenCode readback now compares the detected v1/v2 root with missing-file-as-mismatch for both `native-cli` and `json-atomic-backup` strategies; JSONC and absent path/style/entry outcomes remain `unavailable`, and generic `strict_readback` behavior is unchanged.
- `src/integrations/paths.rs`: extended `windows_pathext_resolution_orders_extensions_and_captures_explicit_names` with `.bat` default-order resolution against `.cmd` and explicit `.bat` resolution when `PATHEXT` omits `.BAT`.
- `tests/integrations_contract.rs`: extended `opencode_handles_v1_v2_jsonc_and_native_priority` with a `no-file` fake native mode that exits 0 without creating the fresh target and asserts nonzero exit, `applied: true`, `verified: true`, `harness_readback: mismatch`, the missing-file detail path, and the mismatch diagnostic; extended `vscode_invokes_selected_binary_and_prefers_code_when_both_are_available` with `integrate list --json` assertions for VS Code availability, `native-cli` strategy, `unavailable` readback, and no list/preview invocation of `code-insiders`. No test function was added or renamed; `integrations_contract` remains 23 tests and integration lib tests remain 31.
- `architecture/integrations.md`, `docs/integrations.md`, `docs/test-inventory.md`, `architecture/testing.md`, `skills/eggsearch-dev/SKILL.md`: document the OpenCode missing-file mismatch rule and the added list/readback coverage without changing measured counts.
- `plans/implementation/harness-integration/011-opencode-missing-target-readback-and-acceptance-evidence.md`, this record, `plans/subsystems/harness-integration-corrective-addendum.md`, and `plans/registry.md`: register and close M011 as a new corrective pass; M007–M010 scope and records are not reopened.

## Requirement-to-evidence matrix

| Criterion | Evidence | Outcome |
|---|---|---|
| OpenCode apply with a missing target file reports mismatch and exits nonzero under both strategies; JSONC remains unavailable; generic native missing file stays unavailable | `opencode_handles_v1_v2_jsonc_and_native_priority` now includes the `no-file` fresh-target case and passed; existing wrong/missing-entry/malformed cases, JSONC unavailable case, and Gemini generic missing-file `unavailable` case in `native_failures_do_not_fall_through_and_readback_states_are_truthful` remain green; `src/integrations/readback.rs` passes `true` for OpenCode's missing-file check | pass |
| `integrate list --json` reports `code-insiders`-only VS Code availability without invoking the binary | `vscode_invokes_selected_binary_and_prefers_code_when_both_are_available` asserts `available: true`, `apply_mode: native-cli`, `readback: unavailable`, `strategies` includes `native-cli`, and the fake-binary log remains empty before apply | pass |
| Windows resolver covers `.bat` fallback order and explicit `.bat` extension | `integrations::paths::tests::windows_pathext_resolution_orders_extensions_and_captures_explicit_names` creates `.bat` and `.cmd` shims, resolves `.bat` first under default `PATHEXT`, and resolves explicit `.bat` when `PATHEXT` is `.EXE` | pass |
| Docs and planning records match the code and tests; focused suites, guards, planning consistency, and canonical gate pass | Verification table below; `architecture/integrations.md`, `docs/integrations.md`, suite descriptions, addendum, registry, and M011 plan updated | pass |

## Verification on the candidate

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib integrations` | pass: 31 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract` | pass: 23 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --features mock --test integrations_contract` | pass: 23 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards` | pass: 91 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_links` | pass: 11 passed |
| `python3 packaging/check-planning-consistency.py` | pass |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | pass: 105 test-binary result blocks, 7,323 passed, 0 failed, 32 ignored; log ends `GATE_EXIT: 0` at `~/eggsearch-evidence/2026-12-19/harness-integration/gate-m011-final.log` |

## Defect reproduction and correction

The new `no-file` assertion failed before the `readback.rs` change because `opencode_readback` received `missing_is_mismatch = false` for `native-cli` and returned `unavailable`, letting `integrate` exit 0. After passing `true` on the OpenCode path, the focused contract tests pass and the report exits nonzero with `harness_readback: mismatch`.

## Limitations

- Verification is fixture-only and keyless using deterministic fake CLIs and temporary roots; no live harness probe was run or retained.
- Platform-parameterized resolver tests run on the Linux host with simulated `HostPlatform`, `HOME`, `XDG_CONFIG_HOME`, `APPDATA`, and `PATHEXT`. No live Windows or macOS host probe was run; real Windows `.bat`/`.cmd`/`.exe` spawning and macOS harness invocation remain unverified on those hosts.
- The candidate is an uncommitted working tree above `933b876`; no implementation commit SHA exists for this candidate.
- M008 and M009 closure records remain closed historical records; M011 records this correction without reopening them.

## Recommendation

Close this milestone. The OpenCode missing-target false-success path now fails closed as `mismatch` under deterministic fixtures, the M009 `integrate list` and `.bat` acceptance assertions are present, and docs and planning records match the reviewed tree. Verification is fixture-only; no live Windows/macOS or harness runtime loading claim is made.
