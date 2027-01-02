# M008 — Derived Cutoff Upper-Bound Ladder

Status: closed
Date: 2026-12-01
Subsystem: knowledge-delta
Milestone class: capability (corrective to M005's recorded coverage limitation)
Planning baseline: `aef3e19713ee27eca5bc8128eee4ce36e6a68a9b` on `feat-auto-20261126-82ca75e6`
Corrects: the `no_cutoff_resolved` dead end that M005 recorded as a coverage limitation. This milestone does not reopen M005, its closure record, or its published values.
Closure: `plans/closure/knowledge-delta/008-status.md`

## Decision authority

`plans/000-long-term-specification.md` §§1–4, 7–9; ADR-0029 (accepted 2026-12-01); ADR-0020 as amended by ADR-0029; ADR-0021; `plans/003-planning-process.md` §7 and §10.

## References

- Resolution and types: `src/core/knowledge_delta.rs` — `SnapshotRow` (`:502`), `resolve_cutoff` (`:513`), `CutoffOrigin` (`:470`), `ResolvedCutoff` (`:451`), `day_search_window`.
- Brief execution: `src/meta/knowledge_delta/execute.rs` — `resolve_cutoff` call (`:117`), `package_deltas` (`:644`), `model_resolution` (`:905`), `empty_state_reason` (`:530`), `cutoff_unverifiable_warning` (`:560`).
- Manifest and validation: `src/meta/knowledge_delta/catalog.json`, `catalog.rs` — `CatalogEntry` (`:7`), `validate` (`:61`), `verify_snapshot` (`:222`).
- Tool surface: `src/mcp/tools/knowledge_brief.rs`, `src/mcp/output_schema.rs:132`, `src/mcp/projection.rs`.
- Pinned behavior: `tests/knowledge_delta_brief.rs:448` (unknown model emits no deltas), `:452` (`no_cutoff_resolved`), `tests/knowledge_delta_catalog.rs`, `tests/knowledge_delta_quality.rs`.
- Retained measurements: `~/eggsearch-evidence/2026-12-01/knowledge-delta-ladder/measurements.json` plus its `measure.py` and the two source dumps. Recorded digests: models.dev `97a2861589ad1c449ab6233bfd3ebc4431fb7ac2c3c565918a8614d263f3c6df`, OpenRouter `77803d35a7de4834e602b64fd35b3b41ee2638ec5a89965cc25f0620d83f58cb`.

## Objective

When no vendor-published cutoff exists, resolve an operational cutoff from the highest-quality **upper-bound** evidence available, label that derivation in the response, and emit deltas against it. When only lower-bound evidence exists, emit `after_estimated_cutoff` at low confidence. When no evidence exists, keep today's behavior exactly: an unknown model is not an error, and the tool says so.

The user-visible exit: an agent asking about a model such as `muse-spark-1.3` — which has no published cutoff anywhere but is released on 2026-09-02 — receives dated developments after that bound instead of an empty list, and can see that the bound is derived rather than published.

## Current implementation evidence

- `resolve_cutoff` scans caller override, operator config, then `BUNDLED_CUTOFF_SNAPSHOT`, which contains only `verified` rows (`src/meta/knowledge_delta/snapshot.rs`). The manifest's five `no_published_cutoff` dispositions are unreachable at resolution time.
- `package_deltas` returns `Vec::new()` on the first line when the cutoff is absent (`execute.rs:651`), while the live subquery loop has already run. The call pays for retrieval and discards every dated card.
- `model_resolution` emits `status: "unknown"` with no distinction between "listed, no published cutoff" and "never listed" (`execute.rs:905`).
- `coverage.empty_state_reason` is `no_cutoff_resolved` (`execute.rs:582`), pinned by `tests/knowledge_delta_brief.rs:448-456`.
- `CatalogEntry` carries no release, family, parent, or measured-horizon fact (`catalog.rs:7-19`, `deny_unknown_fields`), so no ladder input exists today.
- Measured basis for the policy, retained at the path above: 5,388 records carry both a published cutoff and a release date; the release-to-cutoff gap has median 208 days; the unsound share of `release − offset` is 0.000 at 0 days, 0.031 at 30, 0.037 at 45, 0.039 at 60, 0.434 at 183, 0.609 at 274, and 0.717 at 365. Family release at −183 days is unsound for 0.679. Of 2,667 distinct model IDs, 1,344 carry a cutoff, 1,323 carry a release date only, and none lack a release date.

## Contract and invariants

- **Published behavior is unchanged.** The eleven verified rows resolve to the same dates, emit the same deltas with the same `kdelta_` identities, and keep `provider_official: true`.
- **A derived cutoff never claims official provenance.** `provider_official` stays false; `cutoff_basis` is `derived`; the derivation names its policy and fixed offset.
- **Only an upper bound supports `after_cutoff`.** Vendor reliable cutoff, vendor collection end, and model release date qualify. Parent-model cutoff, family first release, and measured horizon do not; they may only produce `after_estimated_cutoff`.
- **The comparison rule is untouched.** Coarser-precision comparison, strict after-cutoff semantics, and the refusal to promote a month to a day all remain as ADR-0020 defines them.
- **Delta identity is untouched.** `knowledge_delta_id(url, basis, precision, normalized_date)` stays byte-identical for a given card; the relationship label is not hashed.
- **Determinism.** Offsets and margins are integers in a versioned constant table. No response value depends on the clock, a random source, or a range.
- **Additive wire shape.** New fields only; no tool, alias, preset, or advertised-schema change. `status` keeps its `resolved`/`unknown` values.
- **Retrieval widening is not a claim.** A derived cutoff may widen `date_range` to earlier than the bound; classification always compares against the bound itself.
- **No network.** The ladder reads the bundled catalog. Nothing in this milestone fetches model metadata.

Response shape, additive to today's:

```json
{
  "model_resolution": {
    "status": "resolved",
    "cutoff_date": "2026-09-02",
    "precision": "day",
    "origin": "models_dev",
    "cutoff_basis": "derived",
    "confidence": "medium",
    "provider_official": false,
    "derivation": {
      "policy": "release_date_upper_bound",
      "policy_version": 1,
      "offset_days": 0,
      "inputs": { "release_date": "2026-09-02" }
    },
    "source": "models.dev",
    "source_url": "https://models.dev/api.json",
    "verified_at": "2026-11-20",
    "catalog_as_of": "2026-11-20"
  },
  "deltas": [
    { "temporal_relationship": "after_cutoff", "cutoff_confidence": "medium" }
  ]
}
```

## Work packages

**P1 (M) — Catalog facts and a pure derivation input.** Extend `CatalogEntry` with optional `release_date`, `family`, `parent_model_id`, `measured_horizon`, and a `fact_origin` naming how each fact was established. Validate each date at its precision, require `parent_model_id` to name a catalog row, and reject a fact dated after `verified_at`. Add `Catalog::facts(model_id)` returning an owned `CutoffFacts`. Record facts for all sixteen existing rows from the vendor page where it states one, otherwise from models.dev with `fact_origin: "secondary"`. Do not change any existing date or status.

**P2 (M) — The ladder, in `core`.** Add `CutoffBasis` (`published`/`derived`), `CutoffConfidence` (`high`/`medium_high`/`medium`/`low`/`unknown`), `DerivationPolicy` with `CUTOFF_POLICY_VERSION: u32 = 1`, and `derive_cutoff(&CutoffFacts) -> Option<DerivedCutoff>`. Rungs in order: published cutoff (no derivation); collection end, used as-is for `after_cutoff` or reduced by `COLLECTION_RESOLUTION_DAYS = 45` for `after_estimated_cutoff`; release date as-is for `after_cutoff`; then measured horizon plus `MEASURED_MARGIN_DAYS = 30`, parent cutoff, and family first release, each of which may set only `after_estimated_cutoff` and at most `medium` confidence. Extend `ResolvedCutoff` with `basis`, `confidence`, `derivation`. `core` must not depend on `meta`; the facts are passed in.

**P3 (S) — Response contract.** Extend `model_resolution` (`execute.rs:905`), add `deltas[].cutoff_confidence`, and allow `temporal_relationship: "after_estimated_cutoff"`. Emit `knowledge_brief_cutoff_derived: ...` naming the policy, offset, and confidence whenever a derived cutoff is used. Keep `no_cutoff_resolved` for the no-evidence case.

**P4 (M) — Delta production.** Replace the early return in `package_deltas` with a basis-aware gate: `after_cutoff` requires `reported_after_cutoff` against an upper-bound date; `after_estimated_cutoff` requires the same comparison against a labelled estimate and carries the lower confidence. Widen `date_range` in the live loop by `SEARCH_WINDOW_PAD_DAYS = 183` for derived cutoffs only; classification ignores the pad.

**P5 (S) — Caller policy switch.** Add `cutoff_policy` to `KnowledgeBriefArgs` with `upper_bound` (default) and `published_only`. `published_only` must reproduce today's response byte-for-byte for every model, including `no_cutoff_resolved`.

**P6 (M) — Tests and the policy ablation.** A truth table with fixtures whose true cutoff is known: for each rung, a claim is emitted only when the evidence date is after the bound, and no `after_cutoff` is emitted from a lower-bound rung. A property test asserts that any `after_cutoff` claim implies the evidence date is strictly after the known true cutoff. Extend `tests/knowledge_delta_quality.rs` with the ablation the ADR requires: per rung, recall gained and false after-claims against the frozen corpus. Pin `published_only` against the existing expectations.

**P7 (S) — Documentation.** Replace the assertion in `architecture/research.md:293` that the resolver never derives from a release date; state the bound rule and the labels in `docs/knowledge-delta-cutoffs.md`, `docs/config.md`, `docs/tool-matrix.md`, `skills/eggsearch-mcp/SKILL.md`, and `docs/knowledge-delta-evaluation.md`. Update `docs/test-inventory.md` if the case count changes.

**P8 (S) — Closure record.** Write `plans/closure/knowledge-delta/008-status.md` on the exact candidate, with the rung table, the ablation numbers, and the retained measurement digest.

## Ordering and dependencies

- **Hard:** ADR-0029 accepted. Satisfied on 2026-12-01.
- **Hard within the milestone:** P1 before P2; P2 before P3–P6.
- **Soft:** M009 supplies release and family facts at scale. P1 records facts for the existing sixteen rows, so this milestone is verifiable on its own; the motivating `muse-spark-1.3` case becomes reachable only after M009.
- **No dependency** on the index, the browser path, or the egress feature.

## Verification

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_quality
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test knowledge_delta_catalog
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test property_knowledge_delta
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Every command must be captured with its real exit status; a piped result is not a gate result. No test may require network access or credentials.

## Acceptance criteria

- With `cutoff_policy: upper_bound`, a model whose only fact is a release date resolves `cutoff_basis: derived`, `confidence: medium`, `provider_official: false`, and emits deltas for dated evidence after that date.
- A model with only a parent or family fact emits `after_estimated_cutoff` and never `after_cutoff`; a fixture with a known true cutoff demonstrates the distinction.
- A model with no facts keeps today's response exactly, including `no_cutoff_resolved` and an empty `deltas` array.
- `cutoff_policy: published_only` reproduces the pre-change response for every fixture, including the eleven published rows and the five unknown rows.
- No `after_cutoff` claim fails the known-truth property; the ablation reports zero false after-claims for the upper-bound rungs on the frozen corpus.
- `cutoff_policy_version` and every offset appear as integers in the constant table; two runs over the same inputs are byte-identical.
- The eleven published rows' deltas, identities, and ordering are unchanged.
- `make check` and all docs gates pass on the exact candidate; no new tool, argument outside `cutoff_policy`, or advertised-schema change.

## Stop conditions and non-goals

**Stop:** a rung cannot be populated without inventing a fact; the ablation finds any false `after_cutoff` for an upper-bound rung; a change would require a new MCP tool, a new preset, or a field that is not additive; the release-date facts cannot be sourced with named provenance.

**Non-goals:** changing the comparison rule, the delta identity formula, or the trust framing; inferring a cutoff from a version number, a marketing date, or a model family name; runtime metadata fetching (M009 owns build-time sync); changing the default preset membership; using the index to derive facts; measuring a model's knowledge with a benchmark.
