# M058 — A Zero-Source `security_search` Claims It Found Low-Tier Sources

Status: closed
Date: 2026-12-12
Owner: `security_search` source-quality assessment
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `3ae90db` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-149-g3ae90db`), clean working tree
Predecessor (closed, not reopened): M053 (the zero-card `web_search` evidence state this plan extends to the security context), M057 (the total-failure envelope). This plan states the same evidence-state truth for the source-quality verdict a `security_search` response publishes.
Registered by: the 2026-12-12 agent trial over `mcp stdio`; evidence `~/eggsearch-evidence/2026-12-12/trial-run/TRIAL.md` and probe `~/eggsearch-evidence/2026-12-12/trial-run/probes/security_search_cve.json`.

Why ready and not proposed: the assessment already runs over the selected cards, so the change is one empty-input branch plus one context-warning condition. No vocabulary, provider, or threshold decision is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M058.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: a zero-card result states why it has no cards, and evidence absence is a different fact from retrieval failure.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a verdict is about the cards that were assessed; a result group that does not exist cannot carry a quality tier.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (keyless metasearch and deterministic retrieval).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Corrective. The response publishes a source-quality verdict that names sources the response does not contain, so an agent reads a low-authority-evidence warning beside an empty `groups` array and an advisory it did receive.

## Current implementation evidence at `3ae90db`

### A1 — the probe

`security_search {cve_id: "CVE-2024-3094"}` (default configuration, live providers) returns:

| Field | Value |
|---|---|
| `groups` | `[]` |
| `excerpt_economy.considered_count` | `0` |
| `retrieval_status` | `attempted_job_count: 16`, `completed_job_count: 4`, `failed_job_count: 9` |
| `vulnerabilities` | one OSV record (`CVE-2024-3094`, `GHSA-RXWQ-X6H5-X525`, critical) |
| `security_context.source_quality.tier` | `unknown` |
| `security_context.source_quality.tier_reasons` | `["only low-tier sources found; results may lack advisory authority"]` |
| `security_context.warnings` | `["source quality is low (unknown); advisory authority may be limited"]` |

The control probe `security_lowercase_ghsa` returns three groups with fourteen considered cards and reports `tier: vendor_advisory` with `["results include vendor advisory sources"]`, so the assessment is correct whenever cards exist.

### A2 — the code path

`assess_source_quality` (`src/core/security.rs:729`) folds every card's tier into a set, selects the highest tier, and pushes `only low-tier sources found; results may lack advisory authority` whenever the selected tier is `NewsOrBlog`, `CommunityDiscussion`, or `Unknown` (`:770-778`). With zero cards the set is empty, the selected tier is `Unknown`, and the reason is pushed. `src/meta/security_search.rs:1312-1323` appends `source quality is low ({tier}); advisory authority may be limited` on the same condition, with no card-count check.

### A3 — nothing else claims it

No other field in the response says a source was found: `groups`, `more_results`, and `excerpt_economy.considered_count` all report zero, and `security_context.source_quality` is the only place the response asserts a found source.

## Objective

1. With no source card assessed, `security_context.source_quality` reports that fact: `tier` stays `unknown` and `tier_reasons` carries exactly `no source cards were assessed` instead of a low-tier claim.
2. `security_context.warnings` omits the low-quality sentence when no card was assessed; when at least one card was assessed, its wording is unchanged.
3. A response with at least one card keeps its current `source_quality` and `warnings` byte-for-byte.
4. `docs/tool-matrix.md:12` states the zero-source case.

## Non-goals

- Do not add a source-quality field, a count, or a warning code.
- Do not change tier classification, ranking, grouping, the vulnerability channel, or `advisory_not_found`.
- Do not change the `groups`, `vulnerabilities`, or `retrieval_status` shapes.
- Do not reopen M053 or M057.

## Options considered

- **State that no card was assessed (chosen).** The verdict keeps its shape and its tier, and only the reason names the empty input; a caller can branch on the string.
- **Omit `source_quality` entirely (rejected).** The field is part of the advertised `security_context`, so a caller would have to treat absence as either no cards or an old server.
- **Keep `unknown` and drop the reasons (rejected).** A bare `unknown` still reads as a verdict about sources rather than about an empty input.

## Invariants that cannot regress

- A response with at least one card keeps its tier and reasons.
- `security_context.warnings` keeps the same wording for a non-empty assessment.
- The advertised surface does not move.
- The vulnerability channel, `resolved_identifiers`, and `advisory_not_found` are unchanged.

## Expected production changes

- `src/core/security.rs` (`assess_source_quality`): the empty-input reason.
- `src/meta/security_search.rs` (context warning): the card-count condition.
- Tests: a unit test over an empty card slice in `src/core/security_tests.rs`, and a zero-card tool case in `tests/security_workflow.rs`.
- Docs: `docs/tool-matrix.md:12`.

## Migration and compatibility

One string in `tier_reasons` and one conditional warning; no field, type, or count changes.

## Ordered work packages

1. **WP1 — State the empty input.** Return the assessment with the single reason `no source cards were assessed` when the card slice is empty, keeping `tier: unknown`.
2. **WP2 — Withhold the verdict wording.** Emit the `source quality is low` context warning only when at least one card was assessed.
3. **WP3 — Tests.** Pin both: an empty slice reports the new reason and no low-tier reason; a one-card slice keeps today's reason and warning.
4. **WP4 — Docs.** State the zero-source case at `docs/tool-matrix.md:12`.
5. **WP5 — Mutation.** Remove the empty-input branch; observe WP3 fail; revert.
6. **WP6 — Verify and record.** Focused suites, canonical gate, closure record, registry and addendum rows.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib core::security
    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test security_workflow
    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
    RUSTUP_TOOLCHAIN=1.89.0 make check

## Static guards and docs to update

- `tests/static_guards.rs` is unchanged; no new module or tool.
- `docs/tool-matrix.md:12`.
- `docs/test-inventory.md` when the test counts change.

## Acceptance criteria

1. A zero-card response reports `tier: unknown` with `tier_reasons: ["no source cards were assessed"]` and no low-tier reason.
2. The same response carries no `source quality is low` context warning.
3. A response with at least one card keeps its tier, reasons, and warning.
4. `make check` exits 0.

## Stop conditions

- If the assessment cannot tell an empty slice from a filtered-empty one, state the card count at the caller and record the site; do not infer a source from a group label.
- Do not change the tier vocabulary to express the empty input.

## Required closure evidence

- The two probe payloads (zero-card and one-card control) and the mutation failure with the reverted state.
- Focused and gate logs under `~/eggsearch-evidence/2026-12-12/m058/`.
- The closure record plus the registry and addendum rows.