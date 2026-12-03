# M008 Derived Cutoff Upper-Bound Ladder — Closure Evidence

Status: closed

Source plan: `plans/implementation/knowledge-delta/008-derived-cutoff-upper-bound-ladder.md`

Roadmap: `plans/subsystems/knowledge-delta-roadmap.md` M008

Decision authority: accepted ADR-0029 Decision 1 (a post-cutoff claim requires an upper bound on
the true cutoff), ADR-0020 as amended, ADR-0021. No change to the comparison rule, the identity
formula, or any published cutoff value.

## Scope

A model whose cutoff no source published resolved to `unknown`, so a `knowledge_brief` about it
could make no temporal claim at all. This milestone converts that silence into a labelled answer:

1. **Facts and a pure derivation input.** `src/core/knowledge_delta.rs` gains `CutoffFact`,
   `CutoffFacts`, `CutoffDerivation`, `DerivedCutoff`, `CutoffBasis`, `CutoffConfidence`,
   `CUTOFF_POLICY_VERSION` (1), `COLLECTION_RESOLUTION_DAYS` (45), `MEASURED_MARGIN_DAYS` (30), and
   `SEARCH_WINDOW_PAD_DAYS` (183), plus `shift_days`, `compare_dates`, `parse_implied_date`,
   `resolve_collection_end`, and `derive_cutoff`. The module stays in `core` and imports nothing
   from `meta`.
2. **The catalog records the facts.** `CatalogEntry` gains `release_date`, `family`,
   `parent_model_id`, `measured_horizon`, `fact_origin`, and `facts_as_of`. The validator rejects a
   fact at unparseable precision, a fact dated after `verified_at`, a `measured_horizon` that is not
   a day, a `parent_model_id` naming no row, and a row with facts but no provenance. `Catalog`
   gains `facts`, `family_first_release`, and `parent_cutoff`.
3. **The resolution contract.** `resolve_cutoff` takes `facts: Option<&CutoffFacts>` and a
   `CutoffPolicy`. `ResolvedCutoff` gains `basis`, `confidence`, `derivation`,
   `after_cutoff_relationship()`, and `is_derived()`.
4. **The response.** `model_resolution` publishes `cutoff_basis`, `confidence`, and `derivation`; a
   derived cutoff emits `knowledge_brief_cutoff_derived: ...`; `deltas[]` gains
   `cutoff_confidence`; a lower-bound rung labels its claims `after_estimated_cutoff`; and a derived
   cutoff widens the retrieval window by 183 days without moving the classification boundary.
5. **A policy switch.** `cutoff_policy` is advertised with `upper_bound` (default) and
   `published_only`. An unknown value reports a repair hint built from the advertised set.
6. **Tests, documentation, and closure.**

## The ladder as delivered

| Rung | Policy name | Offset | Confidence | May claim `after_cutoff` |
|---|---|---|---|---|
| Vendor collection end | `collection_end_upper_bound` | 0 | `medium_high` | yes |
| Reduced collection end (not shipped) | `collection_end_resolved` | 45 earlier | `low` | no |
| Model release date | `release_date_upper_bound` | 0 | `medium` | yes |
| Measured horizon | `measured_horizon_margin` | +30 | `low` | no |
| Parent model cutoff | `parent_cutoff_lower_bound` | 0 | `low` | no |
| Family first release | `family_first_release_lower_bound` | 0 | `low` | no |

The reduced collection-end rung is not part of the shipped ladder: production always passes
`false` to `resolve_collection_end(fact, reduced)`, so `collection_end_resolved` is unreachable in
production; the as-is bound is stricter. A recorded conflict never resolves. A fact at a coarser
precision than the rung's offset needs cannot be shifted, so the rung is skipped rather than
approximated. `published_only` stops before the ladder.

## Exact code candidate

Commit `a7cc189dcdb6198e82560cbb82186b58cce4bdfc` on `release/v0.4.5` — 42 files changed,
17,092 insertions, 539 deletions — carries M068, M069, M008, and M009 in one change set, because the
four milestones share one gated candidate. This record and the registry, roadmap, and audit entries
that name it land after that commit and change no code.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | Only an upper bound may support `after_cutoff` | `tests/knowledge_delta_catalog.rs::the_ladder_prefers_a_bound_at_or_above_the_cutoff` and `::lower_bound_rungs_may_only_label_an_estimated_cutoff`. The property `a_lower_bound_rung_labels_every_claim_as_estimated` asserts it over arbitrary dates and all three lower rungs. |
| 2 | A recorded conflict never resolves | `::a_recorded_conflict_never_resolves`, `::a_conflicted_model_never_resolves_to_a_date`, and the property `upper_bound_soundness`. |
| 3 | `published_only` reproduces the pre-ladder response | Historical byte comparison against a separate `HEAD` worktree (`/tmp/eggsearch-head`) over six probes: `published_model_published_only`, `published_gpt65_published_only`, `unknown_model`, and `derived_model_published_only` are byte-identical; `published_model` differs only by the two additive `model_resolution` keys the plan authorised; `derived_model_default` differs as intended. Retained at `~/eggsearch-evidence/2026-12-01/m008/published-only-compare.json` with `summary.json`. That worktree is gone, so this is a dated observation rather than a standing guard. The current in-repo guard compares complete response-body bytes against `tests/fixtures/m010/published-only-responses.json` in `tests/knowledge_delta_brief.rs::published_only_matches_the_pinned_response_body_bytes`, covering published `gpt-4o`, ladder-only `DeepSeek-V3.1-Terminus`, and unknown `glm-5.3`, with `catalog_as_of` pinned to 2026-12-01. |
| 4 | The ladder's order is measured, not asserted | Rung ablation on the frozen corpus: collection end admits 47 of 47 and produces 0 false `after_cutoff` claims out of 41; release date reduced by 208 days admits 0 of 47 with 0 false; the three lower rungs produce 0 `after_cutoff` claims structurally; the counterfactual bound at −240 days produces 27 false claims out of 27. Retained at `~/eggsearch-evidence/2026-12-01/m008/` and restated in `docs/knowledge-delta-evaluation.md`. |
| 5 | A caller can opt out | `cutoff_policy` is advertised, parsed, echoed, and covered by `::unknown_cutoff_policy_reports_repair` and the `knowledge_delta_quality` policy tests. |
| 6 | No published value, comparison rule, or identity formula changes | The eleven `verified` rows keep their dates, precision, sources, and aliases; `git diff` over `catalog.json` shows additions only. `tests/mcp_tool_contract.rs` re-pins the fingerprint the plan authorised and nothing else. |

## Verification

Using pinned Rust 1.89 on the candidate above:

- `make check`: exit 0 — 6,808 passed, 0 failed, 32 ignored on `--all-features`.
- `tests/knowledge_delta_catalog.rs`: 33 passed (26 at this milestone's own landing; M009's seven
  tier and documentation tests share the suite).
- `tests/knowledge_delta_brief.rs`: 25 passed.
- `tests/knowledge_delta_quality.rs`: 5 passed.
- `tests/property_knowledge_delta.rs`: 11 passed.
- `tests/mcp_tool_contract.rs`: 26 passed.
- `cargo clippy --locked --all-targets --all-features -- -D warnings`: clean.
- `cargo fmt --check` and `git diff --check`: clean.

## Deviations

1. **`CutoffDerivation`, not `DerivationPolicy`.** The plan named the struct holding `policy` and
   `policy_version` `DerivationPolicy`. It is `CutoffDerivation`, because the type also carries the
   offset, the confidence, the claim permission, and the inputs, and a name ending in `Policy`
   described the smaller thing.
2. **`fact_origin` carries a concrete source.** The plan wrote `fact_origin: "secondary"`. It
   records the actual source ID — `models_dev`, `openrouter`, or `provider_official` — so a derived
   cutoff names where its fact came from instead of asserting a tier.
3. **`facts_as_of` is additive.** The plan did not name a field recording the day the facts were
   read. Without one, a fact cannot be told apart from a fact nobody has re-checked, so every row
   carries it and the validator requires it wherever facts exist.
4. **The advertised fingerprint moved.** P5 advertised `cutoff_policy`, which grows the full
   `tools/list` from `d3244474e29b590e` / 32,662 bytes to `2497d6cf7194bedd` / 32,862 bytes. The
   compact fingerprint is unchanged (`28b4e2b35bcb18f6` / 22,113) because `knowledge_brief` declares
   no compact fields. This is the sanctioned consequence of advertising an argument, and the three
   byte guards that pin it (`mcp_schema_slimming`, `tool_surface_live`) were re-pinned to the
   measured values in the same change.
5. **The listed-versus-unlisted distinction is not emitted.** The plan's acceptance required an
   unknown-model response to stay byte-identical, and every row the catalog lists now resolves, so
   the distinction had no case to describe. It was dropped rather than emitted as a constant.
6. **The Python typed surface was not mirrored.** P5 advertised the canonical `knowledge_brief`
   argument `cutoff_policy`, and the milestone's verification was `make check` plus the Rust
   contract and `knowledge_delta_*` suites. None of those lanes builds or tests `bindings/python`,
   so the omission of `cutoff_policy` from `KnowledgeBriefRequest` lay outside the milestone's
   verification and survived until the hosted `Python native qualification` lane read it. The
   correction is python-pypi-distribution M008
   (`plans/implementation/python-pypi-distribution/008-typed-surface-parity-corrective-and-local-guard.md`),
   which mirrors the field and adds a `make check` guard over the whole class. This annotation
   records the omission; it does not reopen this milestone, whose acceptance matrix, candidate,
   and recommendation are unchanged.

## Known limitations

1. The ladder reasons about a *bound*, not about the model. A release date is an upper bound only
   because a model cannot know about text published before it existed; it says nothing about how
   much of the intervening period the model actually saw. That is why the bound carries `medium`
   confidence and is labelled as a bound.
2. `family` is a grouping key written by hand or by the generator, not a vendor fact. A wrong
   family produces a wrong `family_first_release` lower bound, which is why that rung is `low`
   confidence and may not claim `after_cutoff`.
3. The 183-day retrieval widening is deliberately generous and is retrieval-only: it changes which
   candidates are searched, never the classification. A derived cutoff therefore costs extra
   retrieval work.
4. M009 later advanced `model_resolution.catalog_as_of` from 2026-11-20 to 2026-12-01, which is the
   one field where the `published_only` byte identity recorded here no longer holds. See
   `plans/closure/knowledge-delta/009-status.md` § Compatibility.

## Compatibility and migration

Additive wire fields only: `cutoff_policy` (advertised, defaulted), `model_resolution.cutoff_basis`,
`.confidence`, `.derivation`, and `deltas[].cutoff_confidence`. All of them, and the
`knowledge_brief_cutoff_derived` warning, appear only under `cutoff_policy: upper_bound`. A caller
that passes `published_only` sees the pre-ladder response. No tool, preset, provider, or default-set
change. A model that resolved `unknown` may now resolve a derived cutoff, which changes output
values and is the purpose of the milestone.

## Recommendation

Accept M008. A model with a recorded bound now answers a temporal question with a labelled bound
instead of silence, the ladder's order is measured rather than asserted, and the rungs that could
mislabel evidence are structurally unable to.
