# M021 Style-Conformance Guard for the Production Tree — Closure Evidence

Status: closed

Source plan: `plans/implementation/repository-hardening/021-style-conformance-guard.md`

Roadmap: `plans/subsystems/repository-hardening-roadmap.md` §M021, and
`plans/implementation/repository-hardening/000-overview-and-sequencing.md` §M021

Implementation: `4b0e669` (M019 and M021). The commit carries both milestones on base `864b89baebd39ec3387dcdce20b650d9d6cb88d7` (`eggsearch 0.4.5`) on `release/v0.4.5`.

Decision authority: no ADR applies; the guard reads the production source tree directly, the way `tests/static_guards.rs` already does.

## What changed

No production code changes. `tests/style_conformance.rs` is the new suite, with five tests and a Rust-aware lexer that strips comments and string literals and excludes test-only code.

- `production_source_carries_no_unfinished_marker` bans `todo!`, `unimplemented!`, and `dbg!` in production `src/`.
- `the_stable_facade_carries_no_documentation_exemption` fails when `src/sdk.rs` re-exempts itself from `missing_docs`.
- `documentation_policy_exemptions_stay_within_their_ratchet` ratchets the tree-wide `missing_docs` exemption count at `MAX_MISSING_DOCS_EXEMPTIONS = 112`.
- `production_style_dimensions_stay_within_their_ratchet` ratchets the production counts at `MAX_UNWRAP_SITES = 257`, `MAX_EXPECT_SITES = 99`, `MAX_PANIC_SITES = 18`, `MAX_INDEX_SITES = 845`, and `MAX_CAST_SITES = 211`. The panic metric counts `panic!` and `unreachable!` macro sites.
- `style_conformance_guard_detects_a_seeded_violation` proves each detector fires on planted source.

Every ceiling equals the count the guard measures on the closing tree.

### The two metric families, disclosed

The guard counts at source level, with a lexer that excludes `#[cfg(test)]` modules. The M018 review measured the same tree with the crate's own clippy invocation. Both figures are recorded here because they are not interchangeable:

| Dimension | Guard's source-level count (the ceiling) | Clippy count, M018 review | Clippy count, closing tree |
|---|---|---|---|
| Panicking index and slice sites | `MAX_INDEX_SITES = 845` subscripts | 403 | 407 (316 indexing + 91 slicing) |
| `unwrap` and `expect` | `MAX_UNWRAP_SITES = 257`, `MAX_EXPECT_SITES = 99` | 111 | 111 (59 unwrap + 52 expect) |
| Truncating, sign-losing, and wrapping casts | `MAX_CAST_SITES = 211` numeric `as` casts | 141 | 122 (103 truncating + 19 sign-losing or wrapping) |
| `missing_docs` exemptions | `MAX_MISSING_DOCS_EXEMPTIONS = 112` | 112 across 32 files | 112 across 31 files |

The clippy column is `cargo clippy --locked --lib --all-features -- -W clippy::indexing_slicing -W clippy::unwrap_used -W clippy::expect_used -W clippy::cast_possible_truncation -W clippy::cast_sign_loss -W clippy::cast_possible_wrap`, counted by warning message. The guard's subscript count includes every bracket that follows an operand, while `clippy::indexing_slicing` reports only subscripts of known slice or array operands; the two numbers are therefore both recorded and not merged. The guard counts casts by `as` conversion to a numeric primitive type, which is wider than the clippy lint set.

## Requirement-to-evidence matrix

| Requirement | Evidence |
|---|---|
| `todo!`, `unimplemented!`, and `dbg!` are banned in production `src/` | `production_source_carries_no_unfinished_marker` in `tests/style_conformance.rs` |
| A `missing_docs` exemption is banned in the stable facade | `the_stable_facade_carries_no_documentation_exemption` in `tests/style_conformance.rs` |
| The tree-wide exemption count is ratcheted | `documentation_policy_exemptions_stay_within_their_ratchet`; 112 measured against 112 ceiling |
| The style dimensions are ratcheted at the measured baseline | `production_style_dimensions_stay_within_their_ratchet`; 257/99/18/845/211 measured against the same ceilings |
| The guard discriminates on a seeded violation | `style_conformance_guard_detects_a_seeded_violation` in `tests/style_conformance.rs` |
| The guard reads production source only | The lexer strips `#[cfg(test)]` modules and test-only files (`tests.rs`, `*_tests.rs`, `test_*`) before counting |
| No production change | The comment-stripped comparison against the baseline lists no diff in the guard's own files beyond the new suite |
| The canonical gate passes | `make check` reports `GATE_EXIT: 0` |

Met by `fn production_source_carries_no_unfinished_marker` in `tests/style_conformance.rs` for the unfinished-marker ban.

Met by `fn the_stable_facade_carries_no_documentation_exemption` in `tests/style_conformance.rs` for the facade exemption ban.

Met by `fn documentation_policy_exemptions_stay_within_their_ratchet` in `tests/style_conformance.rs` for the tree-wide exemption ratchet.

Met by `fn production_style_dimensions_stay_within_their_ratchet` in `tests/style_conformance.rs` for the style dimensions.

Met by `fn style_conformance_guard_detects_a_seeded_violation` in `tests/style_conformance.rs` for the seeded-violation proof.

## Tests and verification

| Check | Result |
|---|---|
| `cargo test --locked --all-features --test style_conformance` | 5 passed, 0 failed |
| `cargo fmt --check` | ok |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | 0 warnings |
| Source-level counts on the closing tree | unwrap 257, expect 99, panic 18, subscripts 845, casts 211, exemptions 112 |
| Clippy restriction-lint counts on the closing tree | 407 index and slice, 111 unwrap and expect, 122 casts |
| `make check` | GATE_EXIT: 0 (log `gate-m017-m022.log`) |

## Retained evidence

`~/eggsearch-evidence/2026-12-22/code-quality/comment-v2/gate-m017-m022.log` carries the canonical gate.

## Known limitations

- The clippy counts on the closing tree differ from the M018 review figures for index and slice sites (407 against 403) and for casts (122 against 141). The guard ratchets the source-level counts and does not depend on the clippy figures.
- The guard measures production files only; a count inside a `#[cfg(test)]` module is not ratcheted.

## Deferred work

- Converting the ratcheted sites, each needing a per-site decision about intended semantics, recorded in the plan's Deferred work section.

## Deviations

The suite carries the M019 facade guard as well, because one file holds both.

The guard's initial `MAX_INDEX_SITES` ceiling was 846; the M022 redundant-conditional removal deleted two subscript expressions, so the measured count is 845 and the ceiling was tightened to 845 in the same change.
