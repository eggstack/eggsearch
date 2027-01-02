# M060 — `web_search_excerpts_unavailable` Is Published as `unknown_warning`

Status: closed
Date: 2026-12-12
Owner: `web_search` structured warning classification
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `3ae90db` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-149-g3ae90db`), clean working tree
Predecessor (closed, not reopened): M052 (the brief's typed warning family), M056 (every brief producer string typed). This plan types the one `web_search` producer string those plans left out of scope.
Registered by: the 2026-12-12 agent trial over `mcp stdio`; evidence `~/eggsearch-evidence/2026-12-12/trial-run/TRIAL.md` and probe `~/eggsearch-evidence/2026-12-12/trial-run/probes/web_search_excerpts.json`.

Why ready and not proposed: the producer string already exists and the docs already name its code, so the change is one table entry and one variant. No wording or vocabulary decision is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M060.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: a response states its facts with codes a caller can branch on.
- `plans/001-terminology-and-domain-model.md` §1: a bounded excerpt is a different fact from an unavailable one, and the vocabulary that names it names it on the structured channel.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (keyless metasearch and deterministic retrieval).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Corrective. The tool matrix names `web_search_excerpts_unavailable` as the code a positive `excerpt_count` adds, and the structured channel publishes `unknown_warning` for it, so the only machine-readable form of the documented fact is prose.

## Current implementation evidence at `3ae90db`

### A1 — the probe

The probe is `web_search` with query `rust const generics stabilization` and `excerpt_count: 2`. It returns ten cards with no `excerpts` and `excerpt_economy.admitted_count: 0`, and its structured warnings carry a fourth entry whose code is `unknown_warning`. Its message is the producer prose below, prefix included:

    web_search_excerpts_unavailable: excerpt demand was requested but no selected provider returned excerpts; snippets remain the only bounded passage text

The text `warnings` array keeps that prose unchanged.

### A2 — the code path

`src/meta/adapter/web.rs:461` pushes the message. `search_warning_to_agent_warning` (`src/core/warning.rs:1022`) matches a message against `KNOWN_PREFIXES` (`src/core/warning/prefixes.rs:7`), then the `[error_class]` form, and otherwise falls back to `WarningCode::UnknownWarning` (`:1054-1059`). The table has no `web_search_excerpts_unavailable` entry, so the documented code is dropped at the last step.

### A3 — the docs already name it

`docs/tool-matrix.md:7` says a positive `excerpt_count` with no selected provider returning excerpts adds `web_search_excerpts_unavailable`. No other adapter producer string carries a `web_search_` prefix — a source search for that prefix finds this message only — so the family is one code.

## Objective

1. The structured warning for this fact carries a dedicated code whose wire string is `web_search_excerpts_unavailable`, with severity `warning` and a recommended action.
2. The text `warnings` entry and the adapter message are unchanged.
3. A source guard proves that every `web_search_`-prefixed producer string in `src/meta/adapter/web.rs` is in the known-prefix table, so a later producer string fails closed.
4. `docs/tool-matrix.md:7` states that the structured channel publishes the code.

## Non-goals

- Do not change the adapter message, its trigger, or `excerpt_economy`.
- Do not retype any `_system` warning that a different producer owns.
- Do not change the brief warning tables, the fetch tables, or the `[error_class]` fallback.

## Options considered

- **One variant plus one table entry (chosen).** The producer already emits the documented prefix, and the classifier already reads a table.
- **Map it to an existing code (rejected).** No existing code names an excerpt demand that no provider served, and reusing a neighbouring code would state the wrong fact.
- **Leave it untyped and document the gap (rejected).** The docs publish a code; a caller that branches on codes would never see it.

## Invariants that cannot regress

- Every other adapter warning keeps its code, severity, and action.
- The text `warnings` array keeps its prose and order.
- `unknown_warning` remains the fallback for an untabled producer string.
- The advertised surface does not move.

## Expected production changes

- `src/core/warning.rs`: the variant, its wire string, severity, and recommended action.
- `src/core/warning/prefixes.rs`: the `KNOWN_PREFIXES` entry.
- `src/core/warning/tests.rs`: the conversion test and the producer-source guard.
- Docs: `docs/tool-matrix.md:7`.

## Migration and compatibility

One structured code changes from `unknown_warning` to a specific code; the message text and every other field stay.

## Ordered work packages

1. **WP1 — Type the code.** Add the variant with wire string `web_search_excerpts_unavailable`, severity `warning`, and a recommended action.
2. **WP2 — Table the prefix.** Add the `KNOWN_PREFIXES` entry.
3. **WP3 — Tests.** A conversion test pins the code and strips the prefix from the description; a guard reads the adapter source with `include_str!` and asserts every `web_search_` prefix is tabled.
4. **WP4 — Docs.** State the structured code at `docs/tool-matrix.md:7`.
5. **WP5 — Mutation.** Remove the table entry; observe WP3 fail; revert.
6. **WP6 — Verify and record.** Focused suites, canonical gate, closure record, registry and addendum rows.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib core::warning
    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test web_search_integration
    RUSTUP_TOOLCHAIN=1.89.0 make check

## Static guards and docs to update

- The new producer guard lives in `src/core/warning/tests.rs` and uses a literal relative `include_str!` path, because `packaging/check-packaged-assets.py` requires a string literal.
- `docs/tool-matrix.md:7`; `docs/test-inventory.md` when the test counts change.

## Acceptance criteria

1. The probe's structured warning carries the new code with no prefix left in its message.
2. Every other structured warning in the probe keeps its code.
3. The source guard fails when the table entry is removed and passes otherwise.
4. `make check` exits 0.

## Stop conditions

- If the adapter message is emitted without a `: ` separator, match it whole the way the fetch table does, and record the shape.
- If another producer starts emitting a `web_search_` prefix, the guard reports it rather than silently mapping it.

## Required closure evidence

- The probe payload before and after, and the mutation failure with the reverted state.
- Focused and gate logs under `~/eggsearch-evidence/2026-12-12/m060/`.
- The closure record plus the registry and addendum rows.