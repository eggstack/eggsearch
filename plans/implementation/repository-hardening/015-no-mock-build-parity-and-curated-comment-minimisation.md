# M015 — No-mock build parity and curated-minimal inline comments

Status: closed
Date: 2026-12-21
Owner: the repository's feature-gating boundary around the `documents`, `mock`, `pdf`, and `egress` features, and the whole-tree inline comment layer
Subsystem: Repository security, supply-chain, and maintenance hardening
Planning baseline: `dd1a06b7aff40c81092471c59b396171ef051623` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (closed, not reopened): M014 (residual comment hygiene, planning-artifact removal, and test-harness consolidation). This milestone adds no dependency, workflow, or guard-scope change; it does not reopen M001–M014.
Registered by: the 2026-12-21 maintainer request to work the two limitations M014 recorded and then to reduce the inline comments to minimal across every crate.

## Source roadmap and milestone

`plans/subsystems/repository-hardening-roadmap.md` (active). This is M015, in the roadmap's `§3 Polish / maintenance` band.

## Long-term requirements

- `plans/000-long-term-specification.md` `9`: the repository's own gates are part of the specification.
- `plans/002-long-term-roadmap.md`: repository quality gates must be reproducible on a clean checkout.
- `plans/003-planning-process.md` `§2.5, §7`: corrective work is a new plan; retained observations are cited.

## Applicable ADRs

None. This milestone touches no dependency, browser, artifact, tool-surface, or transport decision. ADR-0006 (keyless HTML scraping) and ADR-0031 (harness adapter contract) are unaffected: no engine, parser, provider, or harness adapter changes.

## Primary class

Polish on the maintainability boundary, plus a build-hygiene correction. No capability, no invariant change, no new user-visible behaviour.

## Objective

1. Resolve the two limitations the M014 closure record recorded, in full rather than in the narrower scope that record stated.
2. Reduce the inline comment layer of every crate in the repository to a minimal set: every surviving comment must carry information the code itself does not.

## Explicit non-goals

- No change to any MCP tool name, alias, argument, response field, error code, provider, default, `WarningCode`, CLI surface, or adapter ID.
- No change to any engine, parser, or scraper. The four-outcome scrape contract (`results` / explicit empty state / structural break / blocked page) is untouched.
- No change to the public API surface. `ProgressSink::for_test` stays gated, and the `selection_test` re-export stays gated; the suites that need them are gated instead.
- No removal or rewrite of a rustdoc block or module doc. Rustdoc is API documentation, not an inline comment, and is out of scope.
- No removal of a comment that states an invariant, a bound, a rationale, a security or trust property, an ordering or concurrency constraint, an external specification, or a fact the reader cannot derive from the code.
- No new dependency, no new build script, no new guard, no new test harness.
- No edit to a closed M001–M014 plan or closure record.
- No edit to user-facing documentation (`README.md`, `docs/`, `bindings/python/PYTHON_README.md`).

## Current implementation evidence at `dd1a06b`

### A1 — limitation 1: a `documents`-only helper is dead in the default-less build

`cargo check --locked --no-default-features` reports `function sanitize_field is never used` at `src/fetch/client.rs:2351`. The function has exactly one call site, `src/fetch/client.rs:922`, and that call sits inside the `#[cfg(feature = "documents")]` block opened at `src/fetch/client.rs:804`. Without the `documents` feature the helper is unreachable, so the default-less build carries a dead-code warning.

The sibling `sanitize_field_parts` (`src/fetch/client.rs:2310`) is called from eight sites, five of which are outside the `documents` block, so it must not be gated.

### A2 — limitation 2: the no-mock test build does not compile

The M014 closure record stated this as one suite failing to compile. The empirical survey is wider: `cargo test --locked --no-default-features --no-run` and `cargo check --locked --no-default-features --all-targets` both exit 101 with two hard errors and six warnings.

Hard errors:

- `tests/mcp_tools.rs:1935` — `E0599: no function or associated item named 'for_test' found for struct 'ProgressSink'`. `ProgressSink::for_test` is gated `#[cfg(any(test, feature = "mock"))]` at `src/mcp/progress.rs:38`, and the enclosing `mod pagination` at `tests/mcp_tools.rs:1543` is not mock-gated. The only caller in the tree is `progress_token_never_changes_the_payload` at `tests/mcp_tools.rs:1926`.
- `tests/provider_routing.rs:3902` — `E0433: failed to resolve: could not find 'selection_test' in 'eggsearch'`. `src/lib.rs:65` re-exports `pub use meta::adapter::selection_test_harness as selection_test;` under `#[cfg(feature = "mock")]`, and `src/meta/adapter/mod.rs:407` gates the module on the same feature. The only caller is `intent_routing_never_routes_a_keyword_rejecting_provider` at `tests/provider_routing.rs:3872`.

Warnings:

- `src/fetch/client.rs:2351` — `function sanitize_field is never used` (the same defect as A1).
- `tests/exa.rs:15` and `tests/tavily.rs:15` — `function engine_req is never used`. Both helpers are called only from `#[cfg(feature = "mock")]` test functions.
- `tests/egress_routing.rs:2` — `unused import: std::time::Duration`. The import is used only inside the `#[cfg(feature = "egress")] mod egress_feature` block opened at `tests/egress_routing.rs:196`.
- `tests/snapshot_change.rs:5` — `unused import: ExtractMode`. The symbol is used only inside a mock-gated test.
- `src/core/warning/prefixes.rs:414` — `variable does not need to be mutable` on `let mut warnings = vec![`. The vec is mutated only by the `#[cfg(feature = "pdf")]` push that follows it.

The two hard errors are resolved by gating the calling tests, not by making the mock-only surface unconditional. `src/mcp/mod.rs:28` publishes `progress`, so `ProgressSink` is already publicly reachable and `for_test` is the only gated part of it; `src/lib.rs:65-73` is the established pattern for a mock-gated library test-harness surface, and making either unconditional would widen the published API of a production build.

Fourteen test files already use the file-level `#![cfg(feature = "mock")]` pattern: `tests/batch_fetch_retrieval.rs`, `tests/bounded_command.rs`, `tests/corpus_runner.rs`, `tests/dispatch_fault_injection.rs`, `tests/engine_parse_conformance.rs`, `tests/integrations_contract.rs`, `tests/knowledge_delta_brief.rs`, `tests/knowledge_delta_discovery.rs`, `tests/knowledge_delta_quality.rs`, `tests/local_workspace_integration.rs`, `tests/provider_probe_conformance.rs`, `tests/provider_request_contract.rs`, `tests/provider_workstream_regression.rs`, and `tests/structured_local_code_intelligence.rs`.

### A3 — the inline comment layer

A whole-tree census of `.rs` files (`classify2.py`, retained under the evidence directory) counted 2,833 inline comment lines: 1,915 in `src/`, 880 in `tests/`, 33 in `fuzz/`, 5 in `benches/`. `bindings/python/src/lib.rs` and the Python sources under `bindings/python/` hold none. Rustdoc (8,480 lines) and module docs (945 lines) are API documentation and are not inline comments.

The classifier buckets the 2,833 lines as 1,722 rationale-bearing, 501 narration, 395 token-bearing, 187 titled banners, 27 empty comment lines, and 1 `SAFETY` note. A random sample of each bucket shows the buckets are a guide, not a verdict: the narration bucket contains lines that do carry a fact, and the rationale bucket contains plain restatements. Every deletion therefore needs a human judgement, which is why the sweep is dispatched to subagents with a written policy rather than applied as a regex.

Two safety facts bound the sweep:

- `src/mcp/server.rs` and `src/mcp/server/tests.rs`, whose line counts the `closure_records_state_the_line_counts_the_files_have` guard pins at 1,185 and 796 through the `043`/`044` closure records, contain no inline comment at all (`src/mcp/server.rs` holds one module doc). The guard cannot be broken by comment deletion in these two files.
- No guard asserts on comment text, and `production_code_clean` (`tests/static_guards.rs:338`) strips comments before it checks the production tree, so a comment deletion cannot trip a production guard.

## Invariants that cannot regress

- The MCP surface stays at nine advertised tools plus three compatibility aliases.
- No provider, engine, parser, capability flag, or adapter ID changes.
- `src/fetch/**` stays independent of `src/meta/**`; `core <- meta <- mcp <- commands` holds.
- The ordinary-module ceiling (1,600 lines / 80 KB) is not raised; every touched file shrinks or holds.
- `src/mcp/server.rs` and `src/mcp/server/tests.rs` keep their recorded line counts.
- The published API surface does not grow: `ProgressSink::for_test` and the `selection_test` re-export stay feature-gated.
- No new dependency; `deny.toml` and the lockfile are untouched.
- Every comment that states an invariant, bound, rationale, security property, ordering constraint, or external reference survives.
- The `// SAFETY:` note at `src/process.rs:365` survives.

## Expected changes

- **`sanitize_field` gated.** The helper gains `#[cfg(feature = "documents")]`, matching the block its only call site sits in.
- **No-mock build parity.** The two mock-only call sites are gated with the feature that provides them, the two imports that only the mock-gated code needs are gated with it, the `egress`-only import is gated with `egress`, the `ExtractMode` import is gated with `mock`, and the `pdf`-only mutation is gated with `pdf` through a `cfg_attr`.
- **Curated comment sweep.** Every inline comment in every crate is judged; the ones that add nothing beyond the code are deleted, and the ones that state a rationale, a bound, a fact, a constraint, or a reference are kept.
- **No production behaviour change.** No production expression changed. The only non-comment changes are the feature attributes described above and the three pinned warning call-site line numbers in `src/core/warning/tests.rs`, which the comment removal shifted and which the guard that pins them fails closed on.

## Migration and compatibility effects

None. The gated helpers were already unreachable in the configurations where they are now gated, and the mock-gated test functions keep their bodies, their assertions, and their names.

## Ordered work packages

1. **Gate `sanitize_field`.** `src/fetch/client.rs`.
2. **Resolve the two hard errors.** `tests/mcp_tools.rs` and `tests/provider_routing.rs`, by gating the mock-only test code rather than by publishing the mock-only surface.
3. **Clear the remaining no-mock warnings.** `tests/exa.rs`, `tests/tavily.rs`, `tests/egress_routing.rs`, `tests/snapshot_change.rs`, and `src/core/warning/prefixes.rs`.
4. **Curated comment sweep.** Six disjoint file shards, each judged against the written policy, each reporting every deleted line.
5. **Verification.** The no-mock build, a comment-stripped equivalence proof against the baseline, and the canonical gate.
6. **Closure.** The closure record, and the registry, roadmap, and overview rows.

## Verification commands

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo check --locked --no-default-features
RUSTUP_TOOLCHAIN=1.89.0 cargo check --locked --no-default-features --all-targets
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --no-default-features --no-run
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --check
RUSTUP_TOOLCHAIN=1.89.0 cargo clippy --locked --all-targets --all-features -- -D warnings
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Static guards and documentation updates

- No guard is added or removed. `tests/static_guards.rs` keeps its guard set.
- `plans/registry.md`, `plans/subsystems/repository-hardening-roadmap.md`, and `plans/implementation/repository-hardening/000-overview-and-sequencing.md` are updated for the new milestone.
- No user-facing documentation changes: the README, `docs/`, and the Python README mirror are untouched.

## Acceptance and stop conditions

Accepted when, on one candidate tree:

1. `make check` exits 0.
2. `cargo check --locked --no-default-features --all-targets` and `cargo test --locked --no-default-features --no-run` both exit 0 with no warning.
3. `cargo fmt --check` is clean and clippy runs with `-D warnings` and no finding.
4. The inline-comment count falls materially, and the surviving comments are the ones that state information the code does not.
5. The diff contains no changed production expression, and the only changed expressions outside the feature attributes of work packages 1 to 3 are the three pinned warning call-site line numbers in `src/core/warning/tests.rs`.
6. No file exceeds the ordinary-module ceiling, and every touched file is shorter than or equal to its baseline.

Stop conditions: any failure of the gate, any behaviour change detected by the suites, or any evidence that a deleted comment carried a bound, an invariant, or a rationale.

## Required closure evidence

The canonical gate log, the no-mock build log, the before and after comment census, the per-shard deletion manifests, the comment-stripped equivalence proof, and the retained transformation scripts, all under `~/eggsearch-evidence/2026-12-21/code-quality/minimal-comments/`.

## Deferred work

- **Rustdoc and module docs.** 8,480 rustdoc lines and 945 module-doc lines are API documentation rather than inline comments. They are out of scope for this milestone.
- **Historical line-number citations.** Comment deletion shifts line numbers inside the files that earlier closure records cite. Those records describe the trees as delivered at their closure and are not rewritten.
- **Identical rustdoc on distinct types.** The five remaining duplicated rustdoc blocks document different public types and are kept.
- **Engine-level duplications.** `src/meta/engines/github_releases.rs` and `gitea_releases.rs` share a release-mapping block; `brave.rs` and `yahoo.rs` share an HTML-SERP skeleton; `parse_repo_from_query` is byte-identical in the two release engines. Consolidating either would parameterise engine behaviour that ADR-0006 and the four-outcome scrape contract guard directly, and neither is verifiable without live upstream traffic.
- **A duplicated mock-server helper.** `tests/repo_workflow.rs` and `tests/web_fetch_integration.rs` share a mock-server helper and its doc. Consolidating the helper is a test refactor, not a comment change.
