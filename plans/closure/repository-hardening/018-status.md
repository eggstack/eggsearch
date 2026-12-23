# M018 Rust Style-Guide Conformance Review — Closure Evidence

Status: closed

Source plan: `plans/implementation/repository-hardening/018-rust-style-guide-conformance-review.md`

Roadmap: `plans/subsystems/repository-hardening-roadmap.md` §M018, and
`plans/implementation/repository-hardening/000-overview-and-sequencing.md` §M018

Implementation: `5222d0a` (M018). The commit carries this milestone on base `864b89baebd39ec3387dcdce20b650d9d6cb88d7` (`eggsearch 0.4.5`) on `release/v0.4.5`.

Decision authority: no ADR applies; the review records measurements and registers implementation plans.

## What changed

The review is the deliverable. It measured the production tree with the crate's own toolchain and registered the findings as separate implementation milestones, all implemented in the same effort:

| Milestone | Finding | Character |
|---|---|---|
| M019 | The stable native facade `src/sdk.rs` exempts itself from the crate's `missing_docs` policy. | Documentation contract |
| M020 | Two ratcheted modules carry a recorded next slice that is pure code motion. | Decomposition |
| M021 | The style dimensions that can be checked mechanically are not checked: the gate enables only the default lint groups. | Enforcement |

M022 was registered later by the M017 comment sweep under this review, for a redundant conditional the sweep exposed.

## Measured findings

Measured with `cargo clippy --locked --lib --all-features`, which compiles the library without `cfg(test)`, so the counts are production code only:

| Style-guide dimension | Measured finding |
|---|---|
| `clippy::indexing_slicing` | 312 panicking index sites and 91 panicking slice ranges |
| `clippy::unwrap_used`, `clippy::expect_used` | 111 sites |
| `clippy::cast_possible_truncation` | 103 sites, plus 19 on pointer-width targets |
| `clippy::cast_sign_loss`, `clippy::cast_possible_wrap` | 13 sites, plus 6 on pointer-width targets |
| Modules and layout | 52 modules exceed the ordinary 1,600-line ceiling and carry a ratchet entry |
| Documentation | `#![warn(missing_docs)]` in `src/lib.rs`; 32 files under `src/` exempt themselves 112 times in total, among them `src/sdk.rs` |

The two files with the most panicking indexing sites are `src/fetch/pdf_stream.rs` (58 sites) and `src/fetch/span.rs` (36 sites).

## What the review changed in the delivered tree

The review itself is a plan and a set of milestones; the code it delivered is the three registered implementation milestones plus M022: M019 documents `src/sdk.rs` and removes its exemption (113 → 112 exemptions, 32 → 31 files), M020 moves URL canonicalization out of `src/core/identity.rs` and the identifier helpers out of `src/core/security.rs` and takes both modules off the size ratchet (53 → 45 rows), M021 adds the `tests/style_conformance.rs` guard, and M022 removes the redundant conditional and three path-component allocations in `src/meta/suggested_fetches.rs`.

The deferred findings are recorded in the plan's Deferred work section: the remaining panicking index and slice sites outside the two parser modules, the remaining casts, the remaining `unwrap` and `expect` sites, and the other 45 ratchet entries.

## Requirement-to-evidence matrix

| Requirement | Evidence |
|---|---|
| The production tree is measured against the Rust style guide | The table above, taken with `cargo clippy --locked --lib --all-features` |
| Large findings are registered as implementation plans | M019, M020, and M021 plans exist and are registered in `plans/registry.md` |
| The registered plans are implemented | M019, M020, M021, and M022 are closed; their closure records are under `plans/closure/repository-hardening/` |
| No behavioural change | The MCP tool surface, the CLI surface, the provider inventory, and the deterministic identifiers are unchanged |
| No performance regression | The change is documentation, code motion, and test-only guards; M022 removes three allocations |
| The canonical gate passes | `make check` reports `GATE_EXIT: 0` |

Met by `fn the_stable_facade_carries_no_documentation_exemption` in `tests/style_conformance.rs` for the facade finding.

Met by `fn orchestration_module_size_ratchet` in `tests/static_guards.rs` for the module-size finding.

Met by `fn production_style_dimensions_stay_within_their_ratchet` in `tests/style_conformance.rs` for the style dimensions.

## Tests and verification

| Check | Result |
|---|---|
| `cargo clippy --locked --lib --all-features` | measurements taken on the closing tree |
| `cargo test --locked --all-features --test style_conformance` | 5 passed, 0 failed |
| `cargo test --locked --all-features --test static_guards` | 92 passed, 0 failed |
| `python3 packaging/check-planning-consistency.py` | planning-consistency: ok |
| `./packaging/check-repo-hygiene.sh` | repo-hygiene: ok |
| `make check` | GATE_EXIT: 0 (log `gate-m017-m022.log`) |

## Retained evidence

`~/eggsearch-evidence/2026-12-22/code-quality/comment-v2/gate-m017-m022.log` carries the canonical gate.

## Known limitations

- The clippy counts on the closing tree differ from the review figures for index and slice sites (407 against 403) and for casts (122 against 141); the guard ratchets source-level counts, which are recorded in the M021 closure record.
- The review's `missing_docs` exemption figure of 112 across 32 files counts the baseline; the guard's count of the baseline is 113 across 32 files, and on the closing tree 112 across 31 files.

## Deferred work

- The remaining panicking index and slice sites, the remaining casts, the remaining `unwrap` and `expect` sites, and the other 45 ratchet entries.

## Deviations

None. The review's three implementation milestones were implemented in the same effort, as the plan states.
