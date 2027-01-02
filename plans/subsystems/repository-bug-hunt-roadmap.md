# Repository Bug Hunt — Cross-Subsystem Corrective Workstream

Status: active; M001 closed; M002 closed; M003 closed; M004 closed; M005 closed; M006 active

Date: 2026-12-24

Owner: repository bug-hunt maintainers

Subsystem: repository bug hunt

Planning baseline: `4fa2d35476823217938798a65b463040eb997a5d` on `release/v0.4.5` (`eggsearch 0.4.5`)

Controlling documents: `plans/000-long-term-specification.md` §2 (stable MCP contract), §4 (trust and safety bounds), §6 (distribution and operations), and §9 (verification gates); `plans/001-terminology-and-domain-model.md` §§1 and 3; `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, and 9.

## 1. Purpose

This workstream owns time-boxed bug-interrogation cycles over the existing
`eggsearch` implementation. Each cycle interrogates the repository for concrete
defects, records every confirmed defect in a temporary `bugs.md` scratchpad,
reviews the findings, writes a corrective plan that absorbs the full defect
inventory, deletes `bugs.md`, implements and verifies the corrections, and
commits and pushes the result. Repeat up to fifteen cycles or stop when an
interrogation finds no defects.

The first cycle spans package metadata engines, dependency-file parsers, Rust
local symbol extraction, security applicability and version comparison, and
platform/config/startup/CLI diagnostics. Findings belong to those existing
subsystems; this roadmap only owns the corrective plans and closure records so
closed subsystem plans are never reopened or silently amended.

## 2. Ownership boundary and invariants

- Corrective plans under `plans/implementation/bug-hunt/` own only fixes for
  confirmed defects recorded in that cycle's inventory. They do not change the
  advertised MCP tool surface, tool descriptions, response schema, provider
  routing policy, ranking, fetch safety bounds, or deterministic ID semantics
  unless a finding explicitly requires it and the plan says so.
- Every finding has a source location, a regression test in the owning module
  or an existing behavioral suite, and is traceable from the cycle plan after
  `bugs.md` is deleted.
- Tests stay keyless and network-free; no new dependencies and no production
  `reqwest`.
- Validation enforces the documented safety/resource bounds; parsers report
  explicit partial/unknown outcomes rather than silently dropping or
  misclassifying evidence.
- Planning records stay consistent: plan, roadmap, registry, and closure status
  move together; closure is SHA-specific and requires the canonical gate on the
  final tree.

## 3. Non-goals

- No feature work, refactors unrelated to a confirmed finding, or style-only
  cleanup beyond formatting required by the gate.
- No reopening of closed roadmaps, plans, or closure records; each cycle is a
  new milestone under this roadmap.
- No live-network qualification requirement unless a cycle plan explicitly
  calls for it and retains probe artifacts outside the repository.

## 4. Milestone decomposition and dependencies

| Milestone | Primary class | Status | Plan | Dependencies | User-visible exit |
|---|---|---|---|---|---|
| M001 cycle 1 cross-subsystem defect correctives | invariant | closed | `plans/implementation/bug-hunt/001-cycle-1-cross-subsystem-defect-correctives.md` | None; baseline `4fa2d35` with all prior milestones closed; shares owning modules and tests with closed workstreams without reopening them. | All 31 cycle-1 findings (F1–F31) have fixes and regression tests; focused suites, canonical `make check`, and `planning-consistency` pass on the final tree; closure record, roadmap, and registry are updated and the result is committed and pushed. |
| M002 cycle 2 cross-subsystem defect correctives | invariant | closed | `plans/implementation/bug-hunt/002-cycle-2-cross-subsystem-defect-correctives.md` | M001 closed; baseline `96bc74c`; shares owning modules and tests with closed workstreams without reopening them. | All 21 cycle-2 findings (C2-F1–C2-F21) have fixes and regression tests; focused suites, canonical `make check`, and `planning-consistency` pass on the final tree; closure record, roadmap, and registry are updated and the result is committed and pushed. |
| M003 cycle 3 cross-subsystem defect correctives | invariant | closed | `plans/implementation/bug-hunt/003-cycle-3-cross-subsystem-defect-correctives.md` | M002 closed; baseline `2dbd928`; shares owning modules and tests with closed workstreams without reopening them. | All 38 cycle-3 findings (C3-F1–C3-F38) have fixes and regression tests; focused suites, canonical `make check`, and `planning-consistency` pass on the final tree; closure record, roadmap, and registry are updated and the result is committed and pushed. |
| M004 cycle 4 cross-subsystem defect correctives | invariant | closed | `plans/implementation/bug-hunt/004-cycle-4-cross-subsystem-defect-correctives.md` | M003 closed; baseline `fc20ec1`; shares owning modules and tests with closed workstreams without reopening them. | All 45 cycle-4 findings (C4-F1–C4-F45) have fixes and regression tests; focused suites, canonical `make check`, and `planning-consistency` pass on the final tree; closure record, roadmap, and registry are updated and the result is committed and pushed. |
| M005 cycle 5 cross-subsystem defect correctives | invariant | closed | `plans/implementation/bug-hunt/005-cycle-5-cross-subsystem-defect-correctives.md` | M004 closed; baseline `d5b6b2a`; shares owning modules and tests with closed workstreams without reopening them. | All 38 cycle-5 findings (C5-F1–C5-F38) have fixes and regression tests; focused suites, canonical `make check`, and `planning-consistency` pass on the final tree; closure record, roadmap, and registry are updated and the result is committed and pushed. |
| M006 cycle 6 cross-subsystem defect correctives | invariant | active | `plans/implementation/bug-hunt/006-cycle-6-cross-subsystem-defect-correctives.md` | M005 closed; baseline `05ed020`; shares owning modules and tests with closed workstreams without reopening them. | All six cycle-6 findings (C6-F1–C6-F6) have fixes and regression tests; focused suites, canonical `make check`, and `planning-consistency` pass on the final tree; closure record, roadmap, and registry are updated and the result is committed and pushed. |

## 5. Completion definition

M001 is complete when every finding in its inventory is fixed with regression
coverage, the owning architecture/docs and test inventory are updated, the
canonical gate passes on the exact closing tree with retained evidence, the
closure record maps each finding to its change and test, and the closing commit
is pushed to `release/v0.4.5`. M002 applies the same completion definition to
C2-F1–C2-F21; M003 applies it to C3-F1–C3-F38; M004 applies it to
C4-F1–C4-F45; M005 applies it to C5-F1–C5-F38; M006 applies it to C6-F1–C6-F6. The workstream remains available for further
cycles; it closes only when a cycle interrogation finds no defects or the user
ends the hunt.
