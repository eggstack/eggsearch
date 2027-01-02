# M018 — Rust style-guide conformance review

Status: closed
Date: 2026-12-22
Owner: the production Rust tree of `eggsearch` and the style contract that governs it
Subsystem: Repository security, supply-chain, and maintenance hardening
Planning baseline: `864b89baebd39ec3387dcdce20b650d9d6cb88d7` on `release/v0.4.5` (`eggsearch 0.4.5`)
Predecessor (closed, not reopened): M017 reduced the comment corpus and made the comment house style a guard. This milestone does not reopen M001–M017.
Registered by: the 2026-12-22 maintainer request to review the code against the Rust style guide, improve readability and maintainability, register implementation plans for the large items, and then implement them with no behavioural or performance regression.

## Source roadmap and milestone

`plans/subsystems/repository-hardening-roadmap.md` (active). This is M018, in the roadmap's polish and maintenance band.

## Long-term requirements

- `plans/000-long-term-specification.md` `9`: the repository's own gates are part of the specification.
- `plans/002-long-term-roadmap.md`: repository quality gates must be reproducible on a clean checkout.
- `plans/003-planning-process.md` `§2.4, §5`: a handoff milestone is bounded and independently executable.

## Applicable ADRs

None. ADR-0006 (keyless HTML scraping), ADR-0014 (the chromiumoxide `reqwest` edge), ADR-0020 (the canonical tool inventory), ADR-0027 (the default feature set), and ADR-0030 (browser resolution order) are unaffected: no engine, parser, provider, browser, artifact, tool-surface, or feature change.

## Primary class

Polish on the maintainability boundary, with an infrastructure deliverable: the style contract becomes measured, recorded, and partially enforced.

## Objective

Review the production Rust tree against the Rust style guide, and turn the review's large findings into registered plans that are then implemented.

The review is the deliverable of this milestone; the implementations are three separate registered milestones that this milestone registers and that the same effort carries to completion.

## Explicit non-goals

- No behavioural change. Every finding this workstream implements is a pure code motion, a documentation change, or a lint gate.
- No performance regression. Readability never costs performance. Where a candidate change would cost measurable time or memory, it is not made and the finding is recorded as deferred.
- No new dependency.
- No change to the advertised MCP tool surface, the CLI surface, the provider inventory, or any wire format.
- No change to deterministic ID semantics, cache keys, bounded-read policy, or the feature set.
- No blanket conversion of panicking code. The style guide's error-handling chapter is a guide, not a mandate to rewrite every `unwrap`; a panic that documents an internal invariant the compiler already knows is not a defect.

## Current implementation evidence

The production tree is 327 non-test Rust files under `src/` (354 files in total, of which 27 are `#[cfg(test)]` modules or test-only files). The measurements below were taken with the crate's own toolchain and are reproducible.

`cargo clippy --locked --lib --all-features` compiles the library without `cfg(test)`, so the `#[cfg(test)]` modules are excluded and the counts below are production code only. The project gate runs `cargo clippy --all-targets --all-features -- -D warnings`, which enables the default lint groups only; the restriction and pedantic groups below are not part of that gate.

| Style-guide dimension | Measured finding |
|---|---|
| Error handling — `clippy::indexing_slicing` | 312 panicking index sites and 91 panicking slice ranges |
| Error handling — `clippy::unwrap_used`, `clippy::expect_used` | 111 sites |
| Conversions — `clippy::cast_possible_truncation` | 103 sites, plus 19 on pointer-width targets |
| Conversions — `clippy::cast_sign_loss`, `clippy::cast_possible_wrap` | 13 sites, plus 6 on pointer-width targets |
| Modules and layout | 52 modules exceed the ordinary 1,600-line ceiling and carry an explicit ratchet entry with a recorded next slice in `architecture/maintenance.md` |
| Documentation | `src/lib.rs` declares `#![warn(missing_docs)]`, and 32 files under `src/` exempt themselves from it 112 times in total, among them `src/sdk.rs`, the only module with a semver guarantee |

The two hottest files for panicking indexing are `src/fetch/pdf_stream.rs` (58 sites) and `src/fetch/span.rs` (36 sites); together they hold 94 of the 403 panicking index and slice sites. Both parse input that the caller does not control.

The ratchet table in `architecture/maintenance.md` already records the next slice for every oversized module. Two entries name a slice that is a pure code motion with no semantic content:

- `src/core/identity.rs` (1,750 lines) — next slice: move URL canonicalization into its own module; the table already states that canonicalization and ID semantics must not change when split.
- `src/core/security.rs` (1,750 lines) — next slice: move identifier and query-classification helpers into a `security/` submodule.

## Findings registered by this review

| Milestone | Finding | Character |
|---|---|---|
| M019 | The stable native facade `src/sdk.rs` is one of the 32 files that exempt themselves from the crate's own `missing_docs` policy, so the one public surface with a semver guarantee is undocumented. | Documentation contract |
| M020 | Two ratcheted modules carry a recorded next slice that is a pure code motion, and both can leave the ratchet table. | Decomposition |
| M021 | The style dimensions that can be checked mechanically are not checked at all: the crate's gate enables only the default lint groups, so a new `todo!`, a new panicking index in a parser, a new truncating cast, or a new documentation-policy exemption enters silently. | Enforcement |

## Invariants that cannot regress

- The canonical gate passes: `make check` reports `GATE_EXIT: 0`.
- No behavioural change: the MCP tool surface, the CLI surface, the provider inventory, the cache keys, and the deterministic identifiers are byte-identical before and after.
- No performance regression: the split is code motion, so the generated code is unchanged.
- The `orchestration_module_size_ratchet` guard passes with a lower total ceiling and two fewer ratchet rows.
- The ratchet table in `architecture/maintenance.md` names the modules it still governs.

## Ordered work packages

1. Measure the production tree against the style guide and record the findings.
2. Register this plan, the registry rows, the roadmap section, and the overview rows.
3. Register M019, M020, and M021 as separate implementation plans.
4. Implement M019, M020, and M021 in the same effort.
5. Run the canonical gate on the closing tree.
6. Write the closure records for M018, M019, M020, and M021.

## Verification commands

```bash
make check
cargo test --locked --all-features --test style_conformance
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
```

The style measurements are re-run on the closing tree and compared with the table above.

## Acceptance and stop conditions

- Every finding in the table above is either implemented in a registered milestone or recorded as deferred with its reason.
- `make check` passes on the closing tree with the gate's own totals.
- No behavioural or performance regression.

Stop and escalate if a split cannot be made without changing a public path, a deterministic identifier, or a cache key.

## Required closure evidence

The style measurements before and after, the canonical gate log on the closing tree, and a surface comparison proving that the MCP tool surface, the provider inventory, and the deterministic identifiers are unchanged.

## Deferred work

- The remaining panicking index and slice sites outside the two parser modules. A blanket conversion is a behaviour change on malformed input and is a separate, larger decision.
- The remaining truncating and sign-losing casts. A conversion to `From`/`TryFrom` needs a per-site decision about the intended semantics.
- The remaining `unwrap`/`expect` sites. Many document an internal invariant that the compiler already enforces; removing them mechanically would obscure that.
- The other 50 ratchet entries. Each carries its own next-slice note and needs its own bounded pass.
