# M013 — Inline Comment Hygiene, Planning-Artifact Removal, and Test-Boilerplate Consolidation

Status: closed
Date: 2026-12-21
Owner: the repository's inline-comment layer across `src/` and `tests/`, and the shared test-argument construction pattern
Subsystem: Repository security, supply-chain, and maintenance hardening
Planning baseline: `b3c27985365e92280680e834d044c68b478be952` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (closed, not reopened): M012 (the repository Markdown-fragment guard scope). This milestone adds no dependency, workflow, or guard-scope change; it does not reopen M001–M012.
Registered by: the 2026-12-21 maintainer-directed repository review. Evidence: `~/eggsearch-evidence/2026-12-21/code-quality/comment-hygiene/`.

Why `closed`: every change is a comment deletion, a comment rewrite that preserves its explanatory content, or a struct-literal collapse whose effective field map is verified equal before and after. The one changed expression is a pinned line number in a test guard, which the guard itself requires to follow the comment removal that moved the call it locates. No behaviour, contract, or public surface moves, and the canonical gate passes on the closing tree.

## Source roadmap and milestone

`plans/subsystems/repository-hardening-roadmap.md` (active). This is M013, in the roadmap's `§3 Polish / maintenance` band: "Security-sensitive module decomposition with stable module/API seams" and "Documentation and ownership maps reconciled with the landed implementation."

## Long-term requirements

- `plans/000-long-term-specification.md` `9`: the repository's own gates are part of the specification.
- `plans/002-long-term-roadmap.md`: repository quality gates must be reproducible on a clean checkout.
- `plans/003-planning-process.md` `§2.5, §7`: corrective work is a new plan; retained observations are cited.

## Applicable ADRs

None. This milestone touches no dependency, browser, artifact, tool-surface, or transport decision. ADR-0006 (keyless HTML scraping) and ADR-0031 (harness adapter contract) are unaffected: no engine, parser, provider, or harness adapter changes.

## Primary class

Polish on the maintainability boundary. No capability, no invariant change, no new user-visible behaviour.

## Objective

Make the source tree easier to maintain by removing three kinds of inline noise while keeping every comment that carries information a reader cannot derive from the code:

1. Planning artifacts — comments that bind code to a milestone, phase, workstream, task, journey, or plan record.
2. Decorative banners and narration — separator rules and comments that restate the statement below them.
3. Duplicated test-argument boilerplate — fully-spelled request-struct literals repeated across the test tree.

## Explicit non-goals

- No removal or rewrite of a comment that states an invariant, a protocol quirk, a bound, a correctness trap, or a "why this branch" rationale.
- No change to any MCP tool name, alias, argument, response field, error code, provider, default, `WarningCode`, CLI surface, or adapter ID.
- No change to any engine, parser, or scraper. The four-outcome scrape contract (`results` / explicit empty state / structural break / blocked page) is untouched.
- No new dependency, no new build script, no new guard, no new test harness.
- No edit to a closed M001–M012 plan or closure record.
- No edit to user-facing documentation (`README.md`, `docs/`, `bindings/python/PYTHON_README.md`).

## Current implementation evidence at `b3c2798`

### A1 — the comment layer mixes three kinds of content

A census of whole-line `//` comments (excluding `///` rustdoc and `//!` module docs) across `src/` and `tests/` found 3,399 lines. The rustdoc layer beside them, counting both the item-doc and the module-doc forms, is 9,455 lines. The inline layer carried:

- 510 pure separator rules of the form `// ------…` or `// =====…`, each a zero-information line bracketing or dividing a section;
- 129 comment sites naming a planning record (for example `M005`, `M064`, `Phase 3`, `WS4`, `Workstream 4`, `Plan 003 §5`, `Task 6`, `Final micro-closure`), spread across 33 files;
- 70 single-line comments that restated the statement below them (for example `// Parse host.` above `let host = parse_code_host_arg(...)?;`, `// Keep basename.` above a `rsplit('/')` call, `// Validate max_chars.` above a `max_chars` guard).

### A2 — the planning references were already stale or dangling

Several referenced records that no longer describe the code beside them: `src/core/config.rs` pointed at `plans/archive/implementation/agentic-retrieval-integrity/006-intent-aware-provider-routing.md`, an archived plan; `src/meta/intent.rs` and `src/fetch/classify.rs` cited milestone identifiers; `tests/provider_routing.rs` cited `Plan 003 §5` journeys while the journey numbering had been dropped from the surrounding test names.

### A3 — the test tree repeated one request struct 111 times

`RepoTarget` (`src/core/repo_target.rs`) has 16 fields and already derives `Default`. The tree held 133 `RepoTarget` literals: 113 spelled their fields out one per line with no struct-update tail, and 20 already used `..Default::default()`. `src/core/repo_fetch.rs` alone contained 20 near-identical 20-line literals in its `tests` module, differing by one or two fields each — exactly the drift risk the closed code-duplication roadmap names ("repeated tool-argument construction", "`Default` on the tool argument structs that are built field by field in tests").

## Invariants that cannot regress

- The MCP surface stays at nine advertised tools plus three compatibility aliases, byte-for-byte identical.
- No provider, engine, parser, capability flag, or adapter ID changes.
- `src/fetch/**` stays independent of `src/meta/**`; `core <- meta <- mcp <- commands` holds.
- The ordinary-module ceiling (1,600 lines / 80 KB) is not raised; every touched file shrinks or holds.
- No new dependency; `deny.toml` and the lockfile are untouched.
- Every comment that states an invariant, bound, or rationale survives.

## Expected changes

- **Comment deletion.** The 510 separator rules and the 70 narration lines are removed.
- **Comment rewrite.** 114 enumerated planning references across 129 comment sites and 33 files are rewritten to keep the explanatory content and drop the record reference; where a reference was the only content, the comment is deleted.
- **Test-literal collapse.** 111 `RepoTarget` literals keep only the fields that differ from `Default` and take `..Default::default()` for the rest.
- **Guard re-pin.** One pinned call site in `src/core/warning/tests.rs` moves with the comment removal that shifted the call it locates.
- **No production behaviour change.** The diff contains no changed expression other than that pinned line number.

## Migration and compatibility effects

None. There is no data, schema, wire, or CLI change. `RepoTarget::default()` is already a derived impl on an existing public type; the collapse only uses it.

## Ordered work packages

1. **Census.** Enumerate whole-line `//` comments in `src/` and `tests/`, separating rustdoc from inline comments.
2. **Separator rules.** Delete the 510 pure rule lines. Section titles are retained so navigation is unchanged.
3. **Planning artifacts.** Rewrite the record-referencing comments; replace a plan-path pointer with the owning `architecture/` section.
4. **Narration.** Delete the 70 comments that restate the following statement, after reading each in context.
5. **Test boilerplate.** Collapse the 111 `RepoTarget` literals.
6. **Residual planning artifacts.** A second enumerated pass removes the planning tokens the first pass missed: pipeline step labels, section headings that named a corrective milestone, and module-level regression-provenance lines.
7. **Guard re-pin.** The repo adapter warning guard's pinned call site is re-derived from the adapter file and re-pinned.
8. **Verification.** Run the canonical gate.

## Verification commands

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --check
RUSTUP_TOOLCHAIN=1.89.0 cargo clippy --locked --all-targets --all-features -- -D warnings
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test integrations_contract
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Static guards and documentation updates

- No guard is added or removed. `tests/static_guards.rs` keeps its 92 guards: three of its doc comments lost their milestone identifiers, and the guard count is unchanged.
- `plans/registry.md`, `plans/subsystems/repository-hardening-roadmap.md`, and `plans/implementation/repository-hardening/000-overview-and-sequencing.md` are updated for the new milestone.
- No user-facing documentation changes: the README, `docs/`, and the Python README mirror are untouched.

## Acceptance and stop conditions

Accepted when, on one candidate tree:

1. `make check` exits 0.
2. `cargo fmt --check` is clean and clippy runs with `-D warnings` and no finding.
3. The whole-line inline-comment count falls. The rustdoc layer keeps every explanatory line; the only rustdoc lines this milestone removes are the module-level provenance lines that named a planning record, and the blank separators that delimited them.
4. The diff contains no changed expression other than the one re-pinned guard line number — every other changed line is a comment, a blank line, or a `RepoTarget` literal whose effective field map is unchanged.
5. No file exceeds the ordinary-module ceiling, and every touched file is shorter than or equal to its baseline.

Stop conditions: any failure of the gate, any behaviour change detected by the suites, or any evidence that a removed comment carried a bound or invariant.

## Required closure evidence

The canonical gate log, the before/after comment census, the per-file diffstat, and the retained transformation scripts, all under `~/eggsearch-evidence/2026-12-21/code-quality/comment-hygiene/`.

## Deferred work

The duplication census also found two larger engine-level duplications that this milestone deliberately does not touch:

- `src/meta/engines/github_releases.rs` and `gitea_releases.rs` share a ~45-line release-mapping block that differs only in host, engine id, and item type.
- `src/meta/engines/brave.rs` and `yahoo.rs` share a ~40-line HTML-SERP skeleton that differs in query parameter, extra headers, challenge markers, and selectors.

Both would require parameterising engine behaviour that ADR-0006 and the four-outcome scrape contract guard directly, and neither is verifiable without live upstream traffic. The code-duplication-consolidation roadmap that owns this class of work is closed, so re-opening it is a separate decision with its own plan. Recorded here rather than acted on.
