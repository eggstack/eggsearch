# M014 Residual Comment Hygiene, Planning-Artifact Removal, and Test-Harness Consolidation — Closure Evidence

Status: closed

Source plan: `plans/implementation/repository-hardening/014-residual-comment-hygiene-and-test-harness-consolidation.md`

Roadmap: `plans/subsystems/repository-hardening-roadmap.md` §M014, and
`plans/implementation/repository-hardening/000-overview-and-sequencing.md` §M014

Implementation: `110de41` (M014), with the closure record in `669a902` and the final archived-phase label removal in `2d2b6e5`. The three commits carry this milestone alone on base `b99d76ef7c981700950bedfd52da2124bee285d0` (`eggsearch 0.4.5`) on `release/v0.4.5`.

Decision authority: no ADR governs repository comment hygiene or test-harness construction, so the rule is recorded in the plan and the owning roadmap. ADR-0006, ADR-0014, ADR-0024, and ADR-0031 are unaffected: this milestone changes no engine, parser, provider, browser, artifact, tool surface, or harness adapter.

## What changed

31 files changed, 445 insertions, 410 deletions. Of those, 29 are tracked modifications and 2 are this milestone's new plan and closure records. The source and test changes alone account for 26 files, 81 insertions, and 406 deletions — a net −325 lines. The rest of the insertions are the plan, the closure record, and the registry, roadmap, and overview rows.

### C1 — planning artifacts removed from comments

Ten comment sites lost their reference to a planning record or to a temporary status, and kept their explanatory content:

- `src/meta/planner.rs:403` — the section banner lost `(provisional syntax)`.
- `src/meta/planner.rs:840` — the section banner lost its `Issue 2:` prefix.
- `src/meta/planner.rs:930` — the section banner lost its `Issue 3 & 4:` prefix.
- `src/meta/local/mod.rs` — the module doc no longer promises that future slices will move the sibling `local_*` modules under this directory "preserved via re-exports"; there are no re-exports, and the directory holds only `scan`. Its closing pointer now names the module-ownership table instead of a `007` responsibility map.
- `src/meta/mod.rs:33` — the `local` module facade lost its `(007-D)` plan requirement tag.
- `src/meta/response.rs:27` — the `mode` doc lost its trailing "for now".
- `src/platform.rs:28` — "The phase-6 release target contract" became "The published release target contract"; no document under `architecture/`, `skills/`, `docs/`, or `plans/` defines a phase 6.
- `src/mcp/tools/repo_fetch.rs:208-209` — both lines were deleted. The first claimed the effective host is inferred from owner/repo; `parse_code_host_arg` (`src/mcp/tools/common.rs:943`) returns `Ok(None)` when no host is given and the caller takes `host.unwrap_or(CodeHost::Github)`, so there is no inference. The second called the fallback "for now".
- `tests/provider_routing.rs:3270` — "Journeys 6 and 7 drive the *real* SerpApi and Kagi engines" became "The SerpApi and Kagi journeys drive the *real* engines"; the numbering referred to a journey list outside the tree.

The first census pass found six of the ten sites. The false host-inference claim was already in the plan's evidence when the milestone was registered. An independent audit of the candidate tree, dispatched after the first implementation pass, found the other three: the `(007-D)` tag, the undefined release phase, and the external journey numbering. The census pattern was widened to match those shapes, and the re-run over the baseline then reported nine comment lines bound to a planning record.

A re-scan of the closing tree with the widened pattern finds none.

### C2 — stale comments corrected

- `src/core/security.rs:1414` — `SecurityContext` carried the sentence "A suggested URL for follow-up reading.", which describes `SecuritySuggestedFetch`; that type keeps its own copy at `src/core/security.rs:1538`. The sentence was replaced with a description of `SecurityContext`'s own fields. The type is `pub` under `#![warn(missing_docs)]`, so the doc could not simply be dropped, and no schema fixture or test pins the old description.
- `src/core/provider.rs:1810-1811` — the comment "None of these flags exist in ProviderCapabilities currently" was false; `supports_security_search` exists, at `src/core/provider.rs:216`. The assertion it sat above states the same thing.
- `src/fetch/span.rs:1924` — the banner above `missing_symbol_returns_whole_file` said "Missing symbol returns WholeFileBounded"; the test asserts `result.is_none()`. The banner now says "Missing symbol returns no span".
- `src/meta/local_backend.rs:39-43` — the `SymbolBackend` trait carried a verbatim copy of the `LocalWorkspaceBackend` struct's doc, including "Constructed once at server startup", which is true of the struct and not of the trait. The trait now documents the contract it actually declares; the struct keeps the construction doc.

### C3 — duplicated comment blocks reduced

Six duplicated blocks lost their second copy. The first copy of each pair survives, so no explanation was lost:

| Kept at | Second copy removed from |
|---|---|
| `src/fetch/client.rs:351` | `src/fetch/client.rs:2049` |
| `src/mcp/tools/repo_fetch.rs:447` | `src/mcp/tools/repo_fetch.rs:840` |
| `src/mcp/tools/repo_fetch.rs:461` | `src/mcp/tools/repo_fetch.rs:854` |
| `src/mcp/tools/repo_search.rs:510` | `src/mcp/tools/research_search.rs:352` |
| `src/meta/dispatch/execution.rs:1876` | `src/meta/dispatch/execution.rs:1943` |
| `src/meta/repo_grouping.rs:332` | `src/meta/repo_grouping.rs:438` |

### C4 — narration removed

Eight comments that restated the statement below them were deleted: five in `src/meta/dispatch/execution.rs` (`:53`, `:76`, `:97`, `:109`, `:171`) and three in `src/mcp/tools/repo_fetch.rs` (`:286`, `:472`, `:862`).

The rationale-bearing neighbours were kept, including the concurrency clamp comment, the active-task-identity comment, the pending-queue rotation comment, and the injection clamp comment.

### C5 — plan requirement tags removed from guard messages

Twenty-three assertion messages in `tests/static_guards.rs` named a planning record. Eighteen ended in a plan requirement tag — `(007-B)` five times, `(007-E)` four times, `(007-F)` twice, `(007-G)` five times, and `(007-H)` twice. The tags were removed. Two of them carried additional text inside the tag, `(007-G: intentional domain-specific, not over-deduplicated)`; that explanation was kept as `(intentional domain-specific, not over-deduplicated)`. The remaining five named an archived corrective phase — `(phase 17 boundary: …)` and `(phase 17: …)` and `(phase 17 selective split)` in the reqwest and feature-budget guards, and `(phase 25 outcome B)` and `in the phase 25 base profile` in the egress guards. The phase labels were removed and the descriptive content they carried was kept: the HTTP ownership boundary, `rmcp owns its reqwest transitively`, `selective feature split`, the dynamic-route rule, and `the default base profile`. Nothing outside that file reads any of the labels.

One further string in `tests/provider_request_contract.rs` carried the same shape inside a compression fixture payload, `"eggsearch phase-24 chunked compression regression payload …"`. The label was removed from the payload text. No test pins that payload by length or digest — each assertion compares the decoded bytes against the same function's output — so the change is behaviour-neutral.

### C6 — four dead helpers removed

`src/core/retrieval_status.rs` held four private helpers that had one occurrence in the whole tree each — their own definition — and were kept alive only by an `#[allow(dead_code)]`: `dimension_is_satisfied`, `dimension_is_completed_no_match`, `dimension_is_not_applicable`, and `dimension_is_failed_or_interrupted`. All four were deleted, with their annotations. The sibling `dimension_is_indeterminate` is used at `src/core/retrieval_status.rs:453` and was kept.

`src/core/retrieval_status.rs` now carries no `#[allow(dead_code)]` at all, so its entry was removed from the `compatibility_dead_code_inventory` allow-list. That guard is unchanged in shape and strictly stronger: re-adding an annotation to that file would now fail it. The file's name still appears in the unrelated allow-list of `ordinary_module_size_ceiling_enforced`, where it was correctly left alone.

The other `#[allow(dead_code)]` annotations were each checked and are load-bearing. `src/meta/engines/osv.rs:85` covers a constant that is referenced only from a `convert` helper that is itself referenced only from `#[cfg(test)]` code, so both are dead in a production build.

### C7 — the test harness consolidated

`state_with_default`, `state_with_localhost`, `state_with_mode_off`, and `args_for` were repeated byte-identically in eight integration suites — `tests/provider_routing.rs`, `tests/web_fetch_integration.rs`, `tests/research_workflow.rs`, `tests/repo_workflow.rs`, `tests/security_workflow.rs`, `tests/web_search_integration.rs`, `tests/mcp_tools.rs`, and `tests/evidence_contract.rs`. All four now live in `tests/support/mod.rs`, the shared integration-test harness that ten test suites already import, and the 32 local copies were deleted.

The transformation is self-verifying: each of the four helper bodies was extracted from the baseline of all eight suites and compared with the copy in `tests/support/mod.rs` after normalising only the added `pub(crate)` visibility. All 32 comparisons are equal.

The `mock` gating is unchanged. `args_for` keeps `#[cfg(feature = "mock")]`, and the `WebSearchArgs` import it needs is gated with it. `Mode` moved from a mock-gated import to an unconditional one because `state_with_mode_off`, which is not mock-gated, uses it; `Mode` is not feature-gated in `src/core/config.rs`, so the unconditional import compiles in both configurations. All eight suites already had `use support::*;`, so no call site changed shape.

Four of the removed helpers were unused in at least one suite — `security_workflow.rs` used none of the four — and the suite-local `#![allow(unused_imports, dead_code)]` already covered the imports that became unused.

## Requirement-to-evidence matrix

| Requirement | Evidence |
|---|---|
| Planning references removed, explanatory content kept | 10 enumerated comment sites; a re-scan of the closing tree with the widened census pattern finds 0 comment lines bound to a planning record; the planning-shaped words that survive are domain terms (semver `milestone` ordering in `src/meta/version_compare.rs`, the `closure` prefix on provider-contract tests in `tests/provider_workstream_regression.rs`, and the `journey` prefix on test function names) |
| Stale claims corrected | 4 sites rewritten or deleted; each replacement was checked against the code it describes, including the `parse_code_host_arg` contract and the `SecurityContext` field list |
| Duplicated blocks reduced without losing an explanation | 6 second copies deleted; the first copy of every pair survives, listed in C3 |
| Narration removed, rationale kept | 8 deletions, each read in context; the invariant-bearing comments beside them were kept |
| Guard messages keep their information | 18 tags removed; the two tags that carried an explanation keep that explanation |
| Dead code removed | the four `dimension_is_*` helpers had one occurrence each tree-wide; `src/core/retrieval_status.rs` now has zero `#[allow(dead_code)]`, and the `#[allow(dead_code)]` count in `src/` fell from 37 to 33 |
| Test harness consolidated | 32 deleted local copies; 32 of 32 extracted baseline bodies equal the `tests/support/mod.rs` copies modulo visibility; the `mock` gate on `args_for` and the unconditional use of `Mode` were both checked against the no-mock configuration |
| No behaviour change | the behaviour-change verifier compares every changed file under `src/` and `tests/` against the baseline with whole-line comments dropped, and reports 26 files checked, 14 comment-only differences, and 12 content differences: the 4 dead helpers, the 32 deleted test-helper copies and their 4 additions, the 2 import lines, and the 24 changed message strings. No other semantic difference |
| No contract change | the advertised MCP surface, the provider set, the engine set, and the adapter IDs are untouched; `src/mcp/server.rs` and `src/mcp/server/tests.rs` are not in the diff and still hold 1,185 and 796 lines |
| Canonical gate | `make check` exits 0 on the closing tree; retained log at `~/eggsearch-evidence/2026-12-21/code-quality/residual-hygiene/gate-m014-closing.log`, with the earlier run on the implementation tree at `gate-m014.log` |

Met by `fn state_with_default` in `tests/support/mod.rs` for the shared state helper that now owns the eight copies, and by `fn compatibility_dead_code_inventory` in `tests/static_guards.rs` for the dead-code inventory whose allow-list entry was removed.

Met by `fn production_code_clean` in `tests/static_guards.rs` for the comment-stripping behaviour that keeps the production guards unaffected by comment deletion, and by `fn stated_line_counts` in `tests/static_guards.rs` for the closure-record line-count guard.

Met by `fn ordinary_module_size_ceiling_enforced` in `tests/static_guards.rs` for the module-size guard, which every touched file stays inside.

## Tests and verification

| Check | Result |
|---|---|
| `cargo fmt --check` | clean |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | no finding |
| `cargo test --locked --all-features --test static_guards` | 92 passed, 0 failed |
| `cargo test --locked --features mock --test provider_routing --test web_fetch_integration --test research_workflow --test repo_workflow --test security_workflow --test web_search_integration --test mcp_tools --test evidence_contract` | 761 passed, 0 failed, 1 ignored |
| `python3 packaging/check-planning-consistency.py` | ok |
| `./packaging/check-repo-hygiene.sh` | ok |
| `make check` | GATE_EXIT: 0 (105 test binaries; 7,327 passed, 0 failed, 32 ignored) |

## Retained evidence

Under `~/eggsearch-evidence/2026-12-21/code-quality/residual-hygiene/`:

- `gate-m014-closing.log` — the canonical gate run on the closing tree, the tree that carries this closure record.
- `gate-m014.log` — the canonical gate run on the implementation tree, before the closure record was written.
- `census.py` — the comment, planning-artifact, banner, and duplicate-block census, with the planning pattern widened after the independent audit found three shapes the first pattern missed.
- `census-baseline.txt` and `census-closing.txt` — the before and after measurements, the baseline produced from a `git archive` extract of `b99d76e`.
- `verify_no_behaviour_change.py` — the baseline-to-tree equivalence proof, run with the whole-line comments dropped.

## Measurements

| Measure | Before | After |
|---|---|---|
| Inline comment lines in `src/` and `tests/` | 2,819 | 2,795 |
| Rustdoc lines in `src/` and `tests/` | 8,497 | 8,480 |
| Module-doc lines in `src/` and `tests/` | 947 | 945 |
| Titled section banners | 187 | 187 |
| Comment lines bound to a planning record | 9 | 0 |
| Duplicated comment blocks of two or more lines | 14 | 6 |
| `#[allow(dead_code)]` annotations in `src/` | 37 | 33 |

The counts are whole-line counts produced by `census.py`: a line is inline when it starts with two slashes and is neither rustdoc nor a module doc, and rustdoc when it starts with three slashes or with the module-doc form. The 6 duplicate blocks that remain are the same field documented on distinct public types, plus one duplicated mock-server helper that is recorded as deferred.

## Known limitations

`cargo check --locked --no-default-features` reports one warning, `function sanitize_field is never used` at `src/fetch/client.rs:2351`. It is pre-existing and unrelated: the same warning appears in the M013 gate log at line 2353, and M014 moved the function up by two deleted comment lines. It is not a gate failure, because that target runs without `-D warnings`.

The eight integration suites that now take their helpers from `tests/support/mod.rs` cannot be compiled without the `mock` feature. `src/mcp/progress.rs` gates `ProgressSink::for_test` behind `#[cfg(any(test, feature = "mock"))]`, and `tests/mcp_tools.rs` calls it, so the no-mock build of that suite fails to resolve the method. This is pre-existing and is why the canonical gate compiles only `documents` and `mcp_schema_slimming` without default features; the baseline tree fails the same way. `Mode` and `AppConfig` are not feature-gated in `src/core/config.rs`, so the unconditional `Mode` import that the un-gated `state_with_mode_off` needs is available in every configuration.

## Deferred work

- **Titled banners.** 187 titled banners remain, unchanged. M013 kept section titles deliberately, and flattening the `---` decoration keeps the line count flat, so it is a style change rather than a reduction.
- **Identical rustdoc on distinct types.** Five of the six remaining duplicate blocks document different public types with the same words (`src/core/repo_search.rs:692`, `src/core/research.rs:535`, `src/core/security.rs:1546`; `src/core/fetch.rs:151`, `src/mcp/tools/web_fetch.rs:68`; `src/core/fetch.rs:374`, `src/core/repo_fetch.rs:164`; `src/core/query.rs:89` and `:161`; `src/meta/mock.rs:276` and `:348`). Each type needs its own documentation, so these are kept.
- **A duplicated mock-server helper.** `tests/repo_workflow.rs:5126` and `tests/web_fetch_integration.rs:6715` share a mock-server helper and its doc. Consolidating the helper is a test refactor, not a comment change.
- **Milestone-bound identifiers and fixture directories.** Roughly fifteen test identifiers and three fixture directories are named after milestones. Closed closure records cite `m069_extraction_signal_fixtures_remain_pinned`, `m085_budget_warning_message`, `m085_typed_budget_warning`, and `m087_grouped_payload`, and the fixture directories `tests/fixtures/m010`, `tests/fixtures/m069`, and `tests/fixtures/m077`; renaming a cited name would dangle that evidence. The maintainer scoped identifier renames out of this milestone.
- **Byte-history prose in schema guard messages.** `tests/mcp_schema_slimming.rs` records the byte history of the advertised-schema ceilings in its assertion messages. That history is the reason the ceilings are what they are, and rewriting it is a separate decision.
- **Engine-level duplications.** `src/meta/engines/github_releases.rs` and `gitea_releases.rs` share a release-mapping block that differs only in host, engine id, and item type; `src/meta/engines/brave.rs` and `yahoo.rs` share an HTML-SERP skeleton; `parse_repo_from_query` is byte-identical in `github_releases.rs` and `gitea_releases.rs`. Consolidating either would parameterise engine behaviour that ADR-0006 and the four-outcome scrape contract guard directly, and neither is verifiable without live upstream traffic. The code-duplication-consolidation roadmap that owns this class of work is closed, so re-opening it is a separate decision with its own plan.

## Deviations

The two audits that produced the findings were run by subagents, as the maintainer asked; the census that measured them was run in-session. The first two audit dispatches were sent to a read-only exploration agent, which declined both as audit work and returned no findings; they were re-dispatched to a verification agent and produced the full reports. A third dispatch, after the first implementation pass, reviewed the candidate tree and found the three residual planning artifacts recorded in C1, which the first census pattern had missed.
