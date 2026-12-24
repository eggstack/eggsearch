# M007 — Documentation and Test-Surface Truth for Preview Probes and the Integration Contract

Status: closed

Date: 2026-12-19

Owner: integrations subsystem and contributor documentation maintainers

Subsystem: harness integration (corrective addendum)

Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5` (M001–M006 uncommitted working tree; no code changed in this review)

Registered by: 2026-12-19 post-closure review of M001–M006; repository evidence only.

Predecessor (closed, not reopened): M001 (`plans/implementation/harness-integration/001-adapter-registry-cli-and-readback.md`; closure `plans/closure/harness-integration/001-status.md`) and M004 (`004-wave-1b-config-and-interactive-harnesses.md`; closure `004-status.md`). M002, M003, M005, and M006 are unaffected.

Why ready: every correction is a documentation, test, or guard edit on the current tree; the delivered behaviour already matches the M004 capability-detection contract and its tests, so no policy decision or production change is outstanding.

## Source roadmap and milestone

`plans/subsystems/harness-integration-corrective-addendum.md` M007.

## Long-term requirements

- `plans/000-long-term-specification.md` §6: print by default, explicit `--apply`, explicit supported scopes, no silent mutation, no ephemeral binary registration.
- `plans/001-terminology-and-domain-model.md` §6: one meaning for readback, verification, availability, and manual fallback.
- `plans/003-planning-process.md` §7: corrective passes are new plans that cite the predecessor and explain the missed verification.

## Applicable ADRs

- `plans/adrs/ADR-0031-harness-integration-adapter-contract.md` decisions 2, 4, 7, and 9: `integrate list` is read-only and may report detection; OpenClaw/Hermes strategies are capability-gated; readback is a separate stage that never overclaims; `integrate list` never invokes native commands. ADR-0031 does not prohibit bounded `--help` probes during preview, and the M004 plan requires capability detection; this plan documents that behaviour instead of changing it.

## Primary class

Polish. Documentation and contributor test-surface truth; no production behaviour change.

## Defects in scope

| # | Severity | Defect | Anchor | Observed |
|---|---|---|---|---|
| 1 | Medium | Preview documentation says no harness binary is invoked, but capability detection probes OpenClaw/Hermes `--help` during preview | `docs/integrations.md:24`; `src/integrations/plan.rs:159-161`; `src/integrations/plan.rs:362-384` | `docs/integrations.md` nullifies the probe reality: `plan_with_env` calls `select_strategy`, which calls `detect_openclaw_capability` (bounded `mcp add --help`, `mcp set --help`, `mcp --help`) or `hermes_supports_yes` (bounded `mcp add --help`). The preview tests in `tests/integrations_contract.rs` already assert capability-dependent preview strategies; `docs/integrations.md:238-257` already describes the probes. |
| 2 | Medium | `integrations_contract` is documented as feature `None` or "no feature gate", but the suite requires `mock` | `tests/integrations_contract.rs:1`; `docs/test-inventory.md:55`; `skills/eggsearch-dev/SKILL.md:52`; `architecture/integrations.md:337`; `architecture/testing.md:87` | The source starts with `#![cfg(feature = "mock")]`. Without `mock` or `--all-features` the target compiles zero tests; the recorded focused command uses `--all-features`, hiding the mismatch. |
| 3 | Low | OpenClaw readback prose overstates what detail and warning carry | `architecture/integrations.md:243`; `src/integrations/readback.rs:199-287` | A native show/list mismatch returns `mismatch` immediately; a failed or invalid native probe falls back to strict JSON and adds only the sanitized native failure/parse detail as a warning when strict JSON confirms, or as detail when strict JSON is unavailable. Parsed JSON is never included as detail or warning. |
| 4 | Low | HTTP exemption wording is broader than the executable guard | `architecture/integrations.md:296`; `src/integrations/plan.rs:598-618`; `src/integrations/execute.rs:72` | `resolve_executable` rejects an explicit `--executable` under `target/debug` or `target/deps` for every transport before strategy and transport branching. Only the ephemeral current-executable abort for stdio `--apply` is HTTP-exempt. |

## Why the original verification did not catch these

- M001's contract tests asserted preview behaviour for OpenClaw and Hermes (including capability-dependent strategies), while the operator documentation sentence was written as an absolute read-only promise and never exercised by a test. The two statements contradicted each other and no guard compared them.
- The focused command always used `--all-features`, and the inventory and skill tables are hand-maintained; no test reads the source gate annotation and checks the documented feature column. `--all-features` also compiles the suite, so the gate omission is invisible in the recorded run.
- The architecture readback and executable paragraphs described the intended concepts ("parsed output", "HTTP exempt") rather than the branch structure in `readback.rs` and `resolve_executable`; no test asserted the fallback detail wording or an HTTP explicit-override rejection.
- Documentation link and inventory checks verify presence, not behavioural truth.

## Objective

1. State the real preview-probe contract in `docs/integrations.md`: preview never writes files or opens a network connection; OpenClaw and Hermes capability detection may run bounded `--help` probes when their binary is present; `integrate list` never invokes native commands; `--apply` is still required for mutation.
2. Mark `integrations_contract` as `mock`-gated in `docs/test-inventory.md`, `skills/eggsearch-dev/SKILL.md`, `architecture/integrations.md`, and `architecture/testing.md`; keep the `--all-features` and `--features mock` commands valid.
3. Correct the OpenClaw readback fallback description and the HTTP executable-exemption sentence so they match the branches the code owns.
4. Add regression tests/guards that pin the preview probe log, the HTTP explicit-override rejection, the documented feature gate, and the corrected sentences.

## Non-goals

- Do not move capability probes behind `--apply` and do not change OpenClaw/Hermes probe commands, strategy precedence, or preview output. The existing M004 plan and `tests/integrations_contract.rs` require capability detection at preview.
- Do not invent a readback field comparison for OpenCode, Codex, or Claude in this plan; M008 handles native readback truth under ADR-0031 decision 7.
- Do not change production code, report fields, dependencies, or installer behaviour.
- Do not amend M001–M006 plans or closure records.

## Expected changes

- `docs/integrations.md`: replace the absolute "no harness binary is invoked" sentence at line 24 with the bounded-probe description, and align the `--executable`/HTTP wording; do not remove the `integrate list` no-native-command statement.
- `README.md`: align "Preview client configuration first. Rendering is read-only" with no-write preview and bounded capability probes if the wording could be read as "no process runs".
- `docs/test-inventory.md` row `integrations_contract`, `skills/eggsearch-dev/SKILL.md` test-location row, `architecture/integrations.md` `tests` paragraph, and `architecture/testing.md` table row: mark the `mock` feature requirement and update test counts only after measuring the final suites.
- `architecture/integrations.md` readback and executable sections: correct the OpenClaw fallback detail/warning wording and the HTTP exemption nuance.
- `tests/integrations_contract.rs`: add a preview probe test that logs only bounded `--help` probes for OpenClaw and Hermes, writes no config file, does not call `mcp show`/`list`/`add` during preview, and still observes probe-driven preview strategy; add an explicit ephemeral `--executable` rejection test for HTTP preview and apply before any tree mutation; add or tighten an OpenClaw strict-fallback assertion that shows only the sanitized probe failure detail is carried, not parsed output.
- `tests/static_guards.rs`: add a guard that reads the `#![cfg(feature = "mock")]` gate from `tests/integrations_contract.rs` and fails when the inventory, dev skill, or architecture documents omit `mock` or claim `None` or "no feature gate"; also reject the removed preview absolute claim in `docs/integrations.md` while the bounded probes exist. Keep the guard fail-closed and table/line based only on repository text; no new dependency.

## Regression coverage and verification

Focused:

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --features mock --test integrations_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_links
python3 packaging/check-planning-consistency.py
```

Broad closure requires the canonical `make check` with the pinned Rust toolchain (record the exact command, candidate, and count in the closure record). No live harness probe is required; the fixtures are keyless and host-independent.

## Acceptance and stop conditions

- Documentation no longer claims preview invokes no harness binary; it describes the bounded probes and retains the no-mutation and list guarantees.
- The feature-gate guard fails if `integrations_contract.rs` is gated but the docs say `None`/"no feature gate", and fails if the docs claim a gate the source lacks; all four doc sites state `mock`.
- Preview probe test and HTTP explicit-override rejection test pass; existing OpenClaw/Hermes tests remain green; no source behavior changes.
- Stop if the intended contract is actually probe-free preview: that is a behavioural/ADR change and must be a separate plan, not a silent docs edit. Stop if a guard would have to parse broad prose; keep the guard to the exact documented claims.

## Required closure evidence

- Exact candidate and changed-file list confirming docs and tests only; focused command outcomes with counts; `docs_links`; static guard result (including a mutation or reverted-doc check showing the guard fails closed); planning consistency; canonical gate outcome.
- Updated measured test counts in `docs/test-inventory.md` if suite totals changed.
- Explicit statement that no live harness probe was run and no runtime-loading claim is made.
