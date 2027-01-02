# M012 — The Markdown-Fragment Guard Walks the Working Tree, so a Vendored npm README Fails the Repository Gate

Status: closed
Date: 2026-12-09
Owner: the repository's documentation contract guard in `tests/docs_links.rs`, and its scope rule
Subsystem: Repository security, supply-chain, and maintenance hardening
Planning baseline: `1fc478462523793d57a926155d0b7861069eb64f` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-125-g1fc4784`), clean working tree
Predecessor (closed, not reopened): M001 and M010 (the dependency-policy and hygiene ratchets), M007 (closure-evidence and process ratchet). This plan corrects a guard-scope defect those milestones did not cover; it does not reopen them.
Registered by: the 2026-12-09 canonical-gate review of the M037–M041 tree. Evidence: the retained transcript `~/eggsearch-evidence/2026-12-09/corrective-plans/docs-links-guard.txt` and the retained gate log `~/eggsearch-evidence/2026-12-09/gate/make-check-committed-attempt2-vendored-tree-restored.log` (the failure at line 4740).

Why `ready`: the defect is a scope error with a named cause and two exact failures, the remedy has one obvious primary form, and the mutation that proves the guard keeps its teeth is already written as a unit test. No product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/repository-hardening-roadmap.md` (active). This is M012.

## Long-term requirements

- `plans/000-long-term-specification.md` `9: the verification gates are part of the specification; a gate that measures the wrong tree is worse than no gate, because it reports a defect that does not exist.
- `plans/002-long-term-roadmap.md`: the repository's own quality gates are a product of the project and must be reproducible on a clean checkout.
- `plans/003-planning-process.md` ``2.5, 7: retained observations are cited; corrective work is a new plan.

## Applicable ADRs

- ADR-0014 and ADR-0024: not affected. This milestone touches no browser, dependency, or artifact behaviour.
- No ADR governs repository guard scope. The scope rule this plan adopts must be recorded where the other repository-scoped guards can see it.

## Primary class

Polish on the correctness boundary of a verification gate. The gate keeps its subject; it stops measuring a tree the repository does not own.

## Current implementation evidence at `1fc4784`

### A1 — the guard walks the filesystem, not the repository

`tests/docs_links.rs:5` declares `SKIPPED_DIRECTORIES: [&str; 3] = ["bindings", ".git", "target"]`, and `collect_markdown` recurses through every other directory it finds under the crate root (`tests/docs_links.rs:9`, `CARGO_MANIFEST_DIR`). Symlinks are skipped (`:62`), which excludes some vendored trees but not the ones that matter: `.opencode/node_modules` is a real directory full of real files.

`.gitignore:41` ignores `.opencode/` in its entirety. The directory is therefore not part of the repository, and `git ls-files .opencode` returns nothing. It is present on a developer machine because something ran `npm install` there.

### A2 — the failures are in a third-party README, and they are real

On 2026-12-09 the working tree carried a `.opencode/node_modules` tree with thirty vendored READMEs. Two of them, in `zod/README.md`, link to in-file anchors that the file does not define: `[refinements](#refine)` and `[transforms](#transform)`. The absolute form of the same links, `https://zod.dev/api#refinements`, is skipped by the guard's `has_scheme` check (`tests/docs_links.rs:97`), which is why exactly two of the file's links fail.

Reproduced on 2026-12-09 with `cargo test --locked --features mock --test docs_links`:

```text
unresolved in-repository Markdown fragments:
.opencode/node_modules/zod/README.md -> #refine: missing fragment
.opencode/node_modules/zod/README.md -> #transform: missing fragment
```

Six tests pass and one fails; the failing test is `in_repository_markdown_fragments_resolve` (`tests/docs_links.rs:8`). The transcript is retained at `~/eggsearch-evidence/2026-12-09/corrective-plans/docs-links-guard.txt`, and the same failure appears in the retained gate log at line 4740.

### A3 — two repository-scoped guards disagree about what the repository is

`packaging/check-repo-hygiene.sh:20` enumerates `git ls-files` and checks only tracked paths. `tests/docs_links.rs` walks the working tree. Both claim to be repository-scoped, and the stricter one is the wrong one.

The asymmetry has three consequences, and each of them is a defect in its own right:

- **The gate is red on a developer machine and green in CI.** CI performs a clean checkout and runs no `npm` step, so `.opencode/` does not exist there and the guard passes. The failure is invisible to the pipeline that is supposed to catch it.
- **The failure is not actionable.** The remedy a developer reaches for is to delete `.opencode/` or to widen the skip list, neither of which fixes the underlying scope error, and both of which make the next occurrence harder to diagnose.
- **The guard's name overclaims.** `in_repository_markdown_fragments_resolve` asserts that *in-repository* fragments resolve, while it inspects any Markdown that happens to be on the disk.

### A4 — the guard's own machinery is sound and must survive the scope change

`tests/docs_links.rs` also holds the fragment machinery as focused unit tests: `matching_fragment_resolves`, `synthetic_broken_fragment_is_reported`, `duplicate_headings_receive_github_style_suffixes`, `punctuation_is_dropped_from_headings`, `fenced_code_fragment_is_ignored`, and `inline_code_fragment_is_ignored`. `synthetic_broken_fragment_is_reported` in particular is the guard's teeth: it proves that a broken fragment in a document *is* detected. A scope change that quietly stops the walk must not take this with it.

## Objective

1. The guard's subject is the repository: it inspects the Markdown the repository tracks, and nothing it does not own.
2. The guard keeps its teeth: a broken in-file fragment in a tracked document still fails, with the file and the fragment named.
3. One scope rule, shared with the other repository-scoped guard, so the two cannot drift apart again.

## Non-goals

- Do not weaken the fragment rules: the heading-slug rules, the fence and inline-code exclusions, and the scheme exclusion stay exactly as they are.
- Do not widen the skip list to hide a real repository defect. The remedy is scope, not a denylist.
- Do not change any tracked document to satisfy the guard; the tracked documents are correct today.
- Do not add a network call, an npm dependency, or a build step to the guard.
- Do not change `packaging/check-repo-hygiene.sh`'s existing rules.

## Options considered

- **Enumerate the tracked Markdown with `git ls-files` (chosen).** It is the same source of truth `packaging/check-repo-hygiene.sh` already uses, so the two guards agree by construction. It is exact: every tracked Markdown file is checked, and nothing else is.
- **Widen the skip list with `node_modules` and other vendored directory names (rejected).** A denylist never ends — the next vendored tree has a different name — and it leaves every other untracked directory in scope. It hides the symptom and keeps the scope error.
- **Skip paths that `git check-ignore` reports (rejected as the primary rule).** It is per-path, it needs a git invocation per candidate file, and it still needs a work tree. It is a reasonable secondary filter, not a definition of the subject.
- **Keep the filesystem walk and require a clean checkout (rejected).** It makes the gate's result depend on the developer's housekeeping, which is the defect itself.

## Invariants that cannot regress

- A broken in-file fragment in a tracked document still fails the guard, and the message names the file and the fragment.
- Every tracked Markdown file is still inspected; the scope change removes files from the subject, it does not add an exemption.
- The six fragment unit tests keep passing unchanged.
- The guard requires no network, no npm, and no build step, and it runs offline like every other test.
- The guard's result does not depend on what is present in the working tree outside the repository.

## Expected production changes

- `tests/docs_links.rs`: the file enumeration changes from a filesystem walk to the repository's tracked-file list, with an explicit fallback when the tree is not a git work tree.
- `tests/docs_links.rs`: a focused test proving that an untracked Markdown file with a broken fragment is out of scope, and one proving that a tracked document with a broken fragment still fails.
- `packaging/check-repo-hygiene.sh` or a shared helper: the scope rule written once, or an explicit statement that both guards use `git ls-files`.
- `architecture/testing.md`: the scope rule stated where the suite-ownership table lives, and a note in `docs/test-inventory.md` if the suite's description changes.

## Migration and compatibility

Test-only. No production behaviour, no schema, no tool surface, and no configuration change. The difference a developer sees is that the gate no longer fails because of a directory the repository does not contain.

## Ordered work packages

1. **WP1 — Inventory the scope.** Record what the guard inspects today (every Markdown file under the crate root except three directory names) and what it should inspect (the tracked Markdown). Record the count of each, and confirm that the tracked set is a strict subset of the walked set.
2. **WP2 — Choose the enumeration.** Adopt `git ls-files` over the repository root, and decide the fallback for a tree that is not a git work tree: a source archive or a vendored copy must not silently pass the guard. The fallback must be explicit and recorded.
3. **WP3 — Implement the scope.** Change the enumeration, keep the fragment rules untouched, and keep the six unit tests passing.
4. **WP4 — Prove both directions.** With the vendored tree present, the guard passes. With a broken fragment injected into a tracked document, the guard fails and names the file and the fragment. Both must be run and recorded.
5. **WP5 — Share the rule.** State the scope rule once, next to the other repository-scoped guard, so the two cannot disagree again.
6. **WP6 — Verify and record.** Run the focused suites and the canonical gate with the vendored tree present; write the closure record and update the registry, the roadmap, and the sequence overview.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test docs_links
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test docs_tool_names
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test docs_provider_inventory
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
RUSTUP_TOOLCHAIN=1.89.0 make check
```

The gate must be run on a host where `.opencode/node_modules` is present. A green run on a clean tree proves nothing about this milestone.

## Static guards and docs to update

- `tests/docs_links.rs` owns the fragment contract and, after this milestone, the scope rule.
- `tests/static_guards.rs` owns the repository-wide guard inventory.
- `packaging/check-repo-hygiene.sh` is the sibling repository-scoped guard and the reference for the scope rule.
- `architecture/testing.md` owns the placement and ownership table for test suites.
- `docs/test-inventory.md` owns the per-suite description.

## Acceptance criteria

1. With `.opencode/node_modules` present in the working tree, `cargo test --locked --features mock --test docs_links` passes, and the retained 2026-12-09 transcript's two failures are gone.
2. With a broken fragment injected into a tracked document, the guard fails and names the file and the fragment. The injection is reverted.
3. Every tracked Markdown file is inspected: the tracked set is a strict subset of the walked set, and the enumeration proves it.
4. The six fragment unit tests pass unchanged.
5. The scope rule is stated once and shared with `packaging/check-repo-hygiene.sh`.
6. A tree that is not a git work tree is handled explicitly: the guard either still runs against a defined file set or fails loudly. It never silently passes.
7. `make check` exits 0 on a host with the vendored tree present, and `packaging/check-repo-hygiene.sh` reports ok.
8. No production source, schema, tool surface, or configuration changes.
9. The closure record, registry row, roadmap row, and sequence-overview row read `closed`.

## Stop conditions

- If the tracked-file enumeration cannot be made to work in an environment the project supports (a source archive without `.git`, a vendored copy), stop and record the fallback rather than shipping a guard that silently stops checking.
- If the scope change would require weakening a fragment rule or skipping a tracked document, stop and record it. The tracked documents are correct today.
- Do not widen the skip list to make the gate pass. That is the rejected remedy.
- Do not delete or move the vendored tree to make the gate pass. The point of the milestone is that the guard's scope does not depend on the tree's contents.

## Required closure evidence

- The WP1 inventory: the walked set and the tracked set, with their counts.
- The WP4 evidence in both directions: the green run with the vendored tree present, and the failing run with the injected fragment, with the reverted state.
- The focused suite results and the `make check` log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/2026-12-09/m012-docs-links/`.
- `plans/closure/repository-hardening/012-status.md`, plus the registry, roadmap, and sequence-overview updates.
