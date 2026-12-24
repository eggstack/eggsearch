# Harness Integration — Post-Closure Review Correctives

Status: closed; M007 closed; M008 closed; M009 closed; M010 closed; M011 closed; M012 closed; M013 closed. The base roadmap `plans/subsystems/harness-integration-roadmap.md` remains closed; its M001–M006 plans and closure records are not reopened.

Date: 2026-12-19

Revised: 2026-12-20 — M012 registered from the post-documentation-cleanup review of `d036d0b`; no production code changed. Revised: 2026-12-20 — M012 closed on the verified working tree above `d036d0b`; test-only Clippy gate repair and closure record added. Revised: 2026-12-21 — M013 registered from the README Quickstart rewrite and isolated real-harness audit of `aeb710f`; OpenCode native target readback correction added. Revised: 2026-12-21 — M013 closed on the verified working tree above `aeb710f` after the canonical gate passed; closure record added.

Owner: integrations subsystem maintainers

Subsystem: harness integration (corrective addendum)

Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5` (M001–M006 uncommitted working tree; this review changed no code)

Controlling documents: `plans/000-long-term-specification.md` §6; `plans/001-terminology-and-domain-model.md` §6; `plans/003-planning-process.md` §7; accepted `plans/adrs/ADR-0031-harness-integration-adapter-contract.md`; `plans/subsystems/harness-integration-roadmap.md` (closed, not reopened).

Predecessors (closed, not reopened): `plans/implementation/harness-integration/001-adapter-registry-cli-and-readback.md` through `006-wave-2b-config-and-print-only-harnesses.md`; closure records `plans/closure/harness-integration/001-status.md` through `006-status.md`.

Registered by: 2026-12-19 post-closure review of the M001–M006 working tree above `5691e546526c9837e0e1b141e596f3a1b7cad5de`. Evidence is repository file and line inspection only; no live harness probe was run and no code changed.

## 1. Purpose and corrective classification

M001–M006 met their recorded fixture acceptance and canonical gate, and their closure records stay intact. A post-closure read-back of the delivered files found defects in four areas:

- operator and contributor documentation that states behaviour the code does not have, and contributor metadata that hides the `mock` feature gate on `tests/integrations_contract.rs`;
- native apply readback that can report a successful OpenCode apply as a mismatch, or confirm malformed Codex/Claude readback output;
- host path and binary resolution that misses Windows executable shims, spawns the wrong VS Code binary, or moves existing-seven macOS config paths; and
- a strict-JSON backup name that can overwrite an earlier backup within one second.

Each corrective pass is a new implementation plan that references the original milestone and closure record, lists each defect, explains why the original verification missed it, and adds regression coverage. No closed plan, closure record, or base roadmap row is amended. All four plans were registered as `ready` (each defect reproduced from the current files, no policy decision outstanding, and no hard dependency between them) and are now `closed`; closure records: `plans/closure/harness-integration/007-status.md` through `010-status.md`. They share `tests/integrations_contract.rs`, `docs/test-inventory.md`, and `docs/integrations.md`; the four corrections landed together and the shared suite counts were re-measured once at closure.

A 2026-12-19 follow-up review of the closed M007–M010 working tree above `933b876` registered M011 (`plans/implementation/harness-integration/011-opencode-missing-target-readback-and-acceptance-evidence.md`) as a new corrective pass for the OpenCode missing-file readback false success and two M009 acceptance-evidence gaps. The M007–M010 plans and closure records are not reopened.

A 2026-12-20 review of the user-facing harness-integration documentation at `d036d0bb5de050f288a973548c187ff8cbc772c8` registered M012 (`plans/implementation/harness-integration/012-user-facing-integration-documentation-truth-and-discoverability.md`) as a new corrective pass for six polish and discoverability gaps: leftover maintainer and research phrasing, ambiguous README scope and readback cells, no end-to-end HTTP recipe, no `integrate list` samples, undocumented binary availability for MiniMax Code/Roo Code/Cline VS Code, and installer semantics repeated across four pages. The M001–M011 plans and closure records are not reopened.

A 2026-12-21 README Quickstart rewrite and isolated real-harness audit of `aeb710f5629f98c8609f8d4b04f59d464d87efce` registered M013 (`plans/implementation/harness-integration/013-harness-quickstart-setup-commands-and-opencode-target-readback.md`) as a new corrective pass for an OpenCode native target-drift readback defect and the README Quickstart's matrix and missing per-harness setup commands. The M001–M012 plans and closure records are not reopened.

## 2. Defects in scope

| # | Severity | Defect | Milestone | Anchor |
|---|---|---|---|---|
| 1 | Medium | `docs/integrations.md` says rendering without `--apply` invokes no harness binary, while OpenClaw and Hermes capability detection runs bounded `--help` probes during preview | M007 | `docs/integrations.md:24`, `src/integrations/plan.rs:159-161` |
| 2 | Medium | `integrations_contract` is `#![cfg(feature = "mock")]` but inventory, dev skill, and architecture docs call it ungated or `None` | M007 | `tests/integrations_contract.rs:1`, `docs/test-inventory.md:55`, `skills/eggsearch-dev/SKILL.md:52`, `architecture/integrations.md:337`, `architecture/testing.md:87` |
| 3 | Low | OpenClaw readback prose says parsed native output is included as detail/warning; the code adds only sanitized probe failure detail, and a mismatched native entry returns `mismatch` immediately | M007 | `architecture/integrations.md:243`, `src/integrations/readback.rs:199-287` |
| 4 | Low | HTTP transport is described as exempt from binary-path validation, but an explicit ephemeral `--executable` is rejected before transport branching | M007 | `architecture/integrations.md:296`, `src/integrations/plan.rs:598-618`, `src/integrations/execute.rs:72` |
| 5 | High | OpenCode native apply on a fresh or strict-JSON target plans v2 readback, the local CLI writes v1 `mcp.eggsearch`, and `strict_readback` reports `mismatch` after a successful mutation | M008 | `src/integrations/plan.rs:315-323,426-441`, `src/integrations/readback.rs:72-125` |
| 6 | Medium | Codex and Claude native readback confirms when a successful command merely contains `eggsearch` anywhere, including malformed output; Codex `--json` output is not parsed | M008 | `src/integrations/readback.rs:127-157`, `docs/integrations.md:105` |
| 7 | Low | The OpenCode readback row promises strict JSON but does not state that a JSONC target reports `unavailable` | M008 | `docs/integrations.md:134`, `src/integrations/readback.rs:72-90` |
| 8 | High | Existing `codegg`, `zed`, and `opencode` macOS paths moved from `dirs::config_dir()` (`~/Library/Application Support`) to `~/.config` | M009 | `git show HEAD:src/integrations/common.rs` `config_path`, `src/integrations/paths.rs:80-91` |
| 9 | High (Windows) | `command_available` and `is_executable` ignore `PATHEXT`, so `.exe`/`.cmd`/`.bat` shims are reported unavailable | M009 | `src/integrations/paths.rs:363-390` |
| 10 | Medium | VS Code advertises `code` or `code-insiders`, but `vscode::command` hardcodes `code`, so apply fails when only `code-insiders` exists | M009 | `src/integrations/registry.rs:210-220`, `src/integrations/vscode.rs:27`, `src/integrations/native.rs:27` |
| 11 | Medium | Strict-JSON backup names have one-second resolution; a second apply in the same second overwrites the first backup | M010 | `src/integrations/json_store.rs:178-230,232-235` |
| 12 | Medium | `docs/integrations.md` retains maintainer and research phrasing in user reference | M012 | `docs/integrations.md:124-127,192,288-290` |
| 13 | Medium | README compact harness rows hide scope and readback qualifiers for Kilo Code, GitHub Copilot CLI, Hermes Agent, and Roo Code | M012 | `README.md:118,121,124,131`; `docs/integrations.md:156,159,162,169,282-291` |
| 14 | Medium | No end-to-end HTTP recipe links server start, client registration, and managed-service guidance | M012 | `docs/integrations.md:435-437`; `docs/installation.md:164-170`; `docs/service.md` |
| 15 | Medium | `integrate list` has no tabular or `--json` sample output | M012 | `docs/integrations.md:16-19`; `src/commands/integrate.rs:21-42` |
| 16 | Medium | Binary availability semantics for MiniMax Code, Roo Code, and Cline VS Code are undocumented | M012 | `src/integrations/registry.rs:299-307,397-417`; `src/integrations/paths.rs:549-566` |
| 17 | Low | Installer integration semantics repeat across README, installation, deployment, and integrations | M012 | `README.md:31-36`; `docs/installation.md:51-73,127-129,164-170`; `docs/deployment.md:79-87`; `docs/integrations.md:29-52` |
| 18 | High | The `d036d0b` documentation cleanup introduced a test-only Clippy `const_is_empty` error that blocks the canonical gate | M012 | `tests/mcp_schema_slimming.rs:650`; `Makefile` clippy lane |
| 19 | High | OpenCode native apply checks the pre-apply target after the CLI creates `opencode.jsonc`, so a successful real apply exits nonzero with a missing-file mismatch and reports the wrong `config_path` | M013 | `src/integrations/paths.rs:145-150`, `src/integrations/execute.rs:80-94`, `src/integrations/readback.rs:93-116` |
| 20 | High | README Quickstart is long and centers a 27-row harness matrix instead of actionable setup commands for each supported harness, and the mirrored PyPI README duplicates it | M013 | `README.md:55-159`, `bindings/python/PYTHON_README.md:52-165` |
| 21 | Medium | The README guard pins the removed matrix rows and availability note instead of registry-derived setup-command coverage | M013 | `tests/static_guards.rs:4309-4585` |
| 22 | Medium | OpenCode documentation does not state that the target is re-resolved after native apply when the CLI creates a different file | M013 | `docs/integrations.md:134`, `:264-275`, `architecture/integrations.md:243` |

## 3. Milestone status

| Milestone | Primary class | Status | Plan | Dependencies | User-visible exit |
|---|---|---|---|---|---|
| M007 | polish | closed | `plans/implementation/harness-integration/007-documentation-and-test-surface-truth.md` | None. Shares doc/test files; no hard dependency. | Documentation states the real preview-probe, readback, executable, and `mock` feature-gate contracts, with a guard that fails on regression. Closed; closure: `plans/closure/harness-integration/007-status.md`. |
| M008 | invariant | closed | `plans/implementation/harness-integration/008-native-readback-shape-and-malformed-output-truth.md` | None. Shares `readback.rs`/test files; no hard dependency. | A successful OpenCode native apply reads back its actual v1/v2 shape, and malformed Codex/Claude output never reports `confirmed`. Closed; closure: `plans/closure/harness-integration/008-status.md`. |
| M009 | invariant | closed | `plans/implementation/harness-integration/009-host-path-and-binary-resolution-parity.md` | None. Shares path/test/doc files; no hard dependency. | Existing-seven macOS paths stay at the baseline root, Windows shims resolve, and VS Code invokes the binary that availability selected. Closed; closure: `plans/closure/harness-integration/009-status.md`. |
| M010 | invariant | closed | `plans/implementation/harness-integration/010-strict-json-backup-uniqueness.md` | None. | Two applies in one second retain two distinct backups without overwriting the first. Closed; closure: `plans/closure/harness-integration/010-status.md`. |
| M011 | invariant | closed | `plans/implementation/harness-integration/011-opencode-missing-target-readback-and-acceptance-evidence.md` | None. Corrective to M008/M009; shares readback/test/doc files; no hard dependency. | A missing OpenCode target file after apply mismatches with nonzero exit, and M009's `integrate list` and `.bat` acceptance assertions are present. Closed; closure: `plans/closure/harness-integration/011-status.md`. |
| M012 | polish | closed | `plans/implementation/harness-integration/012-user-facing-integration-documentation-truth-and-discoverability.md` | None. All harness-integration predecessors are closed; shares documentation and static-guard files with no hard dependency. | User reference removes maintainer history, README qualifiers match scope-specific behavior, HTTP setup is complete end to end, `integrate list` shows text and JSON samples, availability semantics name `mcode`, `roo-code`, and `cline-vscode`, installer semantics have one owner, the test-only Clippy gate regression in `tests/mcp_schema_slimming.rs` is repaired without lint suppression, and a fail-closed guard prevents recurrence. Closed; closure: `plans/closure/harness-integration/012-status.md`; evidence: `~/eggsearch-evidence/2026-12-20/harness-integration/gate-m012-final.log`. |
| M013 | invariant | closed | `plans/implementation/harness-integration/013-harness-quickstart-setup-commands-and-opencode-target-readback.md` | None. All harness-integration predecessors are closed; shares integration, README, static-guard, and documentation files with no hard dependency. | OpenCode native apply re-resolves its target after the CLI writes `opencode.jsonc` and reports `unavailable` without a false mismatch; README Quickstart drops the harness matrix and shows a tested setup command for every supported harness, with a registry-derived guard. Closed; closure: `plans/closure/harness-integration/013-status.md`; evidence: `~/eggsearch-evidence/2026-12-20/harness-integration/m013/gate-m013-final.log`. |

## 4. Completion definition

This addendum was complete for M007–M010 when they closed on exact candidates with their focused suites, static guards, documentation links, and canonical gate evidence recorded, and no unrun live platform or harness observation was cited as verified. Production scope was limited to `src/integrations/`, `tests/integrations_contract.rs`, `tests/static_guards.rs`, and the integration documentation; no new Node, JSONC/YAML/TOML parser, HTTP, or format-writer dependency was introduced. M011 was registered and closed as a later corrective pass without amending M007–M010 acceptance. M012 was registered and closed on its own completion criteria and closure record without amending M001–M011 acceptance. M013 was registered and closed on its own completion criteria and closure record without amending M001–M012 acceptance; this addendum is closed.
