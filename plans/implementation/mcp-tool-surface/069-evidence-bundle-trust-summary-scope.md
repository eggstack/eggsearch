# M069 — `build_evidence_bundle` `trust_summary` Counts Only Sources While Calling It an All-Content Aggregate

Status: closed
Date: 2026-12-14
Owner: evidence-bundle trust summary contract
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `ec59899` on `release/v0.4.5` (`eggsearch 0.4.5`), dirty working tree with the 15 uncommitted M005 files
Predecessor (closed, not reopened): M002 (`plans/closure/mcp-tool-surface-succession/002-status.md`), M029 (`plans/closure/mcp-tool-surface/029-status.md`), M031 (`plans/closure/mcp-tool-surface/031-status.md`), and M033 (`plans/closure/mcp-tool-surface/033-status.md`). M029 scoped trust markers to the text carried, M031 corrected marker truth, M033 aligned advertised output schemas, and M002 preserved the trust_summary contract. This plan decides the scope wording/counts left unresolved between the struct and field docs.
Registered by: the 2026-12-14 agent trial over `mcp stdio`; evidence `~/eggsearch-evidence/2026-12-14/agent-trial/TRIAL.md` and probes `default-probes/bundle_from_fetch.json`, `bundle_both.json`, `bundle_sources_minimal.json`, and `bundle_fetches_minimal.json`.

Why ready and not proposed: Option A was selected and recorded on 2026-12-14 (see Readiness). The count fields explicitly count `sources` only, while marker totals and booleans explicitly cover both `sources` and `fetches`; runtime counts and bundle IDs stay unchanged.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M069.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §5: aggregate fields state their scope; a caller can tell what was counted and what was only inspected for a marker.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a source card and a fetched item are distinct inputs; an aggregate count names the set it counts.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. The aggregate field's name/doc promises trust counts for all bundle content, but a fetch-only bundle reports zero external-untrusted and zero local-trusted items while simultaneously flagging framed and sanitized text. The response is internally truthful about markers but its scope is contradictory.

## Current implementation evidence at `ec59899`

### A1 — the probes

| Probe | `sources` | `fetched_items` items | `external_untrusted_count` | `local_trusted_count` | `any_text_framed` | `any_text_sanitized` | `any_text_truncated` |
|---|---:|---:|---:|---:|---|---|---|
| `bundle_from_fetch` | 0 | 1 | 0 | 0 | true | true | false |
| `bundle_both` | 1 | 1 | 1 | 0 | true | true | false |
| `bundle_sources_minimal` | 1 | 0 | 1 | 0 | false | false | false |
| `bundle_fetches_minimal` | 0 | 1 | 0 | 0 | false | false | false |

The directly contrasting probes are `bundle_from_fetch` (`bundle_id bundle_5d67595592ccc829`) and `bundle_both` (`bundle_id bundle_95b616cb5484b86a`): adding the fetched item leaves the source count at 1 while marker booleans stay true, and `bundle_fetches_minimal` (`bundle_id bundle_376b1963d1b3172a`) has one fetched item with 0 counts and false markers. The count columns track sources only, while the marker columns inspect fetched items too.

### A2 — the code path

- `src/core/evidence_bundle.rs:236` documents `TrustSummary` as "Aggregated trust summary across all sources and fetched items."
- `src/core/evidence_bundle.rs:239-252` documents `external_untrusted_count` and `local_trusted_count` as numbers of sources, and the marker totals as across all sources.
- `src/meta/evidence_bundle.rs:379-411 compute_trust_summary` iterates sources only for the two counts at `:385-390`; marker totals and booleans fold both `sources` and `fetch_items` at `:391-408`.

### A3 — the existing contract and tests

- `docs/codegg-integration.md:1074-1078` says `trust_summary` aggregates counts without changing trust semantics; `:1219-1223` shows an example with `external_untrusted_count: 1`; `:1254-1260` tells a receiving agent to check `trust_summary` for aggregate trust levels.
- `tests/evidence_bundle_handoff.rs:443-457 bundle_preserves_trust_labels` exercises sources only.
- The M002 closure records `trust_summary` unchanged and its identity snapshot has a source-only count of 1; M029/M031 closed trust-marker scope, not count scope.
- M033 aligned output schemas; it did not resolve whether count fields exclude fetched items.

### A4 — why existing verification did not catch it

Every bundle test with asserted nonzero trust counts supplied a source card. No test compared a fetch-only bundle's count fields with its marker flags, and the struct doc sentence was never checked against the implementation. The schema guard checked field presence/types, not semantic scope.

## Objective (Option A confirmed)

Choose and record one contract for `trust_summary` counts and flags, then make implementation, docs, schema descriptions, and tests agree:

- **Option A (recommended — clarify source-only counts):** The count fields explicitly count `sources` only; the marker totals and booleans explicitly cover both `sources` and `fetches`. Keep runtime counts and bundle IDs unchanged. Update the struct/field docs, `docs/codegg-integration.md`, and `docs/tool-matrix.md`; add tests pinning fetch-only and source+fetch behavior.
- **Option B — count fetched items too:** Make the count fields cover all bundle content. Define whether a fetched item linked to a source counts once or once per list, update `compute_trust_summary`, adjust any bundle identity/handoff snapshot that changes, and update docs/examples/tests.
- **Option C — additive fetched-item fields:** Keep source-only count meanings and add explicit fetched-item count fields/flags to `TrustSummary`, update the output schema and docs, and re-pin the advertised surface.

## Readiness

Recorded 2026-12-14: Option A is selected. It is the smallest truthful correction, preserves the existing bundle identity and `trust_summary` semantics M002/M029/M031 already verified, and no consumer has asked for a combined count. Option B would change the meaning of existing fields and identity-owned values; Option C would expand the response schema for information the marker booleans plus `fetches` already expose. Runtime counts, marker behavior, and bundle IDs stay unchanged; documentation and field descriptions state the split scope explicitly.

## In scope (Option A)

- `TrustSummary` documentation and, for Option B/C, `compute_trust_summary` counts/fields.
- Tests for a fetch-only bundle, a sources-only bundle, and a bundle with both.
- The three `docs/codegg-integration.md` passages and `docs/tool-matrix.md` `build_evidence_bundle` row.
- Surface re-pin if field descriptions or schema fields change.

## Out of scope

- Do not change trust classification, text framing/sanitization/truncation rules, or bundle source/fetch selection.
- Do not reopen M002, M029, M031, or M033.
- Do not add tools or arguments.

## Options considered

- **Option A — source-only count scope clarified (recommended).** Honest, minimal, keeps IDs and schema shape, and matches the existing field-level wording.
- **Option B — all-content counts.** Matches the struct sentence literally but requires a dedup/link counting rule and changes existing count outputs and possibly identity snapshots.
- **Option C — additive fields.** Preserves old counts and exposes fetched-item counts, but adds schema surface and caller questions about which fields to combine.
- **Remove fetched items from marker flags (rejected).** Contradicts M029/M031 marker scope and would hide framing/sanitization on fetched text.

## Required production changes (Option A confirmed)

1. Correct `src/core/evidence_bundle.rs:236,239-252` so `TrustSummary` and each count/marker field state exactly what is counted: counts cover `sources`; framing/sanitization/truncation markers cover both `sources` and `fetches`.
2. Update `docs/codegg-integration.md:1074-1078,1219-1223,1254-1260` and `docs/tool-matrix.md` to state the same scope.
3. Add tests (or extend `tests/evidence_bundle_handoff.rs:443-457`) asserting a fetch-only bundle has zero source counts with true frame/sanitize markers, and a bundle with both reports source counts while marker flags reflect both.
4. Keep runtime counts and bundle IDs unchanged under Option A. If doc-comment text feeds output-schema descriptions, re-pin the advertised surface with measured bytes; otherwise record zero byte change.

## Required tests

- Fetch-only bundle: counts 0/0, `any_text_framed: true`, `any_text_sanitized: true` for a framed external fetch, and marker scope documented.
- Sources-only bundle: count reflects the source(s), marker flags unchanged.
- Source+fetch bundle: counts reflect sources; marker flags fold both lists.
- Identical-input bundles keep deterministic `bundle_id` (Option A unchanged; Option B updated only if identity inputs change and recorded).
- If Option C chosen: schema fields added, output-schema pin updated, fetch-only/both cases cover the new fields.

## Verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test evidence_bundle_handoff
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test evidence_contract
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_schema_slimming
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Documentation updates

- `docs/codegg-integration.md:1074-1078,1219-1223,1254-1260`; `docs/tool-matrix.md` `build_evidence_bundle` row; `architecture/mcp.md` if the surface description changes.
- `src/core/evidence_bundle.rs:236,239-252` doc comments.

## Acceptance criteria

1. The selected option is recorded and every `TrustSummary` doc/description states the count scope and marker scope consistently.
2. A fetch-only bundle's counts and marker flags are mutually explainable under the chosen contract, and a test pins the behavior.
3. Source-only and source+fetch bundles produce the documented counts/markers; bundle identity is deterministic and any change is recorded with before/after evidence.
4. If schema descriptions/fields change, the advertised surface is re-pinned with measured bytes/headroom; otherwise zero byte change is proven.
5. `make check` exits 0.

## Stop conditions

- If any downstream handoff test or identity snapshot relies on counts including fetched items despite `compute_trust_summary` counting sources only, record that dependency and prefer Option B or C rather than silently breaking it.
- If Option A requires changing a public schema field description that would exceed the full advertised ceiling, tighten the wording without dropping the scope statement; do not raise the ceiling silently.
- If Option B requires a dedupe rule that cannot be determined from bundle inputs, stop and present the ambiguity rather than guessing.

## Closure evidence

- The recorded option and rationale; before/after probe JSON for fetch-only, sources-only, and both; count/marker table; bundle IDs; focused and `make check` logs under `~/eggsearch-evidence/2026-12-14/m069/`.
- Closure record `plans/closure/mcp-tool-surface/069-status.md` plus registry and addendum rows if implementation proceeds.