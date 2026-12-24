# M013 Inline Comment Hygiene, Planning-Artifact Removal, and Test-Boilerplate Consolidation — Closure Evidence

Status: closed

Source plan: `plans/implementation/repository-hardening/013-comment-hygiene-and-test-boilerplate-consolidation.md`

Roadmap: `plans/subsystems/repository-hardening-roadmap.md` §M013, and
`plans/implementation/repository-hardening/000-overview-and-sequencing.md` §M013

Implementation: `f581c91` (M013). The commit carries this milestone alone on base `b3c27985365e92280680e834d044c68b478be952` (`eggsearch 0.4.5`, `v0.4.5-198-gf581c91`) on `release/v0.4.5`.

Decision authority: no ADR governs repository comment hygiene or test-argument construction, so the rule is recorded in the plan and the owning roadmap. ADR-0006, ADR-0014, ADR-0024, and ADR-0031 are unaffected: this milestone changes no engine, parser, provider, browser, artifact, tool surface, or harness adapter.

## What changed

94 files changed, 563 insertions, 2,056 deletions (net −1,493 lines). Of those, 92 files are tracked modifications and 2 are this milestone's new plan and closure records.

### C1 — separator rules removed

510 whole-line comments that were pure decoration — a run of dashes or equals with no text — were deleted. Every section title beside them was retained, so no section lost its heading.

### C2 — planning artifacts removed

114 enumerated rules across 129 comment sites and 33 files removed the reference to a planning record while keeping the comment's explanatory content; where the record reference was the whole comment, the comment was deleted.

Two passes were needed. The first pass applied 77 rules over 92 sites. A re-scan of the closing tree then found a second family of plan-bound comments that the first pass had missed — pipeline step labels (`Phase 1:` through `Phase 11:` in `src/meta/evidence_bundle.rs`), section headings that named a corrective milestone, and module-level regression-provenance lines in seven test files — and a second enumerated pass applied 37 rules over 37 sites.

The one pointer that named an archived plan was redirected to the owning architecture section: `src/core/config.rs` now names `architecture/config.md` and `architecture/config.md` § `[search.routing]` instead of `plans/archive/implementation/agentic-retrieval-integrity/006-intent-aware-provider-routing.md`.

A re-scan of the closing tree finds no comment that binds code to a milestone, phase, workstream, task, journey, or plan record. The planning-shaped words that survive are domain terms: `milestone` is a prerelease stage name in `src/meta/version_compare.rs` (`alpha < beta < milestone < rc < snapshot < release < sp`); `closure` is a Rust closure in `src/process.rs` and a closure record in `tests/static_guards.rs`; `item 0` and `item 1` name entries in a spawn loop; and `the journey` in `tests/provider_routing.rs` names the user journey the test drives, which its own test function name states.

### C3 — narration removed

70 single-line comments that restated the statement below them were deleted after each was read in context.

### C4 — duplicated test arguments collapsed

111 `RepoTarget` literals now keep only the fields that differ from `Default` and take `..Default::default()` for the rest. `src/core/repo_fetch.rs` alone accounts for 16 of them and 172 of the 1,183 lines saved.

At the baseline the tree held 133 `RepoTarget` literals: 113 spelled their fields out one per line with no struct-update tail, and 20 already used `..Default::default()`. Of the 113, 111 were collapsed; the remaining two set every field to a non-default value, so collapsing them would have saved nothing and the transformation left them alone.

The transformation is self-verifying: for each literal it computes the effective field map with defaults filled in, both before and after, and refuses to write when the two maps differ. `RepoTarget` derives `Default` already, so every `None` field it drops is exactly the default and every `String` field it drops is the empty string.

### C5 — one guard pin re-pinned

`src/core/warning/tests.rs` pins the line of the `SearchWarning::new` call that carries the `package_resolution` prefix, so the guard can assert that the call still sits inside its pinned branch. Removing comments from `src/meta/adapter/repo.rs` moved that call from line 367 to line 366, and the pin moved with it.

This is the only changed expression in the milestone. The pin is re-derived from the adapter file by a retained script that refuses to write unless the derived call site is still inside the pinned branch, and the behaviour-change verifier lists the edit as an explicitly declared difference rather than tolerating it silently.

## Requirement-to-evidence matrix

| Requirement | Evidence |
|---|---|
| Separator rules removed without losing a heading | 510 deletions; each touched section retains its title line; verified by reviewing the diff of every changed file |
| Planning references removed, explanatory content kept | 114 enumerated rules over 129 comment sites and 33 files; a re-scan of the closing tree finds no comment binding code to a planning record; the planning-shaped words that survive are domain terms, each named in C2 |
| Narration removed, rationale kept | 70 deletions, each read in context; 12 borderline comments were deliberately kept because they state a bound, an ordering constraint, or a field's meaning that the code does not show (for example the `..Default::default()` semantics of `RepoTarget`, the stable tie-break order in `src/meta/fetch_ranking.rs`, and the `15…40` hex range in `src/meta/local_inventory.rs`) |
| No behaviour change | The behaviour-change verifier compares every changed file under `src/` and `tests/` against the baseline with whole-line comments dropped, and reports 87 files checked, 76 comment-only differences, 10 differences that are only the `RepoTarget` collapse or a rustfmt flattening, 1 declared intentional code edit (the C5 re-pin), and 0 unexplained differences |
| No contract change | The advertised MCP surface, the provider set, the engine set, and the adapter IDs are untouched; `src/mcp/server.rs` and `src/mcp/server/tests.rs` are not in the diff, so the line counts the closure-record guard checks are unchanged |
| Canonical gate | `make check` exits 0; retained log at `~/eggsearch-evidence/2026-12-21/code-quality/comment-hygiene/gate-m013.log` |

Met by `fn production_code_clean` in `tests/static_guards.rs` for the comment-stripping behaviour that keeps the production guards unaffected by comment deletion, and by `fn stated_line_counts` in `tests/static_guards.rs` for the closure-record line-count guard.

## Tests and verification

| Check | Result |
|---|---|
| `cargo fmt --check` | clean |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | no finding |
| `cargo test --locked --all-features --test static_guards` | 92 passed, 0 failed |
| `cargo test --locked --all-features --test integrations_contract` | 24 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_tools --test repo_workflow --test research_workflow --test batch_fetch_retrieval --test corpus_runner --test local_workspace_integration` | 470 passed, 0 failed, 10 ignored |
| `python3 packaging/check-planning-consistency.py` | ok |
| `./packaging/check-repo-hygiene.sh` | ok |
| `make check` | GATE_EXIT: 0 (105 test binaries; 7,327 passed, 0 failed, 32 ignored) |

## Retained evidence

Under `~/eggsearch-evidence/2026-12-21/code-quality/comment-hygiene/`:

- `gate-m013.log` — the canonical gate run on the closing tree.
- `comment_hygiene.py`, `planning_artifacts.py`, `planning_artifacts_residual.py`, `manual_fixes.py`, `remove_narration.py`, `collapse_repo_target.py`, `guard_pin_fix.py` — the transformations, each count-verified. `apply_all.sh` runs them in the order the guard re-pin depends on; run end to end in a disposable checkout of the baseline, it reproduced the delivered `src/` and `tests/` trees exactly.
- `verify_no_behaviour_change.py` — the baseline-to-tree equivalence proof, with the one intentional code edit declared explicitly.
- `census.py`, `quality_analysis.py`, `dup_regions.py`, `narration_candidates.py` — the census and duplication tooling that produced the findings.
- `census.txt` — the before/after comment counts and the per-file diffstat.

## Measurements

| Measure | Before | After |
|---|---|---|
| Inline comment lines in `src/` and `tests/` | 3,399 | 2,819 |
| Rustdoc lines in `src/` and `tests/` | 9,455 | 9,444 |

Both counts are whole-line counts produced by `census.py`: a line is inline when it starts with two slashes and is neither rustdoc nor a module doc, and rustdoc when it starts with three slashes or with the module-doc form. The inline layer is the one this milestone reduced. The rustdoc layer fell by 11 lines, and every one of them is accounted for: six were the module-level regression-provenance lines that named a planning record, and five were the blank separators that delimited those paragraphs. No rustdoc line carrying explanatory content was removed.

## Deferred work

Two engine-level duplications were measured and deliberately not acted on; they are recorded in the plan. `src/meta/engines/github_releases.rs` and `gitea_releases.rs` share a ~45-line release-mapping block, and `src/meta/engines/brave.rs` and `yahoo.rs` share a ~40-line HTML-SERP skeleton. Consolidating either would parameterise engine behaviour that ADR-0006 and the four-outcome scrape contract guard directly, and neither is verifiable without live upstream traffic. The code-duplication-consolidation roadmap that owns this class of work is closed, so re-opening it is a separate decision with its own plan.

## Deviations

The subagent audit that was planned for the parallel code-quality review did not run: every spawned audit child failed with a BYOK provider OAuth error on the model endpoint, three times and then again on a single retry. The review was completed in-session instead, using a census script, a cfg(test)-aware panic census, a normalised-line duplicate-region finder, and a verb-and-token narration shortlister. The findings are reproducible from the retained scripts.
