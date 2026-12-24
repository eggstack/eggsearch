# M017 — Minimal comment house style and rustdoc narration reduction

Status: closed
Date: 2026-12-22
Owner: the comment layer of every crate, and the house style that governs it
Subsystem: Repository security, supply-chain, and maintenance hardening
Planning baseline: `864b89baebd39ec3387dcdce20b650d9d6cb88d7` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (closed, not reopened): M015 (no-mock build parity and curated-minimal inline comments) reduced the inline layer from 2,833 to 1,459 lines; M016 swept the packaging and release tooling. This milestone does not reopen M001–M016 and adds no dependency, workflow, or guard-scope change.
Registered by: the 2026-12-22 maintainer request to move the codebase wholesale to minimal inline comments, to stop the append-only comment behaviour that inflates and misleads, and to codify the house style as a guard and a skill.

## Source roadmap and milestone

`plans/subsystems/repository-hardening-roadmap.md` (active). This is M017, in the roadmap's `§3 Polish / maintenance` band.

## Long-term requirements

- `plans/000-long-term-specification.md` `9`: the repository's own gates are part of the specification.
- `plans/002-long-term-roadmap.md`: repository quality gates must be reproducible on a clean checkout.
- `plans/003-planning-process.md` `§2.5, §7`: corrective work is a new plan; retained observations are cited.

## Applicable ADRs

None. This milestone edits comments, one test file, and two documentation surfaces. ADR-0006 and ADR-0031 are unaffected: no engine, parser, provider, browser, artifact, tool-surface, or harness adapter changes, and no producer-owned file is touched.

## Primary class

Polish on the maintainability boundary, with an infrastructure deliverable: the house style for comments becomes an enforced guard rather than a convention.

## Objective

Reduce the comment corpus of the whole codebase to what a reader needs, and make the reduction hold.

Two halves:

1. **Reduction.** Cut the inline `//` layer and the multi-paragraph rustdoc narration across every crate, under a written policy that keeps only what the code does not already say.
2. **Prevention.** Codify the house style in `skills/eggsearch-dev/SKILL.md` and enforce the parts that can be enforced mechanically in a static guard, so a later contributor or agent cannot quietly re-inflate the corpus or append a planning-artifact reference.

## Explicit non-goals

- No change to any executable line. The sweep is comment-only; the code-quality milestone that follows is a separate registered plan.
- No removal of a doc-test example. A fenced block inside a doc comment is executable documentation, not prose.
- No edit to user-facing documentation (`README.md`, `docs/`, `bindings/python/PYTHON_README.md`).
- No edit to `release/eggpack/` or to `.github/workflows/release-eggpack.yml`.
- No edit to the archived evidence fixtures under `plans/closure/**/evidence/`.
- No removal of the one comment a guard anchors on: `src/meta/adapter/repo.rs` — the line comment beginning `// In exact-error mode`. `tests/static_guards.rs::repo_search_local_only_uses_explicit_remote_execution_authority` locates code by that literal text.
- No removal of a comment that states an invariant, a bound, a rationale, a security or trust property, an ordering constraint, an external specification, a producer-provenance fact, or a fact the reader cannot derive from the code.

## Scope

Every `.rs` file in the repository: 481 files across `src/`, `tests/`, `benches/`, `fuzz/`, and `bindings/python/`. The corpus is measured, not estimated:

| Layer | Lines at the baseline |
|---|---|
| Inline `//` whole-line comments | 1,441 |
| Inline `//` trailing comments | 56 |
| Rustdoc `///` | 8,403 |
| Module docs `//!` | 945 |
| Doc blocks of one line | 4,331 blocks |
| Doc blocks of four lines or more | 622 blocks, 3,905 lines |

The one-line doc blocks are terse API documentation and stay. The 622 multi-line blocks hold 41% of the doc corpus in prose that the request identifies as the bloat, and they are the rustdoc half of the reduction.

## Method

The reduction is performed by subagents, not by a script. A script may measure the corpus and partition it; it may not rewrite it. The rationale is the request's own: comments carry judgement, and a mechanical rule cannot tell a stale comment from a load-bearing one.

The corpus is partitioned into shards balanced by comment weight, and each shard is owned by one worker that edits only its own files. The partition is recomputed from the working tree before each wave, so a file that an earlier wave already reduced is never handed to a second worker.

Three files are coordinator-owned and are never handed to a worker: `tests/static_guards.rs`, which anchors on comment text, `tests/comment_house_style.rs`, the guard this milestone adds, and `src/sdk.rs`, which M019 documents.

Files with neither an inline comment nor a multi-line documentation block have nothing to reduce and are not sharded. Every other file in the repository is sharded, including the files whose only comments are single-line API summaries: a worker reads them and confirms that the summary is the contract.

Each worker reads `POLICY.md` in the evidence directory, edits its files, and reports every deleted or changed comment with its original line number.

## Invariants that cannot regress

- The canonical gate passes: `make check` reports `GATE_EXIT: 0`.
- No executable line changes in the reduction half, other than rustfmt canonical reformatting of the constructs the comment deletions shortened. A comment-stripped comparison of the tree against the baseline must show zero code differences beyond the guard and documentation edits this milestone adds, the M019, M020, and M022 implementation milestones, and that reformatting. The reformatting is recorded in the findings section above and repeated in the closure record.
- The protected anchor comment in `src/meta/adapter/repo.rs` is byte-identical.
- Doc-test count and pass count do not decrease.
- The guard this milestone adds fails on a seeded violation and passes on the delivered tree.

## Expected changes

- The inline `//` layer falls sharply; every survivor states something the code does not.
- The 622 multi-line doc blocks are compressed to their informative core, with long module overviews replaced by a one-line pointer to the owning `architecture/` section.
- A new static guard enforces the mechanically checkable house-style rules.
- `skills/eggsearch-dev/SKILL.md` carries the house style, and `architecture/maintenance.md` points at it.

## Ordered work packages

1. Measure the corpus and write the policy.
2. Register this plan, the registry rows, the roadmap section, and the overview row.
3. Run the nine reduction shards.
4. Audit the shards against the policy; restore any rationale a shard removed in error.
5. Add the static guard and prove it discriminates.
6. Write the house style into the skill and the maintenance section.
7. Run the canonical gate on the closing tree.
8. Write the closure record and commit.

## Verification commands

```bash
make check
cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
```

The census is re-run before and after, and the reduction is measured from the retained logs rather than from a summary.

## Static guards and documentation updates

- `tests/comment_house_style.rs` gains the house-style guard, in its own suite rather than in `tests/static_guards.rs`, which is already over four thousand lines. The guard reads every `.rs` file, strips code and strings, and checks the comment layer against the enforceable rules.
- `skills/eggsearch-dev/SKILL.md` § Code Style becomes the owner of the comment house style; `AGENTS.md` and `architecture/maintenance.md` keep a pointer rather than restating the rules.
- `architecture/test-inventory.md` and `architecture/testing.md` record the guard if it lands in a new suite file rather than `tests/static_guards.rs`.

## Acceptance and stop conditions

- The inline and multi-line doc corpus is materially reduced across every shard, with a per-shard before-and-after census.
- The house style is in the skill and enforced by a guard that discriminates on a seeded violation.
- `make check` passes on the closing tree with the gate's own totals.
- No behavioural or performance regression.

Stop and escalate if a shard cannot delete a comment without losing a fact the code does not carry: keep the comment and record it as deferred.

## Required closure evidence

A per-shard census before and after, the retained shard reports, the guard's seeded-violation proof, the canonical gate log on the closing tree, and a comment-stripped comparison of the tree against the baseline.

## Findings from the closing-tree audit

The canonical gate on the closing tree and the comment-stripped comparison against the baseline surfaced four interactions the plan did not anticipate. The plan is still open, so each is recorded here explicitly rather than left implicit.

1. **A public item lost its only documentation.** The sweep deleted the one-line summary on the public constant `WALL_SNIFF_BYTES` in `src/fetch/challenge.rs`, which broke the crate own `#![warn(missing_docs)]` policy and failed the gate with a `missing documentation for a constant` warning. The summary was restored. A tree-wide scan of every changed file then found no other item that lost all of its documentation: the remaining cases are five `pub(crate)` items whose deleted summaries restated their own identifier or their own value, which is exactly what the policy removes.

2. **A guard anchor changed.** `fn timeout_overrides_retain_the_shared_fetch_client` in `tests/static_guards.rs` delimits the region it inspects by searching `src/fetch/client.rs` for the literal `    /// Fetches`. The sweep compressed that summary to `    /// Fetch a URL and extract content.`, and the guard failed with `with_timeout_ms method present`. The original wording was restored and the guard was left unchanged, following the M015 precedent for `src/meta/adapter/repo.rs`: a fail-closed guard is not changed to accommodate a comment edit. The same hazard now applies to `src/fetch/client.rs`, and a future sweep that touches that file must keep that literal or re-anchor the guard on code in the same change.

3. **A historical closure record figures went stale.** `fn closure_records_state_the_line_counts_the_files_have` in `tests/static_guards.rs` holds the line-count figures of two closed records against the current tree. The sweep reduced `src/mcp/server.rs` from 1,185 lines to 1,133 and `src/mcp/server/tests.rs` from 796 to 747, so the figures in `plans/closure/mcp-tool-surface/043-status.md` no longer matched. That record already carries the mechanism: it restates its server-module figure whenever a later milestone changes the file and names the milestone each time. The figures were restated again, naming M017, and no other part of the record changed. M015 avoided the same collision by leaving the two files untouched; M017 scope is every `.rs` file, so the figures move instead.

4. **`cargo fmt` re-collapsed three constructs.** Deleting the comments shortened three constructs past the point where rustfmt canonical form changed. `cargo fmt` re-collapsed a closure body in `src/mcp/tools/repo_fetch.rs`, an empty block in `src/meta/security_search.rs`, and a match arm in `tests/security_applicability_contract.rs`. rustfmt does not change the abstract syntax tree, so the reformatting is semantics-preserving, but it is a code-token change and the invariant below is amended to name it.

5. **The advertised MCP schema pins rustdoc text.** The sweep's reduction of the `///` docs under `src/mcp/tools/**` changed the serialized `tools/list` array that `tests/mcp_schema_slimming.rs` pins byte-for-byte, because schemars turns those docs into the advertised MCP descriptions. The doc lines were restored to their baseline bytes and only the inline `//` layer of that directory keeps the sweep; the doc corpus therefore stays at its baseline size there, and the guard ratchet records the restored narration lines.

## Deferred work

- **Rustdoc one-liners.** 4,331 single-line doc blocks are terse API documentation and are kept. A future milestone may review them; this one does not.
- **Docstrings in the Python and shell tooling.** Covered by M016 for the packaging family and out of scope here.
- **Code quality beyond comments.** The Rust style-guide review is a separate registered milestone, M018.
