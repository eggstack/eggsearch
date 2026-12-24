# M022 — Remove the redundant conditional the comment sweep exposed

Status: closed
Date: 2026-12-22
Owner: `src/meta/suggested_fetches.rs`
Subsystem: Repository security, supply-chain, and maintenance hardening
Planning baseline: `864b89baebd39ec3387dcdce20b650d9d6cb88d7` on `release/v0.4.5` (`eggsearch 0.4.5`)
Registered by: the M017 comment sweep, which surfaced the finding on the M017 closing tree, under the M018 style-guide conformance review (`plans/implementation/repository-hardening/018-rust-style-guide-conformance-review.md`).

## Source roadmap and milestone

`plans/subsystems/repository-hardening-roadmap.md` (active). This is M022, in the roadmap polish and maintenance band, registered under M018.

## Objective

Remove a redundant conditional and the three path-component allocations that feed it, in the path-inference helpers of `src/meta/suggested_fetches.rs`.

## Current implementation evidence

`src/meta/suggested_fetches.rs` holds three sibling helpers that infer the counterpart path of a source or test file: `infer_test_path`, `infer_example_path`, and `infer_implementation_path`.

At the baseline, `infer_test_path` computed its result through a nested conditional whose two arms were identical:

```rust
let test_in_tests_dir = if components.len() >= 2 {
    let parent = components[components.len() - 2];
    if parent == "src" {
        // src/lib.rs -> tests/lib.rs
        format!("tests/{filename}")
    } else {
        // src/foo/bar.rs -> tests/bar.rs
        format!("tests/{filename}")
    }
} else {
    format!("tests/{filename}")
};
```

Three facts make every branch of that expression redundant:

- The helper returns `None` earlier when the path holds no `/`, so `components.len() >= 2` is already true at the conditional and its `else` arm is unreachable.
- Both arms of the inner conditional format the same string, so the comparison against `src` cannot change the result.
- The `parent` binding exists only to feed that comparison, so it is dead.

The inner conditional was therefore a no-op, the outer conditional was dead code, and the `parent` binding was dead. The crate gate runs `cargo clippy --all-targets --all-features -- -D warnings`, and clippy does not fire `if_same_then_else` on a conditional whose arms begin with a comment, because the comment may explain an apparent duplication. The two arm comments were exactly that explanation, and the M017 sweep deleted them as restatements of the format strings below them. Removing the comments exposed the redundancy to the lint, and the canonical gate on the M017 closing tree failed with `clippy::if_same_then_else` at `src/meta/suggested_fetches.rs:449`.

The exemption was verified against the pinned toolchain rather than assumed: a two-function probe crate in which one conditional has a comment at the head of each arm and the other does not produced one `if_same_then_else` finding, at the arm without the comment.

The three helpers also each materialise a `Vec<&str>` of path components only to read a count that `path.contains` already answers.

## Explicit non-goals

- No change to any inferred path. Every helper returns the same string for every input it accepted before.
- No change to the `Option` contract. A path with no `/` still yields `None`.
- No change to the helper unit tests, which stay exactly as they are.
- No change to the suggestion ranking, the fetch-candidate budget, or any wire shape.
- No audit of the other comment-led conditionals the lint exemption still hides. That is a separate review.

## Invariants that cannot regress

- The canonical gate passes: `make check` reports `GATE_EXIT: 0`.
- `infer_test_path`, `infer_example_path`, and `infer_implementation_path` return the same value for the same input.
- The helper unit tests pass unchanged.
- No allocation is added; three `Vec<&str>` allocations are removed.

## Expected production-code changes

- `src/meta/suggested_fetches.rs`: the three helpers stop materialising the path components as a vector, and `infer_test_path` stops branching on a value that cannot change the result.

## Ordered work packages

1. Replace the component vector in the three helpers with the `contains` test the component count already answered.
2. Remove the redundant nested conditional in `infer_test_path` and the `parent` binding that fed it.
3. Run the canonical gate on the closing tree.

## Verification commands

```bash
make check
cargo test --locked --all-features --test static_guards
```

The helper unit tests are the load-bearing checks: they pin the inferred path for a top-level source file, a nested source file, a single-component path, and the example and implementation counterparts.

## Static guards and documentation updates

None. The guard that covers this file already exists, and the finding is a lint the project gate already enforces.

## Acceptance and stop conditions

- The canonical gate passes with no `clippy::if_same_then_else` finding.
- The helpers return the same values for the same inputs.
- `make check` passes on the closing tree.

Stop and escalate if any inferred path changes, because a changed inferred path is a behavioural change.

## Required closure evidence

The canonical gate log on the closing tree, the before and after bodies of the three helpers, and the helper unit tests passing unchanged.

## Deferred work

- The other conditionals the lint exemption still hides, where an arm begins with a comment. A tree-wide audit of comment-led conditionals is a separate review.
