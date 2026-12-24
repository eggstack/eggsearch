# Repository Hardening — Overview and Sequencing

Status: active; M001/M002/M007/M008/M009/M010 closed, M006 superseded by ADR-0014, M012, M013, M014, M015, and M016 closed, M017, M018, M019, M020, M021, and M022 closed

Source roadmap:
`plans/subsystems/repository-hardening-roadmap.md`

Planning baseline: `c49c600b76e690bb1bc52f641554cca6bf79f36f`

## Purpose

This file is the compact handoff sequence for the repository-hardening
workstream. Each numbered plan is independently executable. Do not collapse the
plans into one large change: dependency updates, CI trust, transport feature
changes, process execution, and module decomposition have different failure
modes and should produce separate closure evidence.

## Sequence

| Milestone | Plan | Current status | Hard dependency |
|---|---|---|---|
| M001 | `001-dependency-security-and-policy-gate.md` | closed via M007/M010 | none |
| M002 | `002-ci-release-supply-chain-provenance.md` | closed by M009 | none |
| M003 | `003-rmcp-http-verification-on-eggfetch.md` | closed | none |
| M004 | `004-process-and-unsafe-boundary-hardening.md` | closed through M007 | none |
| M005 | `005-forge-safety-maintenance-decomposition.md` | closed | M004 (closed) |
| M006 | `006-chromiumoxide-zero-reqwest-closure.md` | superseded by ADR-0014 | ADR-0014 § Decision 6 accepts the chromiumoxide reqwest edge; no upstream release required |
| M007 | `007-corrective-closure-evidence-and-process-ratchet.md` | closed via M010 | none; schedule run `38290328560` passed |
| M008 | `008-windows-startup-cross-target-portability-corrective.md` | closed | none; release gate cleared at `44f38ab` (CI `37036453017`, egress `37036467646`, release qualify `37036489273`) |
| M009 | `009-first-tagged-release-provenance-reconciliation.md` | closed | `plans/closure/repository-hardening/009-status.md` |
| M010 | `010-scheduled-security-evidence-reconciliation.md` | closed | `plans/closure/repository-hardening/010-status.md` |
| M012 | `012-repository-markdown-fragment-guard-scope.md` | closed | none |
| M013 | `013-comment-hygiene-and-test-boilerplate-consolidation.md` | closed | none |
| M014 | `014-residual-comment-hygiene-and-test-harness-consolidation.md` | closed | none |
| M017 | `017-minimal-comment-house-style.md` | closed | none |
| M018 | `018-rust-style-guide-conformance-review.md` | closed | none |
| M019 | `019-stable-facade-documentation-contract.md` | closed | none |
| M020 | `020-ratcheted-module-decomposition.md` | closed | none |
| M021 | `021-style-conformance-guard.md` | closed | none |
| M022 | `022-redundant-conditional-removal.md` | closed | none |
| M016 | `016-packaging-and-release-tooling-comment-sweep.md` | closed | none |
| M015 | `015-no-mock-build-parity-and-curated-comment-minimisation.md` | closed | none |

## Execution deviation

M001-M005 were implemented in one coordinated source candidate because the
dependency policy gate, package manifests, transport dependency shape, shared
process runner, and static guards cross the planned boundaries. Separate
requirement matrices and closure records preserve milestone-specific evidence.
The follow-up commit only makes the Cargo tree guard independent of CI color.

Post-closure review found two acceptance-evidence defects: M001's scheduled
dependency-security workflow had not actually executed, and M004's static
process/unsafe ratchet was scoped to known migrated files rather than the full
production source tree. M007 corrects those gaps without rewriting the original
closure records.

M001-M004 may be implemented in parallel on separate branches, but their
eventual merge candidates must be rebased/requalified if they touch a shared
manifest, lockfile, CI guard, or maintenance document.

## Merge-order guidance

Prefer M001 first because it establishes the dependency-security gate that will
evaluate subsequent lockfile changes. M002 is logically independent and can
land before or after M001. M003 should land before M006 and should not wait for
chromiumoxide. M004 should land before M005 so forge decomposition does not
happen concurrently with process-helper movement.

A practical serial order is:

```text
M001 -> M002 -> M003 -> M004 -> M005
                         |
                         `---- M006 when upstream dependency becomes available
```

## Shared invariants

Every handoff must preserve:

- ten stable MCP tools and CLI behavior;
- CodeGG wire compatibility;
- default feature behavior and optional browser/PDF/egress capability;
- eggfetch ownership of eggsearch HTTP transport;
- loopback-only Streamable HTTP;
- existing SSRF/redirect/body/deadline policy;
- release target and 16-asset contract;
- exact-candidate closure evidence.

## Closure rule

Each milestone receives its own closure record under:

`plans/closure/repository-hardening/NNN-status.md`

Do not mark a later milestone closed based on a prior milestone's CI run.
M006 is superseded by ADR-0014 § Decision 6: the chromiumoxide `reqwest` edge is
accepted and guard-bounded, and production source stays reqwest-free. Do not
substitute a permanent local fork; removing the edge remains a deferred
optimization under that ADR.

M007 may proceed immediately. If its code/guard corrections land before the
first real scheduled dependency-security event, close M007 conditionally and
retain that single operational condition; a workflow_dispatch run is wiring
evidence, not scheduled-run evidence.


## Current portability corrective

M008 is closed at `44f38ab`. The `a5f1b0dc` Windows regression is fixed with
green ordinary Windows CI (run `37036453017`), seven-target egress
qualification (run `37036467646`), and release-binaries qualification
(run `37036489273`). The next tagged release, including `v0.4.0`, may proceed
to its own exact-candidate qualification.
