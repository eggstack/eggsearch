# M011 — OpenCode Missing-Target Readback and M008/M009 Acceptance Evidence Correctives

Status: closed

Date: 2026-12-19

Owner: integrations subsystem maintainers

Subsystem: harness integration (corrective addendum)

Planning baseline: `933b87614eb33c00b23c26515d3fe23b99ae4ace` on `release/v0.4.5` (M001–M010 uncommitted working tree; no code changed in this review)

Registered by: 2026-12-19 follow-up review of the closed M007–M010 working tree.

Predecessors (closed, not reopened): M008 (`plans/implementation/harness-integration/008-native-readback-shape-and-malformed-output-truth.md`; closure `plans/closure/harness-integration/008-status.md`) and M009 (`plans/implementation/harness-integration/009-host-path-and-binary-resolution-parity.md`; closure `plans/closure/harness-integration/009-status.md`). M007 and M010 were reviewed with no corrective defect found; their plans and closure records are not reopened.

Why ready: the M008 readback branch is directly contradicted by the documented OpenCode missing-file contract, and the two M009 gaps are explicit acceptance criteria whose assertions are absent from the existing tests. The corrections are local, deterministic, and do not require a new product decision or dependency.

## Source roadmap and milestone

`plans/subsystems/harness-integration-corrective-addendum.md` M011, added as a later corrective pass after the closed M007–M010 milestones without amending their scope.

## Long-term requirements

- `plans/000-long-term-specification.md` §6: mutations are explicit and never silently fall through; reports stay truthful.
- `plans/001-terminology-and-domain-model.md` §6: server verification and harness readback remain separate, and readback states are truthful about the configuration view.
- `plans/003-planning-process.md` §7: corrective work is a new plan that cites the predecessor, lists each defect, explains why original verification missed it, and adds regression coverage.

## Applicable ADRs

- ADR-0031 decision 4: native CLI is selected first for OpenCode when available, and a selected native failure never falls through to JSON editing. A successful native command that leaves the expected target absent is a readback failure, not a successful apply.
- ADR-0031 decision 5: JSONC is never edited by eggsearch; OpenCode JSONC readback remains `unavailable` and the file stays byte-identical.
- ADR-0031 decision 7: stage-two readback distinguishes `confirmed`, `unavailable`, and `mismatch`; a mismatch surfaces the report and exits nonzero, and `confirmed` never claims runtime loading.
- ADR-0031 decision 1: the adapter registry owns paths, binaries, and strategy availability, so `integrate list` must report the same availability that preview/apply use.

## Primary class

Invariant. A successful OpenCode apply must not report success when the post-apply target file is absent, and the documented M008/M009 acceptance evidence must cover every stated failure and selection case.

## Defects in scope

| # | Severity | Defect | Anchor | Observed |
|---|---|---|---|---|
| 1 | High | OpenCode native apply reports `unavailable` and exits 0 when the expected target file is missing after the native command | `src/integrations/readback.rs:60-63`, `:95-118`, `:126-157`; `src/integrations/execute.rs:98-103`; `architecture/integrations.md:187-188`, `:265` | `readback::run` passes `spec.strategy == Strategy::JsonAtomicBackup` as `missing_is_mismatch` to `opencode_readback`. With `native-cli`, a missing `opencode.json` yields `JsonReadback::Missing` and then `ReadbackOutcome::unavailable`; `execute.rs` treats `unavailable` as success and exits 0. The OpenCode architecture row and M008 acceptance require a missing file or entry to report `mismatch` with nonzero exit. Existing test mode `missing` writes an existing file without the entry, so it never exercises a missing file. |
| 2 | Low | M009 acceptance requires `integrate list` to report the `code-insiders`-only selection, but the test asserts only preview and apply | `tests/integrations_contract.rs:3418-3459`; M009 plan acceptance | The test creates only `code-insiders`, asserts preview/apply use it, and then re-checks preference with both binaries; it never runs `integrate list --json`. Availability comes from the same resolver, but the list report has no regression assertion. |
| 3 | Low | M009 expected resolver coverage for Windows `.bat` shims, but the unit test covers only `.cmd` and `.exe` | `src/integrations/paths.rs:712-743`; `src/integrations/paths.rs` PATHEXT resolver | The resolver iterates captured `PATHEXT` with the `.COM;.EXE;.BAT;.CMD` fallback, so `.bat` should already resolve, but no test creates a `.bat` shim, checks its fallback order against `.cmd`, or checks an explicit `.bat` extension when `PATHEXT` omits it. |

## Why the original verification did not catch these

- The M008 OpenCode fake CLI's `missing` mode still wrote `opencode.json` (with `{"theme":"dark"}`), so it tested a missing entry in a present file. No mode exited 0 without creating or deleting the target. The M008 closure record described `wrong/missing/malformed` as mismatch and thereby conflated a missing entry with a missing file; the unexercised `JsonReadback::Missing` branch kept its generic native-apply `unavailable` behavior. The contract wording already promised mismatch for a missing file, so no test failed.
- The M009 VS Code test exercised the selected command through preview/apply and checked the fake binary log, but did not invoke the inventory command. `integrate list --json` derives `available` through the same resolver, and the closure claimed the list/preview/apply clause without a list assertion.
- The M009 Windows resolver test used `.cmd` and `.exe` filenames. `.bat` shares the same extension loop, so fixing `.cmd` made `.bat` work in practice; the acceptance list named `.exe`/`.cmd`/`.bat` shims, but the test fixture never instantiated a `.bat` file.

## Objective

1. Make OpenCode readback treat a missing target file as `mismatch` under both `native-cli` and `json-atomic-backup` strategies, while keeping JSONC readback `unavailable` and preserving generic native-apply missing-file behavior for other adapters.
2. Extend the existing OpenCode contract test with a successful native command that leaves the fresh target absent; assert nonzero exit, `applied: true`, `verified: true`, `harness_readback: mismatch`, a detail naming the missing configuration path, and no target file. Keep wrong, missing-entry, malformed, existing strict-JSON, and JSONC cases intact.
3. Extend the existing VS Code contract test to assert `integrate list --json` reports VS Code `available: true` with `native-cli` and `unavailable` readback when only `code-insiders` is installed, without invoking it; preserve the apply/preference assertions.
4. Extend the existing Windows resolver unit test with `.bat`-only/default-order resolution and explicit `.bat` resolution when `PATHEXT` omits `.BAT`.
5. Align the integration docs and test descriptions with the missing-file mismatch rule and the added coverage, then close M011 with deterministic fixture evidence.

## Non-goals

- Do not change generic native-apply missing-file semantics for adapters such as Gemini, strict-JSON writer behavior, strategy precedence, native argv, adapter ids, scopes, report fields, or config formats.
- Do not add a JSONC/TOML/YAML parser, a new dependency, shell execution, comments, or live network/harness probes.
- Do not add new test functions or rename existing ones; extend existing tests so contract and library counts remain measured and stable.
- Do not reopen or edit M007–M010 plans or closure records; M011 records its own correction.

## Migration and compatibility effects

- None for CLI flags, report schema, config paths, backup naming, or native argv. OpenCode native apply behavior changes only for the false-success case where the expected target file is absent after the command; it now reports mismatch and nonzero exit.
- JSONC native OpenCode apply remains `unavailable` and byte-identical. Generic strict/native missing-file behavior remains unchanged.
- The M011 tests remain keyless and platform-parameterized on the Linux CI host; no Windows/macOS live spawn claim is added.

## Ordered work packages

### P1 — Correct OpenCode missing-file readback and regression coverage

- `src/integrations/readback.rs`: make `opencode_readback` always compare with missing-file-as-mismatch for both strategies (remove the strategy-derived flag from the OpenCode call/path); keep JSONC and absent path/style/entry `unavailable`, and keep `strict_readback` behavior for other adapters unchanged.
- `tests/integrations_contract.rs`: extend `opencode_handles_v1_v2_jsonc_and_native_priority` with a `no-file` fake native mode that exits 0 without creating `opencode.json` for a fresh target; assert the mismatch report, detail path, nonzero status, and JSONC/other existing cases.

### P2 — Complete M009 acceptance assertions

- `tests/integrations_contract.rs`: extend `vscode_invokes_selected_binary_and_prefers_code_when_both_are_available` to run `integrate list --json` while only `code-insiders` exists, asserting VS Code availability, native-cli strategy, unavailable readback, and no fake-binary invocation from list/preview.
- `src/integrations/paths.rs`: extend `windows_pathext_resolution_orders_extensions_and_captures_explicit_names` with `.bat`/ `.cmd` default-order resolution and explicit `.bat` resolution with a `PATHEXT` that omits `.BAT`.

### P3 — Documentation, planning records, and verification

- `architecture/integrations.md`: clarify the generic strict-JSON `Missing` wording so it states the OpenCode mismatch exception under both strategies; keep the OpenCode readback row truthful.
- `docs/integrations.md`: state in the readback summary, OpenCode matrix row, and OpenCode bullet that a missing, wrong, or malformed OpenCode target file reports `mismatch`, while JSONC remains `unavailable`.
- `docs/test-inventory.md`, `skills/eggsearch-dev/SKILL.md`, and `architecture/testing.md`: update suite descriptions for the OpenCode missing-file mismatch and `integrate list` `code-insiders` coverage; keep measured counts unchanged unless the final test listing proves otherwise.
- Update `plans/registry.md`, the corrective addendum status/table, and write `plans/closure/harness-integration/011-status.md` with exact candidate, changed files, requirement-to-evidence matrix, commands, counts, limitations, and gate evidence.

## Regression coverage and verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib integrations
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --features mock --test integrations_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_links
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check
```

Closure requires the canonical `make check` on the exact working-tree candidate, with the full log retained outside the repository. Tests remain keyless, offline, and fixture-only.

## Acceptance and stop conditions

- OpenCode native apply that exits 0 without creating the fresh target reports nonzero exit and `harness_readback: mismatch`; detail names the missing file path; JSONC remains `unavailable` and byte-identical; wrong, missing-entry, existing strict-JSON, and malformed cases still behave as before; Gemini's generic missing-file native outcome remains `unavailable` with success.
- `integrate list --json` reports VS Code `available: true`, `apply_mode: native-cli`, and `harness_readback`/readback as unavailable when only `code-insiders` exists, without invoking it; preview/apply still use `code-insiders`; both-present preference remains `code`.
- Windows resolver tests pass for `.bat` default order and explicit `.bat`; live Windows/macOS probes remain unverified.
- Focused suites, lib tests, static guards, docs links, planning consistency, and canonical gate pass with recorded counts; docs and planning records match the code and tests.
- Stop if the fix would alter generic native missing-file behavior, introduce a new dependency/parser, or require live platform evidence; record the reason and leave M011 open rather than widening scope.

## Required closure evidence

- Exact candidate (uncommitted working tree above `933b876`), changed-file list, and confirmation M007–M010 closure records remain untouched.
- Requirement-to-evidence matrix for defects 1–3, including the new missing-file, list, and `.bat` assertions and existing negative/generic cases.
- Focused suite outcomes with counts (contract under both feature sets, lib tests, static guards, docs links), planning consistency result, and canonical `make check` log path/result.
- Honest limitation statement: verification is fixture-only/keyless; no live Windows/macOS spawn or harness probe was run, and the latest candidate remains uncommitted.
