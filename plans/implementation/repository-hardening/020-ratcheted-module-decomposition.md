# M020 — Decompose the two ratcheted modules whose next slice is a pure code motion

Status: closed
Date: 2026-12-22
Owner: `src/core/identity.rs` and `src/core/security.rs`
Subsystem: Repository security, supply-chain, and maintenance hardening
Planning baseline: `864b89baebd39ec3387dcdce20b650d9d6cb88d7` on `release/v0.4.5` (`eggsearch 0.4.5`)
Registered by: the M018 Rust style-guide conformance review (`plans/implementation/repository-hardening/018-rust-style-guide-conformance-review.md`), which measured the finding.

## Source roadmap and milestone

`plans/subsystems/repository-hardening-roadmap.md` (active). This is M020, in the roadmap's polish and maintenance band, registered by M018.

## Objective

Execute the next slice that `architecture/maintenance.md` already records for two oversized modules, and take both modules off the size ratchet.

`architecture/maintenance.md` carries a ratchet table for every module above the ordinary 1,600-line / 80 KB ceiling, and every row names the next slice that would bring the module back under the ceiling. Two of those rows name a slice that is pure code motion with no semantic content:

| Module | Recorded next slice |
|---|---|
| `src/core/identity.rs` | Move URL canonicalization into its own module. The table already states that canonicalization and ID semantics must not change when split. |
| `src/core/security.rs` | Move identifier and query-classification helpers into a `security/` submodule. |

## Current implementation evidence

`src/core/identity.rs` holds 1,674 lines against a ratchet ceiling of 1,750. Its URL canonicalization block runs from `canonicalize_url` through `normalize_path` and owns ten functions that no other concern in the file needs.

`src/core/security.rs` holds 1,729 lines against a ratchet ceiling of 1,750. Its identifier block runs from `SecurityIdentifiers` through `build_identifier_list` and owns the identifier regexes, the identifier normalizers, the canonical advisory id, the query-kind classifier, and the identifier list builder.

## Explicit non-goals

- No semantic change. The split is code motion: every function body, every signature, every visibility, and every public path is carried across unchanged.
- No change to canonicalization, to the FNV-1a hasher, to the identifier version prefix, or to any stable identifier.
- No change to the identifier normalization rules, the query-kind classification, or the source-tier classification.
- No flattening of the workflows or the shared primitives. The repository's own rule keeps typed planners and typed builders typed.
- No split of the other fifty ratchet rows. Each carries its own next-slice note and needs its own bounded pass.

## Invariants that cannot regress

- The canonical gate passes: `make check` reports `GATE_EXIT: 0`.
- Every public path is unchanged. `crate::core::identity::canonicalize_url` and every other moved item keep their existing path through a re-export in the parent module.
- The deterministic identifiers are unchanged. The canonical corpus regression and the cross-tool deduplication both depend on them.
- The identifier normalization and classification behaviour is unchanged.
- Both modules end the milestone below the ordinary 1,600-line ceiling and leave the ratchet table.
- The ratchet table in `architecture/maintenance.md` and the ceilings in `tests/static_guards.rs` stay in step with each other, and a row whose ceiling merely lifts the ordinary ceiling leaves both lists once its module is back under the ordinary ceiling. A row whose ceiling is deliberately tighter than the ordinary ceiling stays: it freezes a decomposition that the ordinary ceiling would not protect.

## Expected production-code changes

- `src/core/identity/canonicalize.rs`: the new submodule holding the canonicalization functions.
- `src/core/identity.rs`: the moved block is removed and the submodule is re-exported.
- `src/core/security/identifiers.rs`: the new submodule holding the identifier parsing, normalization, and query-classification helpers.
- `src/core/security.rs`: the moved block is removed and the submodule is re-exported.
- `tests/static_guards.rs` and `architecture/maintenance.md`: the two ratchet rows are removed, and every row whose module has fallen back under the ordinary ceiling through the M017 comment sweep is removed as well, except the rows whose ceiling is deliberately tighter than the ordinary ceiling.

## Scope note — the ratchet rule this milestone applies

The ratchet table carries two kinds of row. A row whose ceiling merely lifts the ordinary 1,600-line / 80 KB ceiling records ordinary-ceiling debt: `src/core/provider.rs`, `src/fetch/span.rs`, and their peers. A row whose ceiling is deliberately tighter records a decomposition the ordinary ceiling would not protect: `src/meta/dispatch/mod.rs` at 100 lines is a facade, `src/meta/dependency_parse/cargo.rs` at 400 lines is one ecosystem per file.

Dropping every row whose module happens to sit under the ordinary ceiling would delete the second kind and hand the tree a set of files that could each grow to 1,600 lines without a guard noticing. This milestone therefore applies the two-kind rule: an ordinary-ceiling debt row leaves the table when its module is back under the ordinary ceiling, and a deliberate sub-ceiling row stays.

The rule is stated here before the milestone runs, not after it, and it is repeated in the closure record.

## Ordered work packages

1. Move the `src/core/identity.rs` canonicalization block into `src/core/identity/canonicalize.rs` and re-export it.
2. Move the `src/core/security.rs` identifier block into `src/core/security/identifiers.rs` and re-export it.
3. Recompute the ratchet table. A row whose ceiling merely lifts the ordinary 1,600-line / 80 KB ceiling leaves `tests/static_guards.rs` and `architecture/maintenance.md` once its module is back under the ordinary ceiling, and the ordinary-ceiling exemption list in `ordinary_module_size_ceiling_enforced` loses the modules that no longer need the exemption. A row whose ceiling is deliberately tighter than the ordinary ceiling stays, because it freezes a decomposition — a facade that must stay a facade, one ecosystem per file — that the ordinary ceiling would not protect.
4. Run the canonical gate on the closing tree.

## Verification commands

```bash
make check
cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
```

The canonical corpus regression and the identity suites are the load-bearing checks for the first move; the security workflow and advisory suites are the load-bearing checks for the second.

## Static guards and documentation updates

- `tests/static_guards.rs` carries the ratchet ceilings; both the guard and `architecture/maintenance.md` are updated together.
- `architecture/maintenance.md` records the new submodules only if they need a ceiling of their own, which they do not.

## Acceptance and stop conditions

- Both modules are under the ordinary 1,600-line ceiling and off the ratchet table.
- Every public path, signature, and identifier is unchanged.
- `make check` passes on the closing tree.
- No behavioural change and no performance regression: the change is code motion.

Stop and escalate if a moved item turns out to need a visibility change, because a visibility change is not code motion.

## Required closure evidence

The canonical gate log on the closing tree, the before and after line counts for both modules, and the identity and security suites passing unchanged.

## Deferred work

- The remaining ratchet rows. Each names its own next slice.
- The `src/fetch/span.rs` and `src/fetch/pdf_stream.rs` panicking-index sites, which the M018 review measured and recorded as a separate finding because a fix there changes behaviour on malformed input.
