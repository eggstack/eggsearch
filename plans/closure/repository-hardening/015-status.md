# M015 No-mock Build Parity and Curated-Minimal Inline Comments — Closure Evidence

Status: closed

Source plan: `plans/implementation/repository-hardening/015-no-mock-build-parity-and-curated-comment-minimisation.md`

Roadmap: `plans/subsystems/repository-hardening-roadmap.md` §M015, and
`plans/implementation/repository-hardening/000-overview-and-sequencing.md` §M015

Implementation: `7af7b24` (M015). The commit carries this milestone alone on base `dd1a06b7aff40c81092471c59b396171ef051623` (`eggsearch 0.4.5`) on `release/v0.4.5`.

Decision authority: no ADR governs feature gating of the mock harness or repository comment hygiene, so the rule is recorded in the plan and the owning roadmap. ADR-0006, ADR-0014, ADR-0024, and ADR-0031 are unaffected: this milestone changes no engine, parser, provider, browser, artifact, tool surface, or harness adapter.

## What changed

115 files changed under `src/`, `tests/`, `fuzz/`, and `benches/`: 39 insertions and 1,791 deletions, a net −1,752 lines. The insertions are the 17 feature attributes of work packages 1 to 3, the two halves of the split import in `tests/snapshot_change.rs`, the three pinned warning call-site line numbers in `src/core/warning/tests.rs`, the code lines of the 14 trailing comments that were removed, and the three match arms in `src/meta/planner.rs` that `cargo fmt` re-collapses once the comment that held their block form is gone. Every other changed line is a comment or a blank line. The plan, this closure record, and the registry, roadmap, and overview rows are counted separately.

### C1 — the `documents`-only helper is gated

`fn sanitize_field` at `src/fetch/client.rs:2338` gained `#[cfg(feature = "documents")]`, matching the `#[cfg(feature = "documents")]` block opened at `src/fetch/client.rs:795` that holds its only call site at `src/fetch/client.rs:913`. Without the `documents` feature the helper is unreachable, and the default-less build reported `function sanitize_field is never used`.

The sibling `fn sanitize_field_parts` at `src/fetch/client.rs:2296` has eight call sites, five of them outside the `documents` block, so it was left ungated.

### C2 — the no-mock build compiles clean

The M014 record described this as one suite failing to compile. The empirical survey was wider: two hard errors and six warnings.

Both hard errors were resolved by gating the calling test rather than by publishing the mock-only surface.

- `tests/mcp_tools.rs:1933` — `E0599: no function or associated item named 'for_test' found for struct 'ProgressSink'`. `fn for_test` is gated `#[cfg(any(test, feature = "mock"))]` at `src/mcp/progress.rs:38`, and the enclosing `mod pagination` at `tests/mcp_tools.rs:1539` was not mock-gated. The import of `ProgressSink` and the single calling test, `fn progress_token_never_changes_the_payload` at `tests/mcp_tools.rs:1925`, are now gated with `#[cfg(feature = "mock")]`. `src/mcp/mod.rs:28` publishes `progress`, so `ProgressSink` was already publicly reachable and `for_test` was the only gated part of it.
- `tests/provider_routing.rs:3871` — `E0433: failed to resolve: could not find 'selection_test' in 'eggsearch'`. `src/lib.rs:65` re-exports `pub use meta::adapter::selection_test_harness as selection_test;` under `#[cfg(feature = "mock")]`, and `src/meta/adapter/mod.rs:407` gates the module on the same feature. The single calling test, `fn intent_routing_never_routes_a_keyword_rejecting_provider` at `tests/provider_routing.rs:3841`, is now gated with `#[cfg(feature = "mock")]`. `src/lib.rs:65-73` is the established pattern for a mock-gated library test-harness surface.

The published API surface did not grow. Making either mock-only surface unconditional would have widened the published API of a production build.

All six warnings were cleared.

- `tests/exa.rs` and `tests/tavily.rs` — `fn engine_req` is never used. Both helpers are called only from `#[cfg(feature = "mock")]` test functions; each helper and its two imports, `std::time::Duration` and `eggsearch::meta::engines::request::EngineSearchRequest`, are now gated with `#[cfg(feature = "mock")]`, and the `use` statements are now gated with the same feature.
- `tests/egress_routing.rs:3` — unused import `std::time::Duration`, used only inside the `#[cfg(feature = "egress")]` block opened at `tests/egress_routing.rs:198`. The import is now gated with `#[cfg(feature = "egress")]`, matching the block that uses it.
- `tests/snapshot_change.rs:5` — unused import `ExtractMode`, used only inside a mock-gated test. The import was split: `ExtractMode` is now gated with `#[cfg(feature = "mock")]`, while `FetchCachePolicy`, `FetchSnapshotRequest`, and `SnapshotCompare` stay unconditional.
- `src/core/warning/prefixes.rs:414-415` — `let mut warnings = vec![` did not need to be mutable. The vec is mutated only by the `#[cfg(feature = "pdf")]` push that follows it, so the binding now carries `#[cfg_attr(not(feature = "pdf"), allow(unused_mut))]`.

`tests/firecrawl_developer.rs` was not in the original survey. Cargo had aborted the remaining test targets after the first hard errors, so its three warnings were hidden; they surfaced only after the errors were fixed. Its `fn engine_req`, `std::time::Duration`, `eggsearch::meta::engines::request::EngineSearchRequest`, `eggsearch::meta::engines::request::RepoScope`, and `eggsearch::meta::MetadataSearchAdapter` are now gated with `#[cfg(feature = "mock")]`, matching the mock-gated tests that use them.

### C3 — the inline comment layer is reduced to its informative core

The whole-tree census counted 2,833 inline comment lines: 1,915 in `src/`, 880 in `tests/`, 33 in `fuzz/`, and 5 in `benches/`. Rustdoc (8,480 lines) and module docs (945 lines) are API documentation rather than inline comments, and both were left untouched.

A written policy governed every deletion. Delete: section banners, rule and separator lines, empty comment lines, narration that restates the statement below it, labels for the next statement or variable, step numbers, comments that duplicate a `///` doc comment on the same item, comments that only name an identifier the code already names, and dead planning notes with no owner and no action. Keep: rationale, invariants and contracts, bounds, security and trust properties, ordering and concurrency constraints, external specifications and ADRs, scope notes, and any fact the reader cannot derive from the code.

The sweep ran as six disjoint file shards so that parallel workers could not contend for the same file.

| Shard | Scope | Deleted | Of | Files changed |
|---|---|---|---|---|
| W1 | `src/core` | 278 | 470 | 25 |
| W2 | `src/meta` top level | 262 | 494 | 23 |
| W3 | `src/meta` adapters and engines | 115 | 432 | 22 |
| W4 | `src/fetch` and `src/mcp` | 193 | 519 | 16 |
| W5 | bench, fuzz, and the first test files | 201 | 478 | 11 |
| W6 | the remaining test files | 325 | 440 | 11 |

1,374 whole-line inline comments were deleted, plus 14 trailing end-of-line comments that only restated the line they sat on. The inline count fell from 2,833 to 1,459.

The parent audit restored every comment that states something the adjacent code does not: the deterministic `BTreeMap` and `BTreeSet` ordering rationale in `src/core/conflict.rs`, the leaf-matching rule in `src/core/code_context.rs`, the explicit-field override rule in `src/core/repo_search.rs`, the tier-application note in `src/fetch/client.rs`, the touch-order rule in `src/fetch/origin.rs`, the budget arithmetic in `src/fetch/render/blocks.rs`, and the comment heads left orphaned in `src/meta/dispatch/execution.rs` and `src/meta/engines/github_releases.rs`.

A second orphan sweep over the closing tree found 29 blocks that had lost their first line. Twenty-six had lost only an empty `//` separator, which leaves the remaining block complete. Three had lost a meaningful line and were restored: the coding-profile built-in list in `src/core/config/tests.rs`, the Gitea and Forgejo capability-audit purpose in `src/core/provider.rs`, and the mixed known-false edge case in `tests/security_applicability_regression.rs`. Two `src/fetch/span.rs` rationales were restored on the same review: the worked example that explains why the `def method` block ends at line 5, and the statement-bounded rule.

One comment survives by design. `src/meta/adapter/repo.rs:64` keeps the line "In exact-error mode, use the error planner for subqueries", because the guard that inspects the package-resolution path anchors on that exact text to delimit the region it reads. Deleting the comment broke that guard, so it was restored and the guard was left unchanged. It is the only guard in the tree that anchors on comment text.

Three pinned line numbers moved with the sweep. `src/core/warning/tests.rs` pins the line of each direct `SearchWarning::new` call in `src/meta/adapter/repo.rs` whose warning prefix has no truthful `WarningCode`, so that the exemption table cannot drift away from the call sites it exempts. The sweep deleted comment lines above the first of those calls, and the three pins moved from 178, 186, and 366 to 176, 184, and 360. The pins are the only changed expression in the tree outside the feature attributes of work packages 1 to 3. The test fails closed on a stale pin, which is how the shift was found.

## Requirement-to-evidence matrix

| Requirement | Evidence |
|---|---|
| The `documents`-only dead helper is resolved | `fn sanitize_field` is gated with the feature that holds its only call site; the default-less build reports no warning |
| The no-mock test build compiles | `cargo check --locked --no-default-features --all-targets` and `cargo test --locked --no-default-features --no-run` both exit 0 with no warning; the two mock-only call sites are gated with `mock`, the egress-only import with `egress`, the `pdf`-only mutation through a `cfg_attr` |
| The published API surface does not grow | `fn for_test` and the `selection_test` re-export stay feature-gated; the gated callers are the test functions, not the library surface |
| Inline comments reduced to their informative core | 1,374 whole-line and 14 trailing comments deleted; the inline count fell from 2,833 to 1,459, with rustdoc unchanged at 8,480 and module docs unchanged at 945 |
| Every surviving comment carries information the code does not | A written policy governed the sweep; the parent audit restored the rationale-bearing comments listed in C3; the orphan sweep restored three more heads and two span rationales |
| No rustdoc or module doc removed | The census counts rustdoc and module docs separately and both are unchanged; `fn production_code_clean` strips comments before it checks the production tree |
| No behaviour change | The comment-stripped comparison of the baseline and the closing tree reports 481 `.rs` files on both sides, no file added or removed, and 21 files with content differences, each accounted for: the 17 intended feature attributes, the two halves of the split import in `tests/snapshot_change.rs`, the three pinned warning call-site line numbers, the 14 trailing-comment removals, and the match-arm reformatting in `src/meta/planner.rs` that `cargo fmt` applies once the comment that held the block form is gone |
| No contract change | The advertised MCP surface, the provider set, the engine set, and the adapter IDs are untouched; `src/mcp/server.rs` and `src/mcp/server/tests.rs` are not in the diff and still hold 1,185 and 796 lines |
| Canonical gate | `make check` exits 0 on the closing tree and again on the pushed tree; retained logs at `~/eggsearch-evidence/2026-12-21/code-quality/minimal-comments/verify-m015.log` and `~/eggsearch-evidence/2026-12-21/code-quality/minimal-comments/gate-m015-pushed.log` |

Met by `fn production_code_clean` in `tests/static_guards.rs` for the comment-stripping behaviour that keeps the production guards unaffected by comment deletion.

Met by `fn repo_search_local_only_uses_explicit_remote_execution_authority` in `tests/static_guards.rs` for the guard whose comment anchor is retained deliberately.

Met by `fn ordinary_module_size_ceiling_enforced` in `tests/static_guards.rs` for the module-size guard, which every touched file stays inside.

Met by `fn closure_records_state_the_line_counts_the_files_have` in `tests/static_guards.rs` for the closure-record line-count guard, which the two untouched MCP files satisfy.

Met by `fn default_features_ship_pdf_and_browser` in `tests/static_guards.rs` for the default-feature guard, which the `pdf` and `egress` gating changes leave intact.

## Tests and verification

| Check | Result |
|---|---|
| `cargo fmt --check` | clean |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | no finding |
| `cargo test --locked --all-features --test static_guards` | 92 passed, 0 failed |
| `cargo test --locked --features mock --test provider_routing --test web_fetch_integration --test web_search_integration --test research_workflow --test repo_workflow --test security_workflow --test mcp_tools --test evidence_contract --test dispatch_fault_injection --test forge_adapter --test corpus_runner --test engine_parse_conformance` | 947 passed, 0 failed, 1 ignored |
| `cargo check --locked --no-default-features --all-targets` | exit 0, no warning |
| `cargo test --locked --no-default-features --no-run` | exit 0, no warning |
| `python3 packaging/check-planning-consistency.py` | ok |
| `./packaging/check-repo-hygiene.sh` | ok |
| `make check` | GATE_EXIT: 0 (105 test targets: 102 integration-suite invocations across 100 distinct suites, 2 unit-test targets, 1 doc-test target; 7,327 passed, 0 failed, 32 ignored) |

## Retained evidence

Under `~/eggsearch-evidence/2026-12-21/code-quality/minimal-comments/`:

- `verify-m015.log` — the verification battery and the canonical gate on the closing tree, with an `EXIT_` marker per step.
- `gate-m015-pushed.log` — the canonical gate re-run on the pushed tree, the audited tree the records name.
- `verify-m015.sh` — the battery itself, so every step can be re-run.
- `POLICY.md` — the comment policy that governed every deletion.
- `classify2.py` — the whole-tree comment classifier that produced the census buckets.
- `shards.py` and `shards.json` — the disjoint six-shard file partition and the per-file comment counts.
- `measure.py` — the before-and-after census and the per-shard deletion counts.
- `verify_equivalence.py` — the baseline-to-tree comment-stripped comparison.
- `deletion_manifest.py`, `audit_context.py`, and `orphan_check.py` — the deleted-line ledger, the risk-flagged review input, and the block-head check.
- `audit-risk.txt` — the risk-flagged deletions with their surrounding context, as the parent audit read them.

The baseline is a `git archive` extract of `dd1a06b` at `/tmp/m015-baseline`.

## Measurements

| Measure | Before | After |
|---|---|---|
| Inline comment lines | 2,833 | 1,459 |
| Rustdoc lines | 8,480 | 8,480 |
| Module-doc lines | 945 | 945 |
| Files holding inline comments | 152 | 132 |
| Trailing end-of-line comments removed | 0 | 14 |

The counts are whole-line counts produced by `measure.py`: a line is inline when it starts with two slashes and is neither rustdoc nor a module doc, and rustdoc when it starts with three slashes or with the module-doc form. The trailing count is the number of baseline lines whose code part survives into the closing tree with its end-of-line comment removed.

## Known limitations

One guard anchors on comment text. `fn repo_search_local_only_uses_explicit_remote_execution_authority` in `tests/static_guards.rs` delimits the region it inspects by searching `src/meta/adapter/repo.rs` for the literal "// In exact-error mode". The sweep deleted that comment and the guard failed with "package resolution end not found"; the comment was restored and the guard was left unchanged. A future sweep that touches `src/meta/adapter/repo.rs` must keep that line, or the guard must be changed to anchor on code in the same change.

The fourteen trailing end-of-line comments that were removed are gone from the tree rather than moved, so a reader who relied on the inline position must now read the neighbouring line.

## Deferred work

- **Rustdoc and module docs.** 8,480 rustdoc lines and 945 module-doc lines are API documentation rather than inline comments. They are out of scope for this milestone.
- **Historical line-number citations.** Comment deletion shifts line numbers inside the files that earlier closure records cite. Those records describe the trees as delivered at their closure and are not rewritten.
- **Identical rustdoc on distinct types.** The remaining duplicated rustdoc blocks document different public types and are kept.
- **Engine-level duplications.** `src/meta/engines/github_releases.rs` and `gitea_releases.rs` share a release-mapping block; `brave.rs` and `yahoo.rs` share an HTML-SERP skeleton; `parse_repo_from_query` is byte-identical in the two release engines. Consolidating either would parameterise engine behaviour that ADR-0006 and the four-outcome scrape contract guard directly, and neither is verifiable without live upstream traffic.
- **A duplicated mock-server helper.** `tests/repo_workflow.rs` and `tests/web_fetch_integration.rs` share a mock-server helper and its doc. Consolidating the helper is a test refactor, not a comment change.

## Deviations

The sweep was planned as six shards dispatched to parallel subagents. Five completed. The sixth, which holds the largest test files, stalled twice without producing an edit, so it was stopped, re-split into four smaller shards, and re-dispatched; the four replacements then stalled as well, producing no edit. That shard was completed in-session instead, from a scripted extraction of every candidate comment line with the code line that follows it, judged against the same written policy and applied by a script that verified each target before deleting it. The 440 lines of that shard were judged individually rather than by bucket, and the raw-string false positive at `tests/repo_workflow.rs` was excluded by inspection before any deletion ran.

Two deviations from the plan as registered. The plan asserted that the diff would contain no changed expression beyond the feature attributes of work packages 1 to 3; the sweep shifted three pinned warning call-site line numbers in `src/core/warning/tests.rs`, which are test-side pins rather than production expressions, and the plan's acceptance condition and expected-changes bullet were corrected to say so before the milestone closed. Separately, the sweep deleted the comment that `fn repo_search_local_only_uses_explicit_remote_execution_authority` anchors on; the guard was left unchanged and the comment restored, because changing a fail-closed guard to accommodate a comment deletion is a larger and riskier change than keeping one informative comment.

The gate figures in this record were corrected once after the first draft. The draft quoted 103 test targets and 7,323 passed, which are the totals of the `cargo test --locked --all-features` step inside the gate; the canonical gate also runs the feature-off parity targets, so the gate itself reports 105 test targets and 7,327 passed. The figures above are the gate's, and the pushed-tree log is the retained evidence.
