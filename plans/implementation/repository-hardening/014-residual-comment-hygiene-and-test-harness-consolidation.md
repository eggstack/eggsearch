# M014 — Residual Comment Hygiene, Planning-Artifact Removal, and Test-Harness Consolidation

Status: closed
Date: 2026-12-21
Owner: the repository's residual inline-comment layer across `src/` and `tests/`, and the shared integration-test state/argument helpers
Subsystem: Repository security, supply-chain, and maintenance hardening
Planning baseline: `b99d76ef7c981700950bedfd52da2124bee285d0` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (closed, not reopened): M013 (comment hygiene, planning-artifact removal, and test-boilerplate consolidation). This milestone adds no dependency, workflow, or guard-scope change; it does not reopen M001–M013.
Registered by: the 2026-12-21 maintainer-directed repository review, continued from M013. Evidence: `~/eggsearch-evidence/2026-12-21/code-quality/residual-hygiene/`.

Why `closed`: every change is a comment deletion, a comment rewrite that preserves its explanatory content, an assertion-message tag removal, the deletion of four helper functions that had no caller tree-wide, or a test-helper move whose bodies are byte-identical to the copies it replaces. No behaviour, contract, provider, engine, or public surface moves, and the canonical gate passes on the closing tree.

## Source roadmap and milestone

`plans/subsystems/repository-hardening-roadmap.md` (active). This is M014, in the roadmap's `§3 Polish / maintenance` band: "Documentation and ownership maps reconciled with the landed implementation."

## Long-term requirements

- `plans/000-long-term-specification.md` `9`: the repository's own gates are part of the specification.
- `plans/002-long-term-roadmap.md`: repository quality gates must be reproducible on a clean checkout.
- `plans/003-planning-process.md` `§2.5, §7`: corrective work is a new plan; retained observations are cited.

## Applicable ADRs

None. This milestone touches no dependency, browser, artifact, tool-surface, or transport decision. ADR-0006 (keyless HTML scraping) and ADR-0031 (harness adapter contract) are unaffected: no engine, parser, provider, or harness adapter changes.

## Primary class

Polish on the maintainability boundary. No capability, no invariant change, no new user-visible behaviour.

## Objective

Make the tree that M013 left behind easier to maintain, by removing the residue that M013's passes did not reach:

1. Planning artifacts that survived in comments and in guard assertion messages.
2. Comments that state something the code beside them contradicts.
3. Comment blocks duplicated across two call sites.
4. Comments that restate the statement below them.
5. Dead helper functions kept alive by `#[allow(dead_code)]`.
6. Four test helpers repeated byte-identically in eight integration suites.

## Explicit non-goals

- No removal or rewrite of a comment that states an invariant, a protocol quirk, a bound, a correctness trap, or a "why this branch" rationale.
- No removal of a titled section banner. M013 deliberately kept section titles as the navigation structure; flattening them would not lower the comment count.
- No removal of a rustdoc block that documents a distinct public type. Identical field documentation on two different types is not duplication.
- No change to any MCP tool name, alias, argument, response field, error code, provider, default, `WarningCode`, CLI surface, or adapter ID.
- No change to any engine, parser, or scraper. The four-outcome scrape contract (`results` / explicit empty state / structural break / blocked page) is untouched.
- No rename of a milestone-bound identifier or fixture directory. Closed closure records cite some of them, and renaming a cited identifier would dangle that evidence.
- No new dependency, no new build script, no new guard, no new test harness.
- No edit to a closed M001–M013 plan or closure record.
- No edit to user-facing documentation (`README.md`, `docs/`, `bindings/python/PYTHON_README.md`).

## Current implementation evidence at `b99d76e`

A census of whole-line comments across `src/` and `tests/` (retained script `census.py`) found 2,819 inline comment lines, 8,497 rustdoc lines, 947 module-doc lines, 187 titled banners, 9 comment lines bound to a planning record, and 14 comment blocks of two or more lines that appear at more than one site.

### A1 — planning records still bind code to the plan

Nine comment lines name a planning record or a temporary status:

- `src/meta/planner.rs:403` — `// --- GitLab provider queries (provisional syntax) ---`
- `src/meta/planner.rs:840` — `// --- Issue 2: Hint inclusion in generic queries ---`
- `src/meta/planner.rs:930` — `// --- Issue 3 & 4: Provider-specific queries ---`
- `src/meta/local/mod.rs:5` — "future slices will move them under this directory"
- `src/meta/local/mod.rs:28` — "the 007 responsibility map", a pointer to a record that no longer exists under that name
- `src/meta/response.rs:27` — "(always `live_metasearch` for now)"
- `src/meta/mod.rs:33` — "(007-D)", a plan requirement tag on the `local` module facade
- `src/platform.rs:28` — "The phase-6 release target contract", a release phase that no document in `architecture/`, `skills/`, `docs/`, or `plans/` defines
- `tests/provider_routing.rs:3270` — "Journeys 6 and 7", numbering that refers to a journey list outside the tree

A further 23 assertion messages in `tests/static_guards.rs` name a planning record: 18 end in a plan requirement tag (`(007-B)`, `(007-E)`, `(007-F)`, `(007-G)`, `(007-H)`), and 5 name an archived corrective phase (`phase 17`, `phase 25`). Nothing outside that file reads those labels; they are provenance left in the code instead of in the closure record.

The first census pass found six of the nine comment sites. An independent audit of the candidate tree, dispatched after the first implementation pass, found the other three: the plan requirement tag on `src/meta/mod.rs`, the undefined release phase on `src/platform.rs`, and the external journey numbering in `tests/provider_routing.rs`. The census pattern was widened to match those three shapes, and the re-run over the baseline then reported nine.

### A2 — four comments contradict the code beside them

- `src/mcp/tools/repo_fetch.rs:208` claims the effective host is inferred from owner/repo when no host is explicit. `parse_code_host_arg` (`src/mcp/tools/common.rs:943`) returns `Ok(None)` when no host is given, and the caller then takes `host.unwrap_or(CodeHost::Github)`. There is no inference, and the second line of that comment calls the fallback "for now".
- `src/core/security.rs:1414` attaches "A suggested URL for follow-up reading." to `SecurityContext`. That sentence describes `SecuritySuggestedFetch`, which carries its own copy at `src/core/security.rs:1538`. `SecurityContext` is a `pub` type under `#![warn(missing_docs)]`, so the line cannot simply be deleted; it must be replaced with a sentence about `SecurityContext`.
- `src/core/provider.rs:1810` claims "None of these flags exist in ProviderCapabilities currently". `supports_security_search` exists, at `src/core/provider.rs:216`.
- `src/fetch/span.rs:1924` titles a test "Missing symbol returns WholeFileBounded". The test asserts `result.is_none()`.

### A3 — six comment blocks are duplicated verbatim

Two-line blocks that appear twice each: `src/fetch/client.rs` (`:351`, `:2049`), `src/mcp/tools/repo_fetch.rs` (`:450`, `:840` and `:464`, `:854`), `src/mcp/tools/repo_search.rs:510` and `src/mcp/tools/research_search.rs:352`, `src/meta/dispatch/execution.rs` (`:1881`, `:1943`), and `src/meta/repo_grouping.rs` (`:332`, `:438`). The `src/meta/local_backend.rs` trait and struct carry the same five-line doc verbatim, and the trait's copy describes a construction that belongs to the struct.

### A4 — eight comments restate the statement below them

`src/meta/dispatch/execution.rs` (`:53`, `:76`, `:97`, `:109`, `:171`) and `src/mcp/tools/repo_fetch.rs` (`:286`, `:472`, `:862`).

### A5 — four helper functions are dead

`src/core/retrieval_status.rs:647-668` holds `dimension_is_satisfied`, `dimension_is_completed_no_match`, `dimension_is_not_applicable`, and `dimension_is_failed_or_interrupted`. Each has one occurrence in the whole tree — its own definition — and each is kept alive only by an `#[allow(dead_code)]`. The sibling `dimension_is_indeterminate` (`:670`) is used, at `:453`.

The other `#[allow(dead_code)]` annotations were each checked and are load-bearing: `src/meta/engines/osv.rs:85` covers a constant that is referenced only from a `convert` helper that is itself referenced only from `#[cfg(test)]` code, so both are dead in a production build.

### A6 — four test helpers are repeated byte-identically in eight suites

`state_with_default`, `state_with_localhost`, `state_with_mode_off`, and `args_for` appear in `tests/provider_routing.rs`, `tests/web_fetch_integration.rs`, `tests/research_workflow.rs`, `tests/repo_workflow.rs`, `tests/security_workflow.rs`, `tests/web_search_integration.rs`, `tests/mcp_tools.rs`, and `tests/evidence_contract.rs`. Each helper body is byte-identical across all eight files (verified by digest). `tests/support/mod.rs` already exists as the shared integration-test harness and is already imported by ten test files, but does not own these four.

## Invariants that cannot regress

- The MCP surface stays at nine advertised tools plus three compatibility aliases, byte-for-byte identical.
- No provider, engine, parser, capability flag, or adapter ID changes.
- `src/fetch/**` stays independent of `src/meta/**`; `core <- meta <- mcp <- commands` holds.
- The ordinary-module ceiling (1,600 lines / 80 KB) is not raised; every touched file shrinks or holds.
- `src/mcp/server.rs` and `src/mcp/server/tests.rs` keep their recorded line counts.
- No new dependency; `deny.toml` and the lockfile are untouched.
- Every comment that states an invariant, bound, or rationale survives.
- The `mock` feature gate on `args_for` is preserved exactly.

## Expected changes

- **Planning artifacts removed.** Ten comment sites lose their planning or temporary-status reference; the explanatory content of each is kept. Twenty-three assertion messages in `tests/static_guards.rs` lose their plan requirement tags and archived-phase labels, keeping the descriptive content each carried.
- **Stale comments corrected.** Four comments are rewritten to match the code beside them, or removed where the code already says it.
- **Duplicated blocks reduced.** Six duplicated comment blocks lose their second copy; the first copy is kept in each pair.
- **Narration removed.** Eight comments that restate the statement below them are deleted.
- **Dead code removed.** The four unused `dimension_is_*` helpers and their four `#[allow(dead_code)]` annotations are deleted, and the now-empty inventory entry is dropped from the guard's allow-list.
- **Test harness consolidated.** The four repeated helpers move into `tests/support/mod.rs`; the 32 local copies across eight suites are deleted.
- **No production behaviour change.** The diff contains no changed expression, except the deleted dead helpers.

## Migration and compatibility effects

None. There is no data, schema, wire, or CLI change. The moved test helpers keep their exact bodies, their exact `mock` gating, and their exact signatures; the eight suites already import `tests/support/mod.rs`, so no import statement changes shape.

## Ordered work packages

1. **Planning artifacts in comments.** Ten sites across `src/meta/planner.rs`, `src/meta/local/mod.rs`, `src/meta/mod.rs`, `src/meta/response.rs`, `src/platform.rs`, `src/mcp/tools/repo_fetch.rs`, and `tests/provider_routing.rs`.
2. **Stale comments.** Four sites across `src/core/security.rs`, `src/core/provider.rs`, `src/fetch/span.rs`, and `src/meta/local_backend.rs`.
3. **Duplicated comment blocks.** Six pairs across `src/fetch/client.rs`, `src/mcp/tools/repo_fetch.rs`, `src/mcp/tools/research_search.rs`, `src/meta/dispatch/execution.rs`, and `src/meta/repo_grouping.rs`.
4. **Narration.** Eight sites across `src/meta/dispatch/execution.rs` and `src/mcp/tools/repo_fetch.rs`.
5. **Guard-message tags.** Twenty-three assertion messages in `tests/static_guards.rs`.
6. **Dead code.** The four unused `dimension_is_*` helpers, their annotations, and the guard's stale inventory entry.
7. **Test-harness consolidation.** The four helpers move to `tests/support/mod.rs`; the eight suites lose their local copies.
8. **Verification.** Run the canonical gate.

## Verification commands

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --check
RUSTUP_TOOLCHAIN=1.89.0 cargo clippy --locked --all-targets --all-features -- -D warnings
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test provider_routing --test web_fetch_integration --test research_workflow --test repo_workflow --test security_workflow --test web_search_integration --test mcp_tools --test evidence_contract
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Static guards and documentation updates

- No guard is added or removed. `tests/static_guards.rs` keeps its guard set; one inventory entry is removed because the file it named no longer carries any `#[allow(dead_code)]`.
- `plans/registry.md`, `plans/subsystems/repository-hardening-roadmap.md`, and `plans/implementation/repository-hardening/000-overview-and-sequencing.md` are updated for the new milestone.
- No user-facing documentation changes: the README, `docs/`, and the Python README mirror are untouched.

## Acceptance and stop conditions

Accepted when, on one candidate tree:

1. `make check` exits 0.
2. `cargo fmt --check` is clean and clippy runs with `-D warnings` and no finding.
3. The inline-comment count falls, and a re-scan of the closing tree finds no comment that binds code to a milestone, phase, issue number, workstream, task, or plan record.
4. The diff contains no changed expression other than the deletion of the four dead helpers. Every other changed line is a comment, a blank line, an assertion-message string, or a moved test helper whose body is byte-identical to the copy it replaces.
5. No file exceeds the ordinary-module ceiling, and every touched file is shorter than or equal to its baseline.

Stop conditions: any failure of the gate, any behaviour change detected by the suites, or any evidence that a removed comment carried a bound or invariant.

## Required closure evidence

The canonical gate log, the before/after comment census, the per-file diffstat, and the retained transformation scripts, all under `~/eggsearch-evidence/2026-12-21/code-quality/residual-hygiene/`.

## Deferred work

- **Titled banners.** 187 titled banners remain. M013 kept section titles deliberately, and flattening the `---` decoration keeps the line count flat, so it is a style change rather than a reduction.
- **Identical rustdoc on distinct types.** Nine pairs document different public types with the same words (`src/core/repo_search.rs:692`, `src/core/research.rs:535`, `src/core/security.rs:1545`; `src/core/fetch.rs:151`, `src/mcp/tools/web_fetch.rs:68`; `src/core/fetch.rs:374`, `src/core/repo_fetch.rs:164`; `src/core/query.rs:89` and `:161`; `src/meta/mock.rs:276` and `:348`). Each type needs its own documentation, so these are kept.
- **A duplicated mock-server helper.** `tests/repo_workflow.rs:5165` and `tests/web_fetch_integration.rs:6755` share a mock-server helper and its doc. Consolidating the helper is a test refactor, not a comment change.
- **Milestone-bound identifiers and fixture directories.** Roughly fifteen test identifiers and three fixture directories are named after milestones. Closed closure records cite `m069_extraction_signal_fixtures_remain_pinned`, `m085_budget_warning_message`, `m085_typed_budget_warning`, and `m087_grouped_payload`, and the fixture directories `tests/fixtures/m010`, `tests/fixtures/m069`, and `tests/fixtures/m077`; renaming a cited name would dangle that evidence. The maintainer scoped identifier renames out of this milestone.
- **Byte-history prose in schema guard messages.** `tests/mcp_schema_slimming.rs` records the byte history of the advertised-schema ceilings in its assertion messages. That history is the reason the ceilings are what they are, and rewriting it is a separate decision.
- **Engine-level duplications.** `src/meta/engines/github_releases.rs` and `gitea_releases.rs` share a release-mapping block that differs only in host, engine id, and item type; `src/meta/engines/brave.rs` and `yahoo.rs` share an HTML-SERP skeleton; `parse_repo_from_query` is byte-identical in `github_releases.rs` and `gitea_releases.rs`. Consolidating either would parameterise engine behaviour that ADR-0006 and the four-outcome scrape contract guard directly, and neither is verifiable without live upstream traffic. The code-duplication-consolidation roadmap that owns this class of work is closed, so re-opening it is a separate decision with its own plan.
