# M021 — Style-conformance guard for the production tree

Status: closed
Date: 2026-12-22
Owner: the production Rust tree under `src/`
Subsystem: Repository security, supply-chain, and maintenance hardening
Planning baseline: `864b89baebd39ec3387dcdce20b650d9d6cb88d7` on `release/v0.4.5` (`eggsearch 0.4.5`)
Registered by: the M018 Rust style-guide conformance review (`plans/implementation/repository-hardening/018-rust-style-guide-conformance-review.md`), which measured the finding.

## Source roadmap and milestone

`plans/subsystems/repository-hardening-roadmap.md` (active). This is M021, in the roadmap's polish and maintenance band, registered by M018.

## Objective

Make the style dimensions that can be checked mechanically actually checked, so that a later change cannot enter the tree silently.

The project gate runs `cargo clippy --locked --all-targets --all-features -- -D warnings`. That enables the default lint groups, which do not include the restriction and pedantic groups. The M018 review measured four style dimensions that the gate therefore does not see at all:

| Dimension | Measured at the baseline |
|---|---|
| Panicking index and slice sites (`clippy::indexing_slicing`) | 403 |
| `unwrap` and `expect` sites (`clippy::unwrap_used`, `clippy::expect_used`) | 111 |
| Truncating casts (`clippy::cast_possible_truncation`) | 122 |
| Sign-losing and wrapping casts (`clippy::cast_sign_loss`, `clippy::cast_possible_wrap`) | 19 |

The counts are large, and a blanket conversion is not this milestone's job: many of the sites document an internal invariant that the compiler already enforces, and converting them mechanically would obscure that. What the milestone does is make the counts a ratchet, so the tree can only move in one direction, and it bans outright the markers that have no place in production code.

## Current implementation evidence

- No `todo!`, `unimplemented!`, or `dbg!` call exists in production `src/` at the baseline, so the ban costs nothing and closes a real gap: the default lint groups do not flag `todo!` or `unimplemented!` in a library.
- Thirty-two files under `src/` re-exempt themselves from the crate's `missing_docs` policy 112 times in total. The stable native facade `src/sdk.rs` was one of them; M019 removes its exemption and documents it. The rest are ratcheted rather than rewritten.
- `println!` and `eprintln!` appear in `src/integrations/execute.rs` and `src/integrations/json_store.rs`. Those are the `integrate` command's rendered output and its diagnostics, which is their purpose; they are exempt by path, not by silence.

## Explicit non-goals

- No blanket rewrite of the panicking sites, the `unwrap` sites, or the casts. The milestone measures and ratchets them; it does not convert them.
- No change to any behaviour, any signature, or any wire shape.
- No new dependency. The guard reads the source tree directly, the way `tests/static_guards.rs` already does.
- No ban on `println!` or `eprintln!` outside the paths that already use them for rendered output.

## Invariants that cannot regress

- The canonical gate passes: `make check` reports `GATE_EXIT: 0`.
- The production counts never rise above the measured baseline.
- The guard fails on a seeded violation and passes on the delivered tree.
- The guard reads production source only; a `#[cfg(test)]` module is not production source.

## Expected production-code changes

None. The milestone adds a guard and the documentation that registers it.

## Expected test changes

- `tests/style_conformance.rs`, a new suite with:
  - a ban on `todo!`, `unimplemented!`, and `dbg!` in production `src/`;
  - a ban on a `missing_docs` exemption in the stable native facade `src/sdk.rs`;
  - a ratchet on the production count of panicking index and slice sites;
  - a ratchet on the production count of `unwrap` and `expect` sites;
  - a ratchet on the production count of truncating, sign-losing, and wrapping casts;
  - a seeded-violation self-check proving each detector fires.
- The counts are measured by a Rust-aware lexer over the production tree, with `#[cfg(test)]` modules excluded, so the guard measures the same thing the review measured.

## Ordered work packages

1. Implement the lexer and the counters.
2. Implement the detectors and the seeded-violation self-check.
3. Set each ratchet ceiling to the measured baseline value.
4. Register the suite in `architecture/test-inventory.md`, `architecture/testing.md`, and the guard index in `architecture/maintenance.md`.
5. Run the canonical gate on the closing tree.

## Verification commands

```bash
cargo test --locked --all-features --test style_conformance
make check
```

## Static guards and documentation updates

- `architecture/maintenance.md` § Guard index gains the style-conformance group.
- `architecture/test-inventory.md` and `architecture/testing.md` record the new suite and its test count.

## Acceptance and stop conditions

- The guard discriminates on a seeded violation.
- The ratchet ceilings equal the measured baseline.
- `make check` passes on the closing tree.

## Required closure evidence

The seeded-violation proof, the measured counts, and the canonical gate log on the closing tree.

## Deferred work

- The conversion of the ratcheted sites. Each conversion needs a per-site decision about the intended semantics, and a conversion in a parser changes behaviour on malformed input.
