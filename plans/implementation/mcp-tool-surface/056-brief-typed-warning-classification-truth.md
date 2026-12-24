# M056 — knowledge_brief’s Own Warning Strings Still Publish as `unknown_warning`

Status: closed
Date: 2026-12-12
Owner: `knowledge_brief` warning classification
Subsystem: MCP tool surface (corrective addendum) / knowledge-delta brief warnings
Planning baseline: `455ea3c` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-146-g455ea3c`), clean working tree
Predecessor (closed, not reopened): M052 (the typed warning view this plan completes), M018 (deadline classification), M055 (the document-date conflict string), M013 (cross-tool warning shape).
Registered by: the 2026-12-12 post-closure audit of M050-M055; evidence `~/eggsearch-evidence/2026-12-12/audit-m050-m055/audit.md` and probe log `~/eggsearch-evidence/2026-12-12/m056/before-probe.log`.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M056.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: a warning an agent must act on is machine-readable, and a host can branch on its code without parsing prose.
- `plans/001-terminology-and-domain-model.md` §1: one warning fact, one typed code, one rendering.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (keyless deterministic retrieval).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Context. The answers are unchanged; the typed warning view misnames eighteen of the brief’s own facts as unclassified, so a host must parse prose to branch on a fact the shared type exists to carry.

## Current implementation evidence at `455ea3c`

### A1 — eighteen brief-owned producer strings convert to `unknown_warning`

`~/eggsearch-evidence/2026-12-12/m056/before-probe.log` runs every brief-owned producer string through `convert_brief_warnings`. Eighteen distinct strings convert to `unknown_warning`. Five of them carry a `: ` separator, so M052’s stated limitation (a separator-less string needs its own constant) is not the whole gap.

| Site | Producer string | Current code |
|---|---|---|
| `execute.rs:240` | `knowledge_brief aggregate deadline reached during live retrieval: {budget}` | `unknown_warning` |
| `execute.rs:268` | `knowledge_brief aggregate deadline interrupted live retrieval: {budget}` | `unknown_warning` |
| `execute.rs:378,440` | `knowledge_brief aggregate deadline reached before source fetch: {budget}` | `unknown_warning` |
| `execute.rs:318` | `the aggregate deadline expired before any provider response completed; this is not evidence that no developments occurred` | `unknown_warning` |
| `execute.rs:318` | `every selected provider failed; this is not evidence that no developments occurred` | `unknown_warning` |
| `execute.rs:407` | `source excerpt was fetched with truncation: {id}` | `unknown_warning` |
| `execute.rs:418,499` | `source fetch deadline interrupted: {id}` | `unknown_warning` |
| `execute.rs:430` | `bounded source fetch path unavailable` | `unknown_warning` |
| `execute.rs:486` | `knowledge_brief_document_date_conflicted: {url} declares more than one publication date; ...` | `unknown_warning` |
| `index.rs:110` | `knowledge index unavailable: {detail}` | `unknown_warning` |
| `index.rs:111` | `knowledge index busy: {detail}` | `unknown_warning` |
| `index.rs:113` | `knowledge index schema {version} is newer than {SCHEMA_VERSION}` | `unknown_warning` |
| `index.rs:114` | `knowledge index corrupt: {detail}` | `unknown_warning` |
| `index.rs:115` | `knowledge index read-only: {detail}` | `unknown_warning` |
| `index.rs:116` | `knowledge index full: {detail}` | `unknown_warning` |
| `index.rs:118` | `knowledge index path must be private to the current user` | `unknown_warning` |
| `index.rs:120` | `knowledge index directory {directory} has mode {mode:04o}; ...` | `unknown_warning` |
| `index.rs:123` | `knowledge index partition is not anonymous or prof_<16 hex>` | `unknown_warning` |

The five controls map as documented: `knowledge_brief_index_disabled:` becomes `index_disabled`, `_system: date_range_unenforced:` becomes `date_range_unenforced`, `duckduckgo: [blocked] ...` becomes `provider_failed` (severity `error`), the separator-less `index refresh did not search live; freshness is unverified` becomes `index_refresh_not_live`, and `knowledge_brief_retrieval_failed:` becomes `retrieval_failed`.

### A2 — the mapper has no rule for a fact whose identifying text is followed by data

`brief_warning` (`src/core/warning.rs`) matches the separator-less index-refresh fact by whole-string equality and every other string by the prefix before its first `: ` (`BRIEF_WARNING_PREFIXES`), then the `_system` shared-prefix fallback, then the bracketed provider failure, and otherwise `unknown_warning`. A fact whose identifying text is followed by an id, a budget, a version, or a path — `source fetch deadline interrupted: {id}`, `knowledge index schema {version} is newer than {SCHEMA_VERSION}`, `knowledge index directory {directory} has mode {mode:04o}` — has no fixed separator-side prefix, so the table cannot carry it and the string stays untyped. That is why the gap is not one constant: the matcher itself has no rule for this shape.

### A3 — M052’s record understates the gap

M052’s Known limitations says only that a brief fact whose string carries no `: ` separator needs its own constant, and its recommendation says every fact an agent must act on is now machine-readable. The probe contradicts both: eighteen producers are unclassified and five of them do carry a separator, so the limitation is incomplete rather than wrong about a single string.

## Objective

1. Every brief-owned warning string converts to a code that names its fact; no brief producer string reaches `unknown_warning`.
2. Reuse an existing code where the fact already has one: the aggregate-deadline family becomes `retrieval_deadline_exhausted`, the bare `every selected provider failed` sentence becomes `retrieval_failed`, the bare `the aggregate deadline expired ...` sentence becomes `retrieval_deadline_exhausted`, and the source-excerpt truncation becomes `fetch_content_truncated`.
3. Eleven new codes name the facts no code covers: `source_fetch_deadline_interrupted`, `bounded_source_fetch_unavailable`, `document_date_conflicted`, `index_unavailable`, `index_busy`, `index_newer_schema`, `index_corrupt`, `index_read_only`, `index_full`, `index_insecure_permissions`, and `index_partition_invalid`.
4. `BRIEF_WARNING_LEADING` matches a leading text and keeps the whole message, for the two index facts whose separator-side prefix is data (`knowledge index schema `, `knowledge index directory `) and for the five separator-less facts; every other match keeps stripping the prefix it names.
5. No producer string, warning order, empty-state reason, delta, budget, or advertised byte changes.
6. A guard reads the producer sources and fails when a brief producer string is absent from the table or maps to `unknown_warning`.

## Non-goals

- Do not change a producer string, its order, the empty-state ladder, the retrieval budget, or the deltas.
- Do not add a tool, an argument, or an advertised property; the surface stays byte-identical.
- Do not reclassify the shared adapter bracket classes (`[blocked]` becomes `provider_failed`) or the `_system` fallback: that is the shared projection, not a brief-owned fact.
- Do not replace the string view with a typed accumulator; the strings stay the producer view and the typed view is derived at the boundary.

## Options considered

- **A leading-text table beside the separator table (chosen).** It types every producer string without changing one, keeps the data an id/version/path carries, and adds one matching rule rather than a rewrite.
- **Give the five separator-carrying facts fixed prefixes by changing their strings (rejected).** It makes mapping easier by rewriting what a caller reads, which M052’s stop condition forbids.
- **Push typed warnings from the index and fetch sites (rejected).** It needs the typed accumulator M052 did not deliver, reorders the string view, and touches every push site to close a mapping gap.

## Invariants that cannot regress

- The warning strings, their insertion order, and the empty-state reason are unchanged.
- `structured_warnings` stays always present, dedupes by code and message, and carries a count.
- A string no entry matches stays `unknown_warning` with the whole text.
- Every existing mapping keeps its code: the seventeen M052 codes, the `_system` prefixes, the provider bracket classes, and the separator-less index-refresh fact.
- The advertised surface is byte-identical.

## Expected production changes

- `src/core/warning.rs`: eleven `WarningCode` variants with their wire strings, default severities, and recommended actions; the leading table is consulted before the separator rule.
- `src/core/warning/prefixes.rs`: `BRIEF_WARNING_LEADING` with seven entries, and `BRIEF_WARNING_PREFIXES` gains `knowledge_brief_document_date_conflicted`, the four source-fetch/index facts, and the four separator-carrying index facts.
- `src/core/warning/tests.rs`: a producer table of (source file, source literal, sample, code, expected message) that asserts each literal occurs in the named source and each sample maps to its code; mapper tests for the leading rule, the aggregate family, the source-fetch family, the document-date fact, and the index family.
- `tests/knowledge_delta_brief.rs`: one run cut by the aggregate deadline asserts `retrieval_deadline_exhausted` in the typed view, and one index-open failure asserts `index_unavailable` with the whole cause in the message. The M052 tests stay unchanged.
- `docs/tool-matrix.md:168`: the code list gains the source-fetch, document-date, and index families and names the fallback.

## Migration and compatibility

Additive in the typed view only. A host that reads codes sees the fact instead of `unknown_warning`; a host that reads strings sees byte-identical strings. No delta, empty-state reason, count, or budget changes.

## Ordered work packages

1. **WP1 — Codes.** Add the eleven variants with their wire strings, severities, and actions; two are `notice` (`index_busy`, `index_newer_schema`) and the rest are `warning`.
2. **WP2 — Tables.** Add `BRIEF_WARNING_LEADING` and the new separator entries, and consult the leading table first.
3. **WP3 — Guard.** The producer table and its source-literal check; the mutation removes one entry and observes the guard fail.
4. **WP4 — Tests.** The aggregate, source-fetch, document-date, and index samples; assert no producer sample maps to `unknown_warning`.
5. **WP5 — Docs.** `docs/tool-matrix.md:168`.
6. **WP6 — Verify and record.** Focused suites, canonical gate, closure record, registry and addendum rows.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib core::warning
    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
    RUSTUP_TOOLCHAIN=1.89.0 make check

## Acceptance criteria

1. Every brief producer string in the guard table maps to its listed code, and none maps to `unknown_warning`.
2. The aggregate-deadline family reports `retrieval_deadline_exhausted`, the bare provider-failure sentence reports `retrieval_failed`, and the excerpt truncation reports `fetch_content_truncated`.
3. The new source-fetch, document-date, and index facts report their codes, and a leading match keeps the id, version, or path in the message.
4. The strings, their order, the empty-state reason, and the deltas are unchanged, and the advertised surface is byte-identical.
5. `make check` exits 0.

## Stop conditions

- If a producer string cannot be matched without changing it, add a leading entry; do not change the string.
- If a fact has no code and no honest action for an agent, add the code through the warning-code process rather than folding it into an unrelated code.
- Do not add a code for the shared adapter bracket classes or the `_system` prefixes.

## Required closure evidence

- The before probe and an after probe listing every producer string with its code.
- The mutation failure and the reverted state.
- Focused and gate logs under `~/eggsearch-evidence/2026-12-12/m056/`.
- The closure record plus the registry and addendum rows.
