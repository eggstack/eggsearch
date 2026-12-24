# ADR-0029: Cutoff Evidence Tiers and Upper-Bound Derived Cutoffs

Status: accepted
Date: 2026-12-01
Accepted: 2026-12-01 — maintainer decision in the cutoff-coverage review (`go with upper-bound for claims`); this record does not implement the change
Decision owners: project maintainers
Baseline: `aef3e19713ee27eca5bc8128eee4ce36e6a68a9b` on `feat-auto-20261126-82ca75e6`

Related: ADR-0020 (cutoff-aware knowledge brief), ADR-0021 (optional local knowledge index), ADR-0006 (keyless deterministic retrieval).
Affected specification: `plans/000-long-term-specification.md` §§1–4, 7–9.
Affected subsystem: `plans/subsystems/knowledge-delta-corrective-addendum.md`.
Related implementations: `plans/implementation/knowledge-delta/008-derived-cutoff-upper-bound-ladder.md` and `009-catalog-fact-coverage-and-build-time-sync.md`.

## Context and forces

`knowledge_brief` resolves a cutoff only from caller override, operator config, or the bundled verified snapshot (`src/core/knowledge_delta.rs:513`). `package_deltas` returns no deltas when no cutoff resolves (`src/meta/knowledge_delta/execute.rs:651`), so a live call pays for retrieval and returns an empty list with `empty_state_reason: no_cutoff_resolved`. A test pins that outcome (`tests/knowledge_delta_brief.rs:448`).

The catalog holds sixteen IDs: eleven verified cutoffs and five explicit `no_published_cutoff` dispositions. Even a catalog an order of magnitude larger does not close the gap: `muse-spark-1.3` and its `-contributor` variant are listed under sixteen provider namespaces in models.dev and under OpenRouter, and neither source records a cutoff for any of them (retained in `~/eggsearch-evidence/2026-12-01/knowledge-delta-ladder/measurements.json`). Coverage and usefulness are therefore different problems.

ADR-0020 forbids inferring a cutoff from a release date, and the addendum repeats that missing cutoffs stay `unknown`. That rule protects the tool's central honesty claim: it must not tell an agent that a model cannot know something. The rule as written also discards evidence that is sound in one direction, because a true cutoff cannot be later than the model's release date.

A review of 5,388 model records with both a published cutoff and a release date measured how each candidate policy behaves. Subtracting from a release date moves the operational cutoff below the true cutoff for most models, and a claim of "after cutoff" then covers developments the model actually knows. The retained measurements report the unsound share as 0.434 at −183 days, 0.609 at −274 days, and 0.717 at −365 days, against 0.000 for the unmodified release date. A family-release rung at −183 days is unsound for 0.679 of rows.

## Decision

### Decision 1 — A post-cutoff claim requires an upper bound on the true cutoff

The tool may treat a date as an operational cutoff only when the evidence proves the true cutoff is on or before it. Admissible upper-bound evidence, in descending order of quality:

1. A vendor-published reliable knowledge cutoff. Unchanged behavior; `after_cutoff`.
2. A vendor-published training-data collection end. Usable as-is. A fixed reduction of 45 days is permitted only when the vendor states a collection end rather than a reliable-knowledge date, and it produces `after_estimated_cutoff`.
3. A model release date. Usable as-is, and never reduced for the purpose of a claim. `after_cutoff` with `provider_official: false` and medium confidence.

Lower-bound evidence never supports `after_cutoff`: a parent model's cutoff (a derivative may add data) and a model family's first release date (a later member may train later) may support only `after_estimated_cutoff` at low confidence. An empirically measured knowledge horizon is evidence of what a model knows, not of where its cutoff lies; it may be used only with a positive margin and the `after_estimated_cutoff` label.

Every derived cutoff carries its basis, confidence, and the exact policy identifier and fixed offset that produced it. Offsets are integers pinned in a versioned table; no range, random value, or wall-clock-dependent value may reach the response.

Derived cutoffs never set `provider_official: true`, never appear as a cutoff `date` in the bundled manifest, and never replace a published value; the facts they rest on (release date, family, parent) may be recorded there with their own provenance. A request may select `published_only` to restore today's behavior exactly.

### Decision 2 — The bundled catalog may be refreshed at build time

The clause in ADR-0020 that makes a catalog import command out of scope is superseded to the extent that a **build-time** catalog synchronization is permitted: a maintainer-run or dispatch-triggered generator may read published model metadata, apply the recorded policy, and commit a reviewed manifest that ships inside the binary and its release assets. Runtime model-metadata fetching remains out of scope and off by default; the MCP server still performs no metadata network call at startup.

Secondary sources may supply a resolvable cutoff only under a labelled tier with a recorded provider-of-record rule and an explicit conflict disposition. A disagreement that exceeds precision coarsening is `unresolved_conflict` and never resolves.

## Consequences

- `model_resolution` gains additive fields (`cutoff_basis`, `confidence`, `derivation`); `deltas[]` gains `cutoff_confidence` and a new `temporal_relationship` value `after_estimated_cutoff`; a `cutoff_policy` request field selects the ladder.
- The catalog schema gains optional release, family, parent, and measured-horizon facts, each with its own provenance.
- `architecture/research.md`, `docs/knowledge-delta-cutoffs.md`, `docs/config.md`, `docs/tool-matrix.md`, the MCP skill, and the evaluation record must state the bound rule and the labels.
- The comparison rule, delta identity formula, tool inventory, trust framing, and index semantics do not change.
- The five `no_published_cutoff` rows become resolvable through a derived rung once their facts are recorded; the eleven verified rows keep their published behavior.

## Alternatives considered

1. Expand the catalog only. Rejected: it leaves every uncatalogued or cutoff-less model with an empty result, including the motivating one.
2. Apply the subtractive ladder as proposed (release −6 to −12 months, family release −6 months). Rejected: measured unsound shares of 0.43 to 0.72 mean the tool would assert post-cutoff developments that the model knows, which is the failure the ADR-0020 contract exists to prevent.
3. Keep published-only and return a retrieval-only response. Retained as the `published_only` policy and as the last rung, but rejected as the default because sound evidence is available.
4. Infer the cutoff from the model version number or a family marketing date. Rejected: no evidentiary basis at any confidence.

## Acceptance criteria for this ADR

A maintainer accepts the upper-bound rule, the label vocabulary, and the build-time refresh scope, or rejects them and selects an alternative. No milestone may mark itself `ready` on the strength of a `proposed` record; this record is accepted as of 2026-12-01.
