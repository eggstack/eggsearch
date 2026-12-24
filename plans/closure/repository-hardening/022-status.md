# M022 Remove the Redundant Conditional the Comment Sweep Exposed — Closure Evidence

Status: closed

Source plan: `plans/implementation/repository-hardening/022-redundant-conditional-removal.md`

Roadmap: `plans/subsystems/repository-hardening-roadmap.md` §M022, and
`plans/implementation/repository-hardening/000-overview-and-sequencing.md` §M022

Implementation: `bb4a7ee` (M017 and M022). The commit carries both milestones on base `864b89baebd39ec3387dcdce20b650d9d6cb88d7` (`eggsearch 0.4.5`) on `release/v0.4.5`.

Decision authority: no ADR applies; the finding is a lint the project gate already enforces, `clippy::if_same_then_else`.

## What changed

In `src/meta/suggested_fetches.rs` the three path-inference helpers stop materialising the path components as a `Vec<&str>`, and `infer_test_path` stops branching on a value that cannot change the result.

Before, `infer_test_path` read:

```rust
fn infer_test_path(path: &str) -> Option<String> {
    let filename = path.rsplit('/').next()?;
    let components: Vec<&str> = path.split('/').collect();
    if components.len() <= 1 {
        return None;
    }
    let test_in_tests_dir = if components.len() >= 2 {
        let parent = components[components.len() - 2];
        if parent == "src" {
            format!("tests/{filename}")
        } else {
            format!("tests/{filename}")
        }
    } else {
        format!("tests/{filename}")
    };
    Some(test_in_tests_dir)
}
```

After:

```rust
fn infer_test_path(path: &str) -> Option<String> {
    let filename = path.rsplit('/').next()?;
    if !path.contains('/') {
        return None;
    }
    Some(format!("tests/{filename}"))
}
```

`infer_example_path` and `infer_implementation_path` lose their `Vec<&str>` component vector the same way: `if !path.contains('/') { return None; }` replaces `components.len() <= 1`, and the returned path string is unchanged.

Three `Vec<&str>` allocations are removed and no allocation is added.

### Why the conditional was hidden

Clippy does not fire `if_same_then_else` on a conditional whose arms begin with a comment, because the comment may explain an apparent duplication. The two arm comments in `infer_test_path` were that explanation. The M017 sweep deleted them as restatements of the format strings below them, which exposed the redundancy to the lint; the canonical gate on the M017 closing tree failed with `clippy::if_same_then_else` at `src/meta/suggested_fetches.rs:449`. A two-function probe crate, one conditional with a comment at the head of each arm and one without, produced exactly one finding, at the arm without the comment.

## Requirement-to-evidence matrix

| Requirement | Evidence |
|---|---|
| The redundant conditional and the dead `parent` binding are removed | `infer_test_path` in `src/meta/suggested_fetches.rs` now has one `if !path.contains('/')` guard and one `Some(format!("tests/{filename}"))` |
| No inferred path changes | The six helper unit tests pass unchanged: `infer_test_path_from_src`, `infer_test_path_from_nested_src`, `infer_test_path_returns_none_for_single_component`, `infer_example_path_from_src`, `infer_example_path_returns_none_for_single_component`, `infer_implementation_path_from_test` |
| The `Option` contract is unchanged | A path with no `/` still returns `None` from all three helpers |
| Three allocations are removed | Each helper drops its `let components: Vec<&str> = path.split('/').collect();` |
| No `clippy::if_same_then_else` remains | `make check` reports `GATE_EXIT: 0` |

Met by `fn infer_test_path_from_src` and `fn infer_test_path_from_nested_src` in `src/meta/suggested_fetches.rs` for the inferred test path.

Met by `fn infer_test_path_returns_none_for_single_component` in `src/meta/suggested_fetches.rs` for the `Option` contract.

Met by `fn infer_example_path_from_src` and `fn infer_example_path_returns_none_for_single_component` in `src/meta/suggested_fetches.rs` for the example path.

Met by `fn infer_implementation_path_from_test` in `src/meta/suggested_fetches.rs` for the implementation path.

## Tests and verification

| Check | Result |
|---|---|
| `cargo test --locked --all-features --lib suggested_fetches` | all helper unit tests pass |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | 0 warnings, no `if_same_then_else` |
| `cargo fmt --check` | ok |
| `make check` | GATE_EXIT: 0 (log `gate-m017-m022.log`) |

## Retained evidence

`~/eggsearch-evidence/2026-12-22/code-quality/comment-v2/gate-m017-m022.log` carries the canonical gate. The plan records the two-function lint probe and the failing `clippy::if_same_then_else` location on the M017 closing tree.

## Known limitations

- The other conditionals whose arms begin with a comment are not audited; this milestone removes only the one the sweep exposed.

## Deferred work

- A tree-wide audit of comment-led conditionals, recorded in the plan's Deferred work section.

## Deviations

The milestone was registered after the M017 sweep rather than by the M018 review alone, and it shares the M017 commit because the sweep's deletion of the two arm comments is what exposes the lint: a commit carrying M017 without this fix fails the project gate.
