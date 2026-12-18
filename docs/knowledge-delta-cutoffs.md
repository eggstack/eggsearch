# Verified model knowledge cutoffs

The catalog is the offline, provenance-bearing source for model knowledge-cutoff
resolution. Its manifest lives at `src/meta/knowledge_delta/catalog.json`.

The manifest is the only source of truth. `src/meta/knowledge_delta/snapshot.rs`
projects it into the resolver table at first use, so no row is recorded twice: the
table holds every entry whose status publishes a value (`verified` and
`secondary_published`) and nothing else. The catalog is parsed once from the
embedded manifest. Runtime resolution does not fetch model metadata.

## Publisher tiers

A cutoff is published by its vendor or it is not published at all. Everything else
that restates it is a copy, and copies drift, so they are labelled rather than
trusted:

- `provider_official` with `corroboration: official_confirmed`: a human read the
  vendor's own page and recorded the wording in `note`. These are the rows this
  project stands behind, and only these are hand-maintained.
- `models_dev` with `secondary_agreement` or `secondary_single`: the value comes
  from the vendor's own namespace in the models.dev snapshot. `secondary_agreement`
  means at least one reseller namespace publishes the same value;
  `secondary_single` means none does, so the value rests on one namespace.

A secondary row never reports `provider_official: true`. A reseller namespace never
supplies a promoted value at all: it is a re-publication of unknown vintage, so it
can corroborate, and it can raise a conflict, but it cannot create a cutoff.

## Bounding facts and the derived ladder

A row may carry `release_date`, `family`, `parent_model_id`, and `measured_horizon`,
plus `fact_origin` (which source established them) and `facts_as_of` (the day they
were read). Dates are written at their own precision — `2026`, `2026-09`, or
`2026-09-02` — and a fact may not be dated after the row's `verified_at`.
`measured_horizon` must be a day date, because its margin is a day count. The
validator rejects a fact without `fact_origin` and `facts_as_of`, and a
`parent_model_id` that names no row.

The validator also holds one bound per case-folded key. A row's derived bound is
its published `date` when the row publishes one, otherwise its `release_date`. When
a folded key names rows whose bounds differ, every bounded row must be
`unresolved_conflict`; a collision whose rows record the same bound is accepted.

With `cutoff_policy: upper_bound` (the default) resolution walks:

1. A published cutoff, from the bundled table. Never derived.
2. Vendor collection end, used as-is: `collection_end_upper_bound`, offset 0,
   confidence `medium_high`, may support `after_cutoff`.
3. Model release date, used as-is: `release_date_upper_bound`, offset 0,
   confidence `medium`, may support `after_cutoff`.
4. Measured horizon plus `MEASURED_MARGIN_DAYS` (30): `measured_horizon_margin`,
   confidence `low`, labelled `after_estimated_cutoff`.
5. Parent model cutoff: `parent_cutoff_lower_bound`, offset 0, confidence `low`,
   labelled `after_estimated_cutoff`.
6. Family first release: `family_first_release_lower_bound`, offset 0, confidence
   `low`, labelled `after_estimated_cutoff`.

A row with `unresolved_conflict` never resolves, whatever facts it carries. A fact at
a coarser precision than the rung's offset needs cannot be shifted, so that rung is
skipped rather than approximated. `cutoff_policy: published_only` stops after rung 1
and does not use any derived rung. A known, non-conflicted catalog row without a published value reports `model_resolution.status: no_published_cutoff`, `cutoff_disposition: no_published_cutoff`, and `policy: published_only`; an id absent from the catalog remains `unknown` with no disposition. An empty brief with no resolved cutoff still reports `no_cutoff_resolved`.

The current bundled catalog reaches only derived rung 3 (`release_date_upper_bound`). No bundled row reaches rungs 2, 4, 5, or 6. The manifest has no collection-end, measured-horizon, or parent-model facts; each row with a family fact also has a release date, which takes precedence over the family fallback.

Rungs 2 and 3 are upper bounds: the true cutoff cannot be later than a vendor's own
collection end or than the model's release, so evidence after the bound is genuinely
new. Rungs 4 to 6 are lower bounds, so using one as the cutoff would label some
pre-cutoff evidence as new; they are reported as `after_estimated_cutoff` instead. A
derived cutoff never reports `provider_official: true`, and it emits
`knowledge_brief_cutoff_derived: ...` naming the policy, its version, the offset, and
the confidence.

The recorded measurement behind that order is retained at
`~/eggsearch-evidence/2026-12-01/knowledge-delta-ladder/measurements.json`. Over
5,388 records carrying both a published cutoff and a release date, the
release-to-cutoff gap has median 208 days, and the share where `release - offset`
would sit before the true cutoff is 0.000 at 0 days, 0.031 at 30, 0.037 at 45, and
0.434 at 183. A family's first release is unsound for 0.679 at a 183-day reduction.
That is why rungs 4 to 6 may not claim `after_cutoff`.

## Statuses

- `verified`: an official source explicitly states a model cutoff at the recorded
  precision. Hand-maintained, `provider_official`. Projected into the table.
- `secondary_published`: the vendor's own namespace in the models.dev snapshot
  publishes a cutoff and no other vendor namespace disagrees. Carries `origin`,
  `corroboration`, `source_url`, and `verified_at`. Projected into the table.
- `no_published_cutoff`: no vendor publishes a cutoff; date is empty and precision
  is `unknown`. The row still carries its bounding facts, so it resolves through the
  derived ladder instead of returning nothing.
- `unresolved_conflict`: sources disagree. The note records every competing value.
  No disputed value is used for resolution and the row is not projected.
- `alias_unconfirmed`: a possible alias cannot be tied to a canonical model ID from
  an official source.

## Resolution precedence

Resolution uses caller override > operator config > provider_official > models_dev >
openrouter, then the derived ladder described above, then `unknown`. Within a
bundled tier the model ID or a listed alias must match, through a table index built
once. Callers can provide a cutoff when a provider has not published one, and
`cutoff_policy: published_only` stops before the ladder while distinguishing a
known cutoffless row from an id absent from the catalog.

## Model ID spelling and unresolved rows

In `knowledge_brief.model_resolution`, `model_id` is the canonical ID of the matched catalog row, exactly as the catalog spells it, and is `null` when no catalog row matched. `supplied_model_id` is the caller's supplied model ID after control-character sanitization and trimming; it is `null` when no ID was supplied. The canonical field is the catalog key, while the supplied field is only a request echo.

For a catalog lookup, an exact model ID or recorded alias wins before a normalized form is tried. When exact lookup misses, `model_id_normalization_candidates` checks, in order: the case-folded ID; variants with `.` replaced by `-` and `-` replaced by `.`; each form with a leading `~` removed; each resulting form with a trailing `:free` removed; and each form with the provider prefix before the first `/` removed. A normalized form then resolves through its case-folded key only when that key names exactly one catalog row. A key that names two or more rows is ambiguous: it resolves to neither, the response reports `model_resolution.status: "unknown"` with the colliding spellings as `model_resolution.candidates`, and no row's status is adopted, so an ambiguous key can neither rescue a conflicted row nor shadow a published one. Where
one folded key names two spellings that record different release dates, both rows are
`unresolved_conflict`: the collision keeps both facts and names the other spelling and
both dates, so no folded key derives two bounds. Two lookup surfaces carry the same ids and aliases and apply the same rule — the catalog entry surface and the bundled cutoff table — so a row reachable through one under a folded spelling is reachable through the other, and a key refused by one is refused by the other. The bundled catalog is unchanged; these forms are generated during lookup. Space-separated and underscore-separated spellings are not normalized and do not resolve as variants.

A matched row with status `unresolved_conflict` remains unresolved: `model_resolution.status` reports `unresolved_conflict`, and no disputed cutoff is used. An ID absent from the catalog may include up to three deterministic `model_resolution.candidates`: catalog IDs whose normalized forms match or share a prefix with the input forms. Candidates are sorted, bounded, and use no fuzzy score or network lookup. A dated snapshot ID is a suggestion only; the resolver does not strip its date suffix to auto-resolve the base model.

## Manual cutoffs and their limits

`cutoff_override` is the only manual-cutoff path. It requires `precision`, `source`, and
`reason`; `date` is optional and nullable (omitted, `null`, or empty are accepted and a
supplied date is ignored) for `unknown`, and it is required with a matching spelling for
`day`, `month`, or `year`, and it wins over the operator
`[knowledge_delta.cutoffs]` entry and the bundled catalog. A caller-supplied cutoff reports `cutoff_basis: caller_override`, `provider_official: false`, and `confidence: unknown`; it is distinct from published and derived cutoffs. The date follows its precision:
use `YYYY-MM-DD` for `day`, `YYYY-MM` for `month`, and `YYYY` for `year`, where `YYYY` is a four-digit year from `0001` to `9999`; `unknown` needs no date. Surrounding whitespace is trimmed; any other deviation from the spelling, including trailing characters, is rejected. The advertised schema lists `day`, `month`,
`year`, and `unknown` as precision values, but the server accepts `precision` as a string.
An unknown value is rejected at runtime with a repairable `invalid_semantic_value` error
(`field: cutoff_override.precision`; `repair.accepted` lists `day`, `month`, `year`, and
`unknown`). A date that is missing, `null`, empty, or does not match its day/month/year precision is rejected with a repairable
`invalid_semantic_value` (`field: cutoff_override.date`; `repair.accepted` lists the
accepted spellings `YYYY-MM-DD`, `YYYY-MM`, and `YYYY`). Missing or wrong-typed nested
fields are rejected with a field-scoped `invalid_request` repair naming
`cutoff_override.<field>`; empty `source` or `reason` and a provided
`provider_official`/`official` source are rejected with `invalid_semantic_value` repairs on
`cutoff_override.source` or `cutoff_override.reason`; a blank `topic` is rejected with a
`topic` repair. A bare date is never accepted:
`cutoff`, `knowledge_cutoff`, and `cutoff_date` are rejected with a repairable error that
names `cutoff_override`, and `precision`, `source`, and `reason` are what the comparison
rule and the provenance record depend on, so a bare date would produce `unknown` precision and
`indeterminate` relationships.

A manual cutoff resolves the date the comparison uses; it does not create dated evidence. When a
cutoff resolves and at least one live provider succeeds but retrieval selects no card, it reports
`no_selected_sources` because no live card was date-compared. A delta still needs a provider-declared publication timestamp, so when live retrieval
returns at least one card but none carries a provider-declared timestamp the call reports
`no_dated_sources`; this requires at least one selected card and no dated card. The reason
`all_sources_at_or_before_cutoff` requires at least one dated selected card and no delta. If live
retrieval has no successful provider despite the resolved cutoff, it reports `retrieval_failed` because
no dated evidence was compared, unless the retrieval deadline cut every selected provider, in which
case the reason is `retrieval_deadline_exhausted` because the budget ended the retrieval rather than
the providers failing.
If the aggregate live deadline expires before a delta candidate is produced, the reason is
`retrieval_deadline_exhausted` with a `knowledge_brief_retrieval_deadline_exhausted: ...` warning.
`retrieval_summary.deadline_interrupted_count` counts the attempts the deadline cut, which the brief
reads from the fan-out's own attempt ledger: an attempt the deadline cut is `interrupted_by_deadline`
and keeps `error_class: timeout`, while a provider that raises its own timeout stays `timed_out`. A declared timestamp is
used even when its provider does not advertise `result_timestamps`; in that case the comparison runs
and `knowledge_brief_cutoff_unverifiable_no_timestamp_providers` marks it unverified rather than
suppressing it. That warning is emitted only when a live retrieval phase actually ran with a resolved
cutoff and its timestamp-capable provider set is empty; an index-only read emits no such warning. When no cutoff resolves at all, the call succeeds with
`empty_state_reason: no_cutoff_resolved` and a `knowledge_brief_no_cutoff_resolved` warning that
names `cutoff_override` and its precision, source, and reason (date only for day/month/year). An
undated caller override reports that reason even when live retrieval ends at the deadline or with no
successful provider, because no cutoff date resolved.

## Verification procedure

1. Start from an official provider model index or a source URL already established
   by one. Confirm the exact model ID on the official source.
2. Record a cutoff only when the official page states it verbatim. Do not infer from
   release dates, version numbers, publication dates, or secondary catalog values.
3. Preserve source granularity: a month-only statement is recorded as `YYYY-MM` with
   `month` precision; a day statement is `YYYY-MM-DD` with `day` precision. Year-only
   statements use `year`.
4. Put only the short exact cutoff wording or compact table row in `note`; record the
   canonical HTTPS page URL and the verification date in `verified_at`.
5. If no cutoff is published, use `no_published_cutoff`, empty `date`, and `unknown`
   precision. If official sources disagree, use `unresolved_conflict` and cite both
   values in the short note. Keep unconfirmed names out of aliases.

## Adding, refreshing, or superseding an entry

`verified` rows are hand-maintained: edit the record in `catalog.json`, keeping
entries sorted by `model_id`, and keep aliases exact and unique across IDs. Every
other row is generated, so do not edit it by hand — a later run overwrites it.

Refresh the generated rows and the coverage table below with:

`python3 packaging/sync-knowledge-cutoffs.py`

That fetches models.dev and OpenRouter, merges them without dropping a `verified` row
or changing its provenance, and prints a summary including the source digests. To
replay a retained snapshot instead of the network, pass `--source-dir DIR` holding
`models-dev-api.json` and `openrouter-models.json`; to check the checked-in files
without writing, run `make catalog-verify`. `make catalog-sync` is the network run and
is never part of `make check`.

Then re-run the offline validator and formatting check:

`RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --test knowledge_delta_catalog`

`RUSTUP_TOOLCHAIN=1.89.0 cargo fmt`

## Redistribution and terms

The manifest stores normalized model IDs, dates, precision, status, source links, and
compact evidence notes rather than model descriptions or copied documentation. Keep
evidence to the minimum short citation needed to support the fact, and review the
source provider's current terms before redistribution. models.dev is recorded as MIT.
OpenRouter's terms have not been verified against redistribution, so its data is used
for generation-time corroboration only: no cutoff value is taken from it.

## Coverage

The table below is generated from `catalog.json`. "Not published" means no vendor
namespace publishes a cutoff value; it is not a cutoff date. Release dates and the
`fact_origin` come from the models.dev snapshot recorded as `facts_as_of`.

<!-- generated:coverage:start -->
Generated from `src/meta/knowledge_delta/catalog.json` by `packaging/sync-knowledge-cutoffs.py`; do not edit by hand. 700 rows: 11 verified, 118 secondary published, 78 unresolved conflict, 493 with no published cutoff.

| Model ID | Cutoff | Precision | Cutoff origin | Corroboration | Release date | Status |
| --- | --- | --- | --- | --- | --- | --- |
| `DeepSeek-V3.1-Terminus` | not published | unknown | models_dev | - | 2025-09-29 | no_published_cutoff |
| `DeepSeek-V3.2-Exp` | not published | unknown | models_dev | - | 2025-10-10 | unresolved_conflict |
| `Ling-flash-2.0` | not published | unknown | models_dev | - | 2025-09-18 | no_published_cutoff |
| `MiniMax-M2` | not published | unknown | models_dev | - | 2025-10-27 | no_published_cutoff |
| `MiniMax-M2.1` | not published | unknown | models_dev | - | 2025-12-23 | unresolved_conflict |
| `MiniMax-M2.5` | not published | unknown | models_dev | - | 2026-02-12 | unresolved_conflict |
| `MiniMax-M2.5-highspeed` | not published | unknown | models_dev | - | 2026-02-13 | no_published_cutoff |
| `MiniMax-M2.7` | not published | unknown | models_dev | - | 2026-03-18 | unresolved_conflict |
| `MiniMax-M2.7-highspeed` | not published | unknown | models_dev | - | 2026-03-18 | no_published_cutoff |
| `MiniMax-M3` | not published | unknown | models_dev | - | 2026-06-01 | no_published_cutoff |
| `MiniMax-M3.1-Flash` | not published | unknown | models_dev | - | 2026-10-19 | no_published_cutoff |
| `MiniMax-M3.1-Flash-Preview` | not published | unknown | models_dev | - | 2026-09-27 | no_published_cutoff |
| `Qwen2.5-72B-Instruct` | not published | unknown | models_dev | - | 2024-09-18 | unresolved_conflict |
| `Qwen3-14B` | not published | unknown | models_dev | - | 2025-04-30 | unresolved_conflict |
| `Qwen3-VL-32B-Instruct` | not published | unknown | models_dev | - | 2025-10-21 | no_published_cutoff |
| `Qwen3-VL-32B-Thinking` | not published | unknown | models_dev | - | 2025-10-21 | no_published_cutoff |
| `Qwen3-VL-8B-Instruct` | not published | unknown | models_dev | - | 2025-10-15 | no_published_cutoff |
| `Seed-OSS-36B-Instruct` | not published | unknown | models_dev | - | 2025-09-04 | no_published_cutoff |
| `abliterated-model` | not published | unknown | models_dev | - | 2026-08-27 | no_published_cutoff |
| `abliterated-model-large` | not published | unknown | models_dev | - | 2026-08-27 | no_published_cutoff |
| `abliterated-model-large-flash` | not published | unknown | models_dev | - | 2026-10-23 | no_published_cutoff |
| `abliterated-model-large-v2` | not published | unknown | models_dev | - | 2026-08-31 | no_published_cutoff |
| `aion-2.0` | not published | unknown | models_dev | - | 2025-12-21 | no_published_cutoff |
| `aion-3.0` | not published | unknown | models_dev | - | 2026-05-05 | no_published_cutoff |
| `aion-3.0-mini` | not published | unknown | models_dev | - | 2026-05-14 | no_published_cutoff |
| `aion-3.5` | not published | unknown | models_dev | - | 2026-09-23 | no_published_cutoff |
| `aion-3.5-mini` | not published | unknown | models_dev | - | 2026-09-23 | no_published_cutoff |
| `aion-rp-llama-3.1-8b` | not published | unknown | models_dev | - | 2025-02-04 | no_published_cutoff |
| `ampersand-v0.1` | not published | unknown | models_dev | - | 2026-11-06 | no_published_cutoff |
| `apertus-70b` | not published | unknown | models_dev | - | 2025-09-02 | no_published_cutoff |
| `apex` | not published | unknown | models_dev | - | 2026-10-08 | no_published_cutoff |
| `arrow-2` | not published | unknown | models_dev | - | 2026-09-16 | no_published_cutoff |
| `arrow-2-telos` | not published | unknown | models_dev | - | 2026-09-16 | no_published_cutoff |
| `auto` | not published | unknown | models_dev | - | 2026-11-10 | no_published_cutoff |
| `beam-1.0-501b-a23b` | not published | unknown | models_dev | - | 2026-12-01 | no_published_cutoff |
| `bge-m3` | not published | unknown | models_dev | - | 2024-01-30 | no_published_cutoff |
| `bge-reranker-v2-m3` | not published | unknown | models_dev | - | 2024-03-15 | no_published_cutoff |
| `c4ai-aya-expanse-32b` | not published | unknown | models_dev | - | 2024-10-24 | no_published_cutoff |
| `c4ai-aya-vision-32b` | not published | unknown | models_dev | - | 2025-03-04 | no_published_cutoff |
| `cat-jam-free` | not published | unknown | models_dev | - | 2026-10-12 | no_published_cutoff |
| `chatgpt-4o-latest` | not published | unknown | models_dev | - | 2024-08-14 | no_published_cutoff |
| `chatgpt-image-latest` | not published | unknown | models_dev | - | 2025-12-16 | no_published_cutoff |
| `claude-3-5-haiku-20241022` | not published | unknown | models_dev | - | 2024-10-22 | unresolved_conflict |
| `claude-3-5-sonnet-20241022` | not published | unknown | models_dev | - | 2024-10-22 | unresolved_conflict |
| `claude-3-7-sonnet-20250219` | not published | unknown | models_dev | - | 2025-02-19 | unresolved_conflict |
| `claude-3-haiku-20240307` | not published | unknown | models_dev | - | 2024-03-13 | unresolved_conflict |
| `claude-fable-5` | 2026-01-31 | day | models_dev | secondary_agreement | 2026-06-09 | secondary_published |
| `claude-fable-5-1` | 2026-06 | month | models_dev | secondary_agreement | 2026-09-01 | secondary_published |
| `claude-fable-5-2` | 2026-06 | month | provider_official | official_confirmed | 2026-11-09 | verified |
| `claude-fable-latest` | not published | unknown | models_dev | - | 2026-06-09 | no_published_cutoff |
| `claude-haiku-4-5` | 2025-02-28 | day | models_dev | secondary_agreement | 2025-11-18 | secondary_published |
| `claude-haiku-4-5-20251001` | 2025-02-28 | day | models_dev | secondary_agreement | 2025-10-15 | secondary_published |
| `claude-haiku-5-5` | 2026-06 | month | provider_official | official_confirmed | 2026-10-07 | verified |
| `claude-haiku-latest` | not published | unknown | models_dev | - | 2026-04-27 | no_published_cutoff |
| `claude-opus-4-0` | not published | unknown | models_dev | - | 2025-05-22 | unresolved_conflict |
| `claude-opus-4-1` | not published | unknown | models_dev | - | 2025-08-05 | unresolved_conflict |
| `claude-opus-4-1-20250805` | not published | unknown | models_dev | - | 2025-08-05 | unresolved_conflict |
| `claude-opus-4-20250514` | not published | unknown | models_dev | - | 2025-05-22 | no_published_cutoff |
| `claude-opus-4-5` | 2025-05 | month | models_dev | secondary_agreement | 2025-11-24 | secondary_published |
| `claude-opus-4-5-20251101` | 2025-05 | month | models_dev | secondary_agreement | 2025-11-24 | secondary_published |
| `claude-opus-4-6` | 2025-05-31 | day | models_dev | secondary_agreement | 2026-02-05 | secondary_published |
| `claude-opus-4-7` | 2026-01-31 | day | models_dev | secondary_agreement | 2026-04-16 | secondary_published |
| `claude-opus-4-8` | 2026-01 | month | models_dev | secondary_agreement | 2026-05-28 | secondary_published |
| `claude-opus-5` | 2026-05 | month | models_dev | secondary_agreement | 2026-07-24 | secondary_published |
| `claude-opus-5-5` | 2026-06 | month | provider_official | official_confirmed | 2026-09-22 | verified |
| `claude-opus-latest` | not published | unknown | models_dev | - | 2026-07-06 | no_published_cutoff |
| `claude-sonnet-4-0` | not published | unknown | models_dev | - | 2025-05-22 | unresolved_conflict |
| `claude-sonnet-4-20250514` | not published | unknown | models_dev | - | 2025-05-22 | no_published_cutoff |
| `claude-sonnet-4-5` | not published | unknown | models_dev | - | 2025-11-18 | unresolved_conflict |
| `claude-sonnet-4-5-20250929` | not published | unknown | models_dev | - | 2025-09-29 | unresolved_conflict |
| `claude-sonnet-4-6` | 2025-08-31 | day | models_dev | secondary_agreement | 2026-02-17 | secondary_published |
| `claude-sonnet-5` | 2026-01-31 | day | models_dev | secondary_agreement | 2026-06-30 | secondary_published |
| `claude-sonnet-5-5` | 2026-06 | month | provider_official | official_confirmed | 2026-09-28 | verified |
| `claude-sonnet-latest` | not published | unknown | models_dev | - | 2026-04-27 | unresolved_conflict |
| `codestral-2501` | not published | unknown | models_dev | - | 2025-01-01 | no_published_cutoff |
| `codestral-2508` | not published | unknown | models_dev | - | 2025-07-30 | no_published_cutoff |
| `codestral-latest` | 2024-10 | month | models_dev | secondary_agreement | 2024-05-29 | secondary_published |
| `cohere-command-a` | not published | unknown | models_dev | - | 2025-03-13 | no_published_cutoff |
| `cohere-embed-v-4-0` | not published | unknown | models_dev | - | 2025-04-15 | no_published_cutoff |
| `cohere-embed-v3-english` | not published | unknown | models_dev | - | 2023-11-07 | no_published_cutoff |
| `cohere-embed-v3-multilingual` | not published | unknown | models_dev | - | 2023-11-07 | no_published_cutoff |
| `command-a` | not published | unknown | models_dev | - | 2025-03-13 | no_published_cutoff |
| `command-a-03-2025` | 2024-06-01 | day | models_dev | secondary_agreement | 2025-03-13 | secondary_published |
| `command-a-plus-05-2026` | 2025-04-01 | day | models_dev | secondary_agreement | 2026-05-20 | secondary_published |
| `command-a-reasoning-08-2025` | 2024-06-01 | day | models_dev | secondary_agreement | 2025-08-21 | secondary_published |
| `command-a-translate-08-2025` | 2024-06-01 | day | models_dev | secondary_agreement | 2025-08-28 | secondary_published |
| `command-a-vision-07-2025` | 2024-06-01 | day | models_dev | secondary_agreement | 2025-07-31 | secondary_published |
| `command-r-08-2024` | 2024-06-01 | day | models_dev | secondary_agreement | 2024-08-30 | secondary_published |
| `command-r-plus-08-2024` | 2024-06-01 | day | models_dev | secondary_agreement | 2024-08-30 | secondary_published |
| `command-r7b-12-2024` | 2024-06-01 | day | models_dev | secondary_agreement | 2024-12-13 | secondary_published |
| `command-r7b-arabic-02-2025` | 2024-06-01 | day | models_dev | secondary_single | 2025-02-27 | secondary_published |
| `crouton-alpha-free` | not published | unknown | models_dev | - | 2026-11-03 | no_published_cutoff |
| `cydonia-24b-v4.1` | not published | unknown | models_dev | - | 2025-09-27 | no_published_cutoff |
| `daisyrose-27b` | not published | unknown | models_dev | - | 2026-11-21 | no_published_cutoff |
| `deep-research-max-preview-04-2026` | 2025-01 | month | models_dev | secondary_agreement | 2026-04-21 | secondary_published |
| `deep-research-preview-04-2026` | 2025-01 | month | models_dev | secondary_agreement | 2026-04-21 | secondary_published |
| `deepseek-chat` | not published | unknown | models_dev | - | 2025-12-01 | no_published_cutoff |
| `deepseek-chat-v3-0324` | not published | unknown | models_dev | - | 2025-03-24 | no_published_cutoff |
| `deepseek-chat-v3.1` | not published | unknown | models_dev | - | 2025-08-21 | no_published_cutoff |
| `deepseek-flash` | not published | unknown | provider_official | - | 2026-10-17 | no_published_cutoff |
| `deepseek-flash-latest` | not published | unknown | models_dev | - | 2026-09-14 | no_published_cutoff |
| `deepseek-ocr-2` | not published | unknown | models_dev | - | 2026-01-27 | no_published_cutoff |
| `deepseek-pro-latest` | not published | unknown | models_dev | - | 2026-09-14 | no_published_cutoff |
| `deepseek-r1` | not published | unknown | models_dev | - | 2025-01-20 | unresolved_conflict |
| `deepseek-r1-0528` | not published | unknown | models_dev | - | 2025-05-28 | unresolved_conflict |
| `deepseek-reasoner` | not published | unknown | models_dev | - | 2025-12-01 | unresolved_conflict |
| `deepseek-tng-r1t2-chimera` | not published | unknown | models_dev | - | 2025-07-02 | no_published_cutoff |
| `deepseek-v3` | not published | unknown | models_dev | - | 2024-12-26 | unresolved_conflict |
| `deepseek-v3-0324` | not published | unknown | models_dev | - | 2025-03-24 | no_published_cutoff |
| `deepseek-v3.1` | not published | unknown | models_dev | - | 2025-08-21 | no_published_cutoff |
| `deepseek-v3.1-terminus` | not published | unknown | models_dev | - | 2025-09-29 | unresolved_conflict |
| `deepseek-v3.2` | not published | unknown | models_dev | - | 2025-12-01 | unresolved_conflict |
| `deepseek-v3.2-exp` | not published | unknown | models_dev | - | 2025-09-29 | unresolved_conflict |
| `deepseek-v3.2-exp-thinking` | not published | unknown | models_dev | - | 2025-09-29 | no_published_cutoff |
| `deepseek-v3.2-speciale` | not published | unknown | models_dev | - | 2025-12-01 | no_published_cutoff |
| `deepseek-v4-flash` | not published | unknown | models_dev | - | 2026-04-24 | no_published_cutoff |
| `deepseek-v4-flash-0423` | not published | unknown | models_dev | - | 2026-04-23 | no_published_cutoff |
| `deepseek-v4-flash-0731` | 2025-05 | month | models_dev | secondary_agreement | 2026-07-31 | secondary_published |
| `deepseek-v4-flash-latest` | not published | unknown | models_dev | - | 2026-08-02 | no_published_cutoff |
| `deepseek-v4-flash-vision-exp` | not published | unknown | models_dev | - | 2026-08-21 | no_published_cutoff |
| `deepseek-v4-pro` | not published | unknown | models_dev | - | 2026-08-13 | unresolved_conflict |
| `deepseek-v4-pro-0423` | not published | unknown | models_dev | - | 2026-04-23 | no_published_cutoff |
| `deepseek-v4-pro-0813` | not published | unknown | models_dev | - | 2026-08-13 | no_published_cutoff |
| `deepseek-v4.1-flash` | not published | unknown | models_dev | - | 2026-09-10 | no_published_cutoff |
| `deepseek-v4.1-flash-1017` | 2025-05 | month | models_dev | secondary_agreement | 2026-11-16 | secondary_published |
| `deepseek-v4.1-flash-1017-ultrafast` | not published | unknown | models_dev | - | 2026-11-06 | no_published_cutoff |
| `deepseek-v4.1-flash-1017-uncensored` | not published | unknown | models_dev | - | 2026-10-28 | no_published_cutoff |
| `deepseek-v4.1-flash-cyber` | not published | unknown | models_dev | - | 2026-10-29 | no_published_cutoff |
| `deepseek-v4.1-flash-latest` | not published | unknown | models_dev | - | 2026-10-17 | no_published_cutoff |
| `deepseek-v4.1-flash-uncensored` | not published | unknown | models_dev | - | 2026-11-09 | no_published_cutoff |
| `devstral-2512` | not published | unknown | models_dev | - | 2025-12-09 | no_published_cutoff |
| `devstral-medium-latest` | not published | unknown | models_dev | - | 2025-12-02 | no_published_cutoff |
| `diffusiongemma-26b-a4b-it` | not published | unknown | models_dev | - | 2026-06-09 | no_published_cutoff |
| `dolphin-mistral-24b-venice-edition` | not published | unknown | models_dev | - | 2025-07-09 | no_published_cutoff |
| `ember-1` | not published | unknown | models_dev | - | 2026-09-22 | no_published_cutoff |
| `ergo-1.0` | not published | unknown | models_dev | - | 2026-12-01 | no_published_cutoff |
| `ernie-5.5-flash-preview:free` | not published | unknown | models_dev | - | 2026-11-10 | no_published_cutoff |
| `ernie-light-dt-1.0-intl` | not published | unknown | models_dev | - | 2026-11-11 | no_published_cutoff |
| `evolve-beta` | not published | unknown | models_dev | - | 2026-11-25 | no_published_cutoff |
| `extract` | not published | unknown | models_dev | - | 2026-10-13 | no_published_cutoff |
| `flint-v1.0` | not published | unknown | models_dev | - | 2026-11-16 | no_published_cutoff |
| `flint-v1.0:free` | not published | unknown | models_dev | - | 2026-10-21 | no_published_cutoff |
| `flux-2-klein-4b` | not published | unknown | models_dev | - | 2026-01-15 | no_published_cutoff |
| `free` | not published | unknown | models_dev | - | 2026-08-27 | no_published_cutoff |
| `fugu-max` | not published | unknown | models_dev | - | 2026-09-11 | no_published_cutoff |
| `fugu-ultra` | not published | unknown | models_dev | - | 2026-06-15 | no_published_cutoff |
| `fugu-ultra-v2` | not published | unknown | models_dev | - | 2026-09-11 | no_published_cutoff |
| `fusion` | not published | unknown | models_dev | - | 2026-06-15 | no_published_cutoff |
| `gemini-2.0-flash-lite` | not published | unknown | models_dev | - | 2025-02-25 | unresolved_conflict |
| `gemini-2.5-flash` | 2025-01 | month | models_dev | secondary_agreement | 2025-06-17 | secondary_published |
| `gemini-2.5-flash-image` | 2025-06 | month | models_dev | secondary_agreement | 2025-10-02 | secondary_published |
| `gemini-2.5-flash-lite` | 2025-01 | month | models_dev | secondary_agreement | 2025-07-22 | secondary_published |
| `gemini-2.5-flash-preview-tts` | 2025-01 | month | models_dev | secondary_single | 2025-05-01 | secondary_published |
| `gemini-2.5-pro` | 2025-01 | month | models_dev | secondary_agreement | 2025-06-17 | secondary_published |
| `gemini-2.5-pro-preview` | not published | unknown | models_dev | - | 2025-06-05 | no_published_cutoff |
| `gemini-2.5-pro-preview-tts` | 2025-01 | month | models_dev | secondary_single | 2025-05-01 | secondary_published |
| `gemini-3-flash` | not published | unknown | models_dev | - | 2025-12-17 | no_published_cutoff |
| `gemini-3-flash-preview` | 2025-01 | month | models_dev | secondary_agreement | 2025-12-17 | secondary_published |
| `gemini-3-pro-image` | 2025-01 | month | models_dev | secondary_agreement | 2026-05-28 | secondary_published |
| `gemini-3-pro-image-preview` | not published | unknown | models_dev | - | 2025-11-20 | unresolved_conflict |
| `gemini-3-pro-preview` | not published | unknown | models_dev | - | 2025-11-18 | unresolved_conflict |
| `gemini-3.1-flash-image` | 2025-01 | month | models_dev | secondary_agreement | 2026-05-28 | secondary_published |
| `gemini-3.1-flash-image-preview` | not published | unknown | models_dev | - | 2026-02-26 | no_published_cutoff |
| `gemini-3.1-flash-lite` | 2025-01 | month | models_dev | secondary_agreement | 2026-05-07 | secondary_published |
| `gemini-3.1-flash-lite-image` | 2025-01 | month | models_dev | secondary_agreement | 2026-06-30 | secondary_published |
| `gemini-3.1-flash-lite-preview` | not published | unknown | models_dev | - | 2026-03-03 | no_published_cutoff |
| `gemini-3.1-flash-live-preview` | 2025-01 | month | models_dev | secondary_single | 2026-03-26 | secondary_published |
| `gemini-3.1-flash-tts-preview` | 2025-01 | month | models_dev | secondary_single | 2026-04-15 | secondary_published |
| `gemini-3.1-pro-preview` | 2025-01 | month | models_dev | secondary_agreement | 2026-02-19 | secondary_published |
| `gemini-3.1-pro-preview-customtools` | 2025-01 | month | models_dev | secondary_agreement | 2026-02-19 | secondary_published |
| `gemini-3.5-flash` | 2025-01 | month | models_dev | secondary_agreement | 2026-05-19 | secondary_published |
| `gemini-3.5-flash-lite` | 2026-03 | month | models_dev | secondary_agreement | 2026-07-21 | secondary_published |
| `gemini-3.5-live-translate-preview` | 2025-01 | month | models_dev | secondary_single | 2026-06-09 | secondary_published |
| `gemini-3.6-flash` | 2026-03 | month | models_dev | secondary_agreement | 2026-07-21 | secondary_published |
| `gemini-3.7-flash` | 2026-03 | month | models_dev | secondary_agreement | 2026-08-13 | secondary_published |
| `gemini-3.8-flash` | not published | unknown | models_dev | - | 2026-09-02 | no_published_cutoff |
| `gemini-3.8-flash-lite-tts` | not published | unknown | models_dev | - | 2026-09-22 | no_published_cutoff |
| `gemini-4-argon` | 2026-03 | month | models_dev | secondary_agreement | 2026-10-13 | secondary_published |
| `gemini-4-carbon` | 2026-03 | month | models_dev | secondary_agreement | 2026-11-10 | secondary_published |
| `gemini-4-hydrogen` | 2026-03 | month | models_dev | secondary_agreement | 2026-11-12 | secondary_published |
| `gemini-4-neon` | 2026-03 | month | models_dev | secondary_agreement | 2026-11-18 | secondary_published |
| `gemini-carbon-latest` | not published | unknown | models_dev | - | 2026-11-30 | no_published_cutoff |
| `gemini-embedding-001` | 2025-05 | month | models_dev | secondary_agreement | 2025-07-14 | secondary_published |
| `gemini-embedding-2` | 2025-11 | month | models_dev | secondary_agreement | 2026-04-22 | secondary_published |
| `gemini-flash-latest` | not published | unknown | models_dev | - | 2026-09-02 | unresolved_conflict |
| `gemini-flash-lite-latest` | 2026-03 | month | models_dev | secondary_agreement | 2026-07-21 | secondary_published |
| `gemini-hydrogen-latest` | not published | unknown | models_dev | - | 2026-11-30 | no_published_cutoff |
| `gemini-nano-banana-2.1` | not published | unknown | models_dev | - | 2026-10-06 | no_published_cutoff |
| `gemini-neon-latest` | not published | unknown | models_dev | - | 2026-11-30 | no_published_cutoff |
| `gemini-omni-1.1-flash` | not published | unknown | models_dev | - | 2026-08-27 | no_published_cutoff |
| `gemini-omni-1.2-flash` | not published | unknown | models_dev | - | 2026-11-05 | no_published_cutoff |
| `gemini-omni-flash-preview` | not published | unknown | models_dev | - | 2026-06-30 | no_published_cutoff |
| `gemini-pro-latest` | not published | unknown | models_dev | - | 2026-07-06 | no_published_cutoff |
| `gemma-2-27b-it` | not published | unknown | models_dev | - | 2024-07-13 | no_published_cutoff |
| `gemma-3-12b-it` | not published | unknown | models_dev | - | 2025-03-12 | unresolved_conflict |
| `gemma-3-27b-it` | not published | unknown | models_dev | - | 2025-03-12 | no_published_cutoff |
| `gemma-3-4b-it` | not published | unknown | models_dev | - | 2025-03-12 | no_published_cutoff |
| `gemma-4-12b-it` | not published | unknown | models_dev | - | 2026-06-09 | no_published_cutoff |
| `gemma-4-26b-a4b-it` | not published | unknown | models_dev | - | 2026-04-02 | no_published_cutoff |
| `gemma-4-31b-it` | not published | unknown | models_dev | - | 2026-04-02 | unresolved_conflict |
| `gemma-4-E4B-it` | not published | unknown | models_dev | - | 2026-04-02 | no_published_cutoff |
| `gemma-sea-lion-v4-27b-it` | not published | unknown | models_dev | - | 2025-09-23 | no_published_cutoff |
| `glimpse-1.0` | not published | unknown | models_dev | - | 2026-10-16 | no_published_cutoff |
| `glm-4-32b-0414-128k` | not published | unknown | models_dev | - | 2025-04-14 | no_published_cutoff |
| `glm-4.5` | 2025-04 | month | models_dev | secondary_agreement | 2025-07-28 | secondary_published |
| `glm-4.5-air` | 2025-04 | month | models_dev | secondary_agreement | 2025-07-28 | secondary_published |
| `glm-4.5-airx` | not published | unknown | models_dev | - | 2025-07-28 | no_published_cutoff |
| `glm-4.5-flash` | 2025-04 | month | models_dev | secondary_agreement | 2025-07-28 | secondary_published |
| `glm-4.5-x` | not published | unknown | models_dev | - | 2025-07-28 | no_published_cutoff |
| `glm-4.5v` | 2025-04 | month | models_dev | secondary_agreement | 2025-08-11 | secondary_published |
| `glm-4.6` | 2025-04 | month | models_dev | secondary_agreement | 2025-09-30 | secondary_published |
| `glm-4.6v` | 2025-04 | month | models_dev | secondary_agreement | 2025-12-08 | secondary_published |
| `glm-4.6v-flash` | not published | unknown | models_dev | - | 2025-12-08 | no_published_cutoff |
| `glm-4.6v-flashx` | not published | unknown | models_dev | - | 2025-12-08 | no_published_cutoff |
| `glm-4.7` | 2025-04 | month | models_dev | secondary_agreement | 2025-12-22 | secondary_published |
| `glm-4.7-flash` | 2025-04 | month | models_dev | secondary_agreement | 2026-01-19 | secondary_published |
| `glm-4.7-flashx` | 2025-04 | month | models_dev | secondary_agreement | 2026-01-19 | secondary_published |
| `glm-5` | not published | unknown | models_dev | - | 2026-02-12 | no_published_cutoff |
| `glm-5-turbo` | not published | unknown | models_dev | - | 2026-03-16 | no_published_cutoff |
| `glm-5.1` | not published | unknown | models_dev | - | 2026-04-07 | no_published_cutoff |
| `glm-5.2` | not published | unknown | provider_official | - | 2026-06-13 | no_published_cutoff |
| `glm-5.3` | not published | unknown | provider_official | - | 2026-08-14 | no_published_cutoff |
| `glm-5.3-flash` | not published | unknown | models_dev | - | 2026-11-12 | no_published_cutoff |
| `glm-5.3-flash-uncensored` | not published | unknown | models_dev | - | 2026-10-23 | no_published_cutoff |
| `glm-5.3-flashx` | not published | unknown | models_dev | - | 2026-09-18 | no_published_cutoff |
| `glm-5.3-flashx-legal` | not published | unknown | models_dev | - | 2026-11-02 | no_published_cutoff |
| `glm-5.3-prime` | not published | unknown | models_dev | - | 2026-09-23 | no_published_cutoff |
| `glm-5.3-uncensored` | not published | unknown | models_dev | - | 2026-11-25 | no_published_cutoff |
| `glm-5.4` | not published | unknown | models_dev | - | 2026-11-23 | no_published_cutoff |
| `glm-5v-turbo` | not published | unknown | models_dev | - | 2026-04-01 | no_published_cutoff |
| `glm-flash-latest` | not published | unknown | models_dev | - | 2026-08-27 | no_published_cutoff |
| `glm-latest` | not published | unknown | models_dev | - | 2026-08-19 | no_published_cutoff |
| `glyph-cluster` | not published | unknown | models_dev | - | 2026-10-07 | no_published_cutoff |
| `gpt-3.5-turbo` | not published | unknown | models_dev | - | 2023-03-01 | no_published_cutoff |
| `gpt-3.5-turbo-0125` | not published | unknown | models_dev | - | 2024-01-25 | no_published_cutoff |
| `gpt-3.5-turbo-0613` | not published | unknown | models_dev | - | 2024-01-25 | no_published_cutoff |
| `gpt-3.5-turbo-1106` | not published | unknown | models_dev | - | 2023-11-06 | no_published_cutoff |
| `gpt-3.5-turbo-16k` | not published | unknown | models_dev | - | 2023-08-28 | no_published_cutoff |
| `gpt-3.5-turbo-instruct` | not published | unknown | models_dev | - | 2023-09-21 | no_published_cutoff |
| `gpt-4` | not published | unknown | models_dev | - | 2023-11-06 | no_published_cutoff |
| `gpt-4-turbo` | not published | unknown | models_dev | - | 2023-11-06 | no_published_cutoff |
| `gpt-4-turbo-vision` | not published | unknown | models_dev | - | 2023-11-06 | no_published_cutoff |
| `gpt-4.1` | 2024-04 | month | models_dev | secondary_agreement | 2025-04-14 | secondary_published |
| `gpt-4.1-mini` | 2024-04 | month | models_dev | secondary_agreement | 2025-04-14 | secondary_published |
| `gpt-4.1-nano` | not published | unknown | models_dev | - | 2025-04-14 | unresolved_conflict |
| `gpt-4o` | 2023-09 | month | models_dev | secondary_agreement | 2024-05-13 | secondary_published |
| `gpt-4o-2024-05-13` | not published | unknown | models_dev | - | 2024-05-13 | no_published_cutoff |
| `gpt-4o-2024-08-06` | 2023-09 | month | models_dev | secondary_agreement | 2024-08-06 | secondary_published |
| `gpt-4o-2024-11-20` | 2023-09 | month | models_dev | secondary_agreement | 2024-11-20 | secondary_published |
| `gpt-4o-mini` | 2023-09 | month | models_dev | secondary_agreement | 2024-07-18 | secondary_published |
| `gpt-4o-mini-transcribe` | not published | unknown | models_dev | - | 2025-03-20 | no_published_cutoff |
| `gpt-4o-transcribe` | not published | unknown | models_dev | - | 2025-03-20 | no_published_cutoff |
| `gpt-5` | 2024-09-30 | day | models_dev | secondary_agreement | 2025-08-07 | secondary_published |
| `gpt-5-chat-latest` | not published | unknown | models_dev | - | 2025-08-07 | unresolved_conflict |
| `gpt-5-codex` | not published | unknown | models_dev | - | 2025-09-15 | unresolved_conflict |
| `gpt-5-image` | not published | unknown | models_dev | - | 2025-10-14 | no_published_cutoff |
| `gpt-5-mini` | 2024-05-30 | day | models_dev | secondary_agreement | 2025-08-07 | secondary_published |
| `gpt-5-nano` | 2024-05-30 | day | models_dev | secondary_agreement | 2025-08-07 | secondary_published |
| `gpt-5-pro` | 2024-09-30 | day | models_dev | secondary_agreement | 2025-10-06 | secondary_published |
| `gpt-5-search-api` | not published | unknown | models_dev | - | 2025-10-14 | no_published_cutoff |
| `gpt-5.1` | 2024-09-30 | day | models_dev | secondary_agreement | 2025-11-14 | secondary_published |
| `gpt-5.1-chat-latest` | not published | unknown | models_dev | - | 2025-11-13 | unresolved_conflict |
| `gpt-5.1-codex` | not published | unknown | models_dev | - | 2025-11-14 | unresolved_conflict |
| `gpt-5.1-codex-max` | not published | unknown | models_dev | - | 2025-11-13 | no_published_cutoff |
| `gpt-5.1-codex-mini` | not published | unknown | models_dev | - | 2025-11-14 | unresolved_conflict |
| `gpt-5.1-thinking` | not published | unknown | models_dev | - | 2025-11-12 | no_published_cutoff |
| `gpt-5.1-thinking-fast` | not published | unknown | models_dev | - | 2025-11-12 | no_published_cutoff |
| `gpt-5.2` | 2025-08-31 | day | models_dev | secondary_agreement | 2025-12-11 | secondary_published |
| `gpt-5.2-chat-latest` | not published | unknown | models_dev | - | 2025-12-11 | no_published_cutoff |
| `gpt-5.2-codex` | not published | unknown | models_dev | - | 2026-01-14 | no_published_cutoff |
| `gpt-5.2-pro` | 2025-08-31 | day | models_dev | secondary_agreement | 2025-12-11 | secondary_published |
| `gpt-5.3-chat-latest` | not published | unknown | models_dev | - | 2026-03-03 | no_published_cutoff |
| `gpt-5.3-codex` | 2025-08-31 | day | models_dev | secondary_agreement | 2026-02-24 | secondary_published |
| `gpt-5.3-codex-spark` | not published | unknown | models_dev | - | 2026-02-05 | no_published_cutoff |
| `gpt-5.4` | 2025-08-31 | day | models_dev | secondary_agreement | 2026-03-05 | secondary_published |
| `gpt-5.4-image-2` | not published | unknown | models_dev | - | 2026-04-21 | no_published_cutoff |
| `gpt-5.4-mini` | 2025-08-31 | day | models_dev | secondary_agreement | 2026-03-17 | secondary_published |
| `gpt-5.4-nano` | 2025-08-31 | day | models_dev | secondary_agreement | 2026-03-17 | secondary_published |
| `gpt-5.4-pro` | 2025-08-31 | day | models_dev | secondary_agreement | 2026-03-05 | secondary_published |
| `gpt-5.5` | 2025-12-01 | day | provider_official | official_confirmed | 2026-04-23 | verified |
| `gpt-5.5-instant` | not published | unknown | models_dev | - | 2026-05-05 | no_published_cutoff |
| `gpt-5.5-pro` | 2025-12-01 | day | models_dev | secondary_agreement | 2026-04-23 | secondary_published |
| `gpt-5.6-cyber` | 2026-02-16 | day | models_dev | secondary_single | 2026-08-07 | secondary_published |
| `gpt-5.6-luna` | 2026-02-16 | day | models_dev | secondary_agreement | 2026-07-09 | secondary_published |
| `gpt-5.6-sol` | 2026-02-16 | day | models_dev | secondary_agreement | 2026-08-07 | secondary_published |
| `gpt-5.6-terra` | 2026-02-16 | day | models_dev | secondary_agreement | 2026-07-09 | secondary_published |
| `gpt-6-astra` | 2026-04-30 | day | provider_official | official_confirmed | 2026-09-04 | verified |
| `gpt-6-astra-fast` | not published | unknown | models_dev | - | 2026-09-04 | no_published_cutoff |
| `gpt-6-astra-healthcare` | 2026-04-30 | day | models_dev | secondary_agreement | 2026-11-24 | secondary_published |
| `gpt-6-luna` | 2026-05-18 | day | provider_official | official_confirmed | 2026-09-22 | verified |
| `gpt-6-sol` | 2026-04-20 | day | models_dev | secondary_agreement | 2026-09-22 | secondary_published |
| `gpt-6.1-sol` | 2026-04-30 | day | models_dev | secondary_agreement | 2026-09-29 | secondary_published |
| `gpt-6.1-sol-healthcare` | 2026-04-30 | day | models_dev | secondary_agreement | 2026-11-24 | secondary_published |
| `gpt-6.1-terra` | 2026-06-01 | day | provider_official | official_confirmed | 2026-10-26 | verified |
| `gpt-6.2-astra` | 2026-05-18 | day | provider_official | official_confirmed | 2026-11-17 | verified |
| `gpt-6.2-astra-healthcare` | 2026-05-18 | day | models_dev | secondary_agreement | 2026-11-24 | secondary_published |
| `gpt-6.2-sol` | 2026-06-01 | day | provider_official | official_confirmed | 2026-11-17 | verified |
| `gpt-6.2-sol-healthcare` | 2026-06-01 | day | models_dev | secondary_agreement | 2026-11-24 | secondary_published |
| `gpt-astra-latest` | not published | unknown | models_dev | - | 2026-09-11 | no_published_cutoff |
| `gpt-audio` | not published | unknown | models_dev | - | 2025-08-28 | no_published_cutoff |
| `gpt-audio-mini` | not published | unknown | models_dev | - | 2025-10-06 | no_published_cutoff |
| `gpt-chat-latest` | not published | unknown | models_dev | - | 2026-05-05 | no_published_cutoff |
| `gpt-image-1` | not published | unknown | models_dev | - | 2025-04-24 | no_published_cutoff |
| `gpt-image-1-mini` | not published | unknown | models_dev | - | 2025-10-06 | no_published_cutoff |
| `gpt-image-1.5` | not published | unknown | models_dev | - | 2025-11-25 | no_published_cutoff |
| `gpt-image-2` | not published | unknown | models_dev | - | 2026-04-21 | no_published_cutoff |
| `gpt-image-2.5-flare` | not published | unknown | models_dev | - | 2026-09-08 | no_published_cutoff |
| `gpt-image-2.5-sunburst` | not published | unknown | models_dev | - | 2026-09-08 | no_published_cutoff |
| `gpt-live-transcribe` | not published | unknown | models_dev | - | 2026-07-28 | no_published_cutoff |
| `gpt-luna-latest` | not published | unknown | models_dev | - | 2026-09-11 | no_published_cutoff |
| `gpt-mini-latest` | not published | unknown | models_dev | - | 2026-04-27 | no_published_cutoff |
| `gpt-oss-120b` | not published | unknown | models_dev | - | 2025-08-05 | unresolved_conflict |
| `gpt-oss-20b` | not published | unknown | models_dev | - | 2025-08-05 | unresolved_conflict |
| `gpt-oss-safeguard-120b` | not published | unknown | models_dev | - | 2025-10-29 | no_published_cutoff |
| `gpt-oss-safeguard-20b` | not published | unknown | models_dev | - | 2025-10-29 | no_published_cutoff |
| `gpt-sol-latest` | not published | unknown | models_dev | - | 2026-09-11 | no_published_cutoff |
| `gpt-terra-latest` | not published | unknown | models_dev | - | 2026-09-11 | no_published_cutoff |
| `gpt-transcribe` | not published | unknown | models_dev | - | 2026-07-28 | no_published_cutoff |
| `granite-4-h-micro` | not published | unknown | models_dev | - | 2025-10-02 | no_published_cutoff |
| `granite-4.2-8b` | not published | unknown | models_dev | - | 2026-08-25 | no_published_cutoff |
| `grok-3` | not published | unknown | models_dev | - | 2025-04-11 | no_published_cutoff |
| `grok-3-mini` | not published | unknown | models_dev | - | 2025-04-11 | no_published_cutoff |
| `grok-4` | not published | unknown | models_dev | - | 2025-07-10 | no_published_cutoff |
| `grok-4-1-fast-non-reasoning` | not published | unknown | models_dev | - | 2025-06-27 | no_published_cutoff |
| `grok-4-1-fast-reasoning` | not published | unknown | models_dev | - | 2025-11-19 | no_published_cutoff |
| `grok-4-20-non-reasoning` | not published | unknown | models_dev | - | 2026-04-08 | no_published_cutoff |
| `grok-4-20-reasoning` | not published | unknown | models_dev | - | 2026-04-08 | no_published_cutoff |
| `grok-4-fast-non-reasoning` | not published | unknown | models_dev | - | 2025-09-19 | unresolved_conflict |
| `grok-4-fast-reasoning` | not published | unknown | models_dev | - | 2025-09-19 | unresolved_conflict |
| `grok-4.1-fast` | not published | unknown | models_dev | - | 2025-11-19 | no_published_cutoff |
| `grok-4.1-fast-reasoning` | not published | unknown | models_dev | - | 2025-11-19 | unresolved_conflict |
| `grok-4.20` | not published | unknown | models_dev | - | 2026-03-31 | no_published_cutoff |
| `grok-4.20-0309-non-reasoning` | not published | unknown | models_dev | - | 2026-03-09 | no_published_cutoff |
| `grok-4.20-0309-reasoning` | not published | unknown | models_dev | - | 2026-03-09 | no_published_cutoff |
| `grok-4.20-multi-agent` | not published | unknown | models_dev | - | 2026-03-31 | no_published_cutoff |
| `grok-4.20-multi-agent-0309` | not published | unknown | models_dev | - | 2026-03-09 | no_published_cutoff |
| `grok-4.20-multi-agent-beta` | not published | unknown | models_dev | - | 2026-03-11 | no_published_cutoff |
| `grok-4.20-non-reasoning-beta` | not published | unknown | models_dev | - | 2026-03-11 | no_published_cutoff |
| `grok-4.20-reasoning-beta` | not published | unknown | models_dev | - | 2026-03-11 | no_published_cutoff |
| `grok-4.3` | not published | unknown | models_dev | - | 2026-04-17 | no_published_cutoff |
| `grok-4.5` | not published | unknown | models_dev | - | 2026-07-08 | no_published_cutoff |
| `grok-4.6` | 2026-02-01 | day | models_dev | secondary_agreement | 2026-08-12 | secondary_published |
| `grok-4.7` | 2026-05 | month | provider_official | official_confirmed | 2026-09-21 | verified |
| `grok-build-0.1` | not published | unknown | models_dev | - | 2026-04-16 | no_published_cutoff |
| `grok-code-fast-1` | not published | unknown | models_dev | - | 2025-08-28 | unresolved_conflict |
| `grok-imagine-image` | not published | unknown | models_dev | - | 2026-01-28 | no_published_cutoff |
| `grok-imagine-image-2.0` | not published | unknown | models_dev | - | 2026-08-07 | no_published_cutoff |
| `grok-imagine-video` | not published | unknown | models_dev | - | 2026-01-28 | no_published_cutoff |
| `grok-imagine-video-1.5` | not published | unknown | models_dev | - | 2026-05-30 | no_published_cutoff |
| `grok-imagine-video-1.5-lite` | not published | unknown | models_dev | - | 2026-10-01 | no_published_cutoff |
| `grok-latest` | not published | unknown | models_dev | - | 2026-07-08 | no_published_cutoff |
| `grok-tts` | not published | unknown | models_dev | - | 2026-03-16 | no_published_cutoff |
| `happyhorse-1.1-i2v` | not published | unknown | models_dev | - | 2026-07-17 | no_published_cutoff |
| `happyhorse-1.1-r2v` | not published | unknown | models_dev | - | 2026-07-17 | no_published_cutoff |
| `happyhorse-1.1-t2v` | not published | unknown | models_dev | - | 2026-07-17 | no_published_cutoff |
| `hemmingway-1` | not published | unknown | models_dev | - | 2026-11-30 | no_published_cutoff |
| `hemmingway-1.5` | not published | unknown | models_dev | - | 2026-11-30 | no_published_cutoff |
| `hermes-2-pro-llama-3-8b` | not published | unknown | models_dev | - | 2024-04-30 | no_published_cutoff |
| `hermes-4-405b` | not published | unknown | models_dev | - | 2025-08-26 | no_published_cutoff |
| `hy-mt2-1.8b` | not published | unknown | models_dev | - | 2026-05-21 | no_published_cutoff |
| `hy-mt2-30b-a3b` | not published | unknown | models_dev | - | 2026-05-21 | no_published_cutoff |
| `hy-mt2-7b` | not published | unknown | models_dev | - | 2026-05-21 | no_published_cutoff |
| `hy-mt2-lite` | not published | unknown | models_dev | - | 2026-06-12 | no_published_cutoff |
| `hy-mt2-plus` | not published | unknown | models_dev | - | 2026-06-12 | no_published_cutoff |
| `hy-mt2-pro` | not published | unknown | models_dev | - | 2026-05-21 | no_published_cutoff |
| `hy3` | not published | unknown | models_dev | - | 2026-07-06 | no_published_cutoff |
| `hy4` | not published | unknown | models_dev | - | 2026-11-04 | no_published_cutoff |
| `hy4-flash` | not published | unknown | models_dev | - | 2026-11-30 | no_published_cutoff |
| `hy4-preview` | not published | unknown | models_dev | - | 2026-08-28 | no_published_cutoff |
| `inkling` | not published | unknown | models_dev | - | 2026-07-15 | no_published_cutoff |
| `inkling-2-mini` | not published | unknown | models_dev | - | 2026-11-20 | no_published_cutoff |
| `inkling-2-small` | not published | unknown | models_dev | - | 2026-11-05 | no_published_cutoff |
| `inkling-small` | not published | unknown | models_dev | - | 2026-07-30 | no_published_cutoff |
| `interfaze-beta` | not published | unknown | models_dev | - | 2025-10-07 | no_published_cutoff |
| `kimi-k2` | not published | unknown | models_dev | - | 2025-07-11 | unresolved_conflict |
| `kimi-k2-0905` | not published | unknown | models_dev | - | 2025-09-05 | unresolved_conflict |
| `kimi-k2-instruct` | not published | unknown | models_dev | - | 2025-07-11 | no_published_cutoff |
| `kimi-k2-thinking` | not published | unknown | models_dev | - | 2025-11-06 | unresolved_conflict |
| `kimi-k2.5` | not published | unknown | models_dev | - | 2026-01-27 | unresolved_conflict |
| `kimi-k2.6` | 2025-01 | month | models_dev | secondary_agreement | 2026-04-20 | secondary_published |
| `kimi-k2.7-code` | 2025-01 | month | models_dev | secondary_agreement | 2026-06-12 | secondary_published |
| `kimi-k2.7-code-highspeed` | not published | unknown | models_dev | - | 2026-06-12 | no_published_cutoff |
| `kimi-k2.8-preview` | not published | unknown | models_dev | - | 2026-09-11 | no_published_cutoff |
| `kimi-k3` | not published | unknown | models_dev | - | 2026-07-16 | no_published_cutoff |
| `kimi-k3.1-pro` | not published | unknown | models_dev | - | 2026-11-17 | no_published_cutoff |
| `kimi-k3.1-pro-abliterated` | not published | unknown | models_dev | - | 2026-11-25 | no_published_cutoff |
| `kimi-k3.1-pro-highspeed` | not published | unknown | models_dev | - | 2026-10-23 | no_published_cutoff |
| `kimi-k3.1-pro-prime` | not published | unknown | models_dev | - | 2026-11-20 | no_published_cutoff |
| `kimi-latest` | not published | unknown | models_dev | - | 2026-07-06 | no_published_cutoff |
| `kimi-pro-latest` | not published | unknown | models_dev | - | 2026-11-30 | no_published_cutoff |
| `kolibri-1` | not published | unknown | models_dev | - | 2026-10-03 | no_published_cutoff |
| `l3-lunaris-8b` | not published | unknown | models_dev | - | 2024-08-13 | no_published_cutoff |
| `laguna-s-2.1` | not published | unknown | models_dev | - | 2026-07-21 | no_published_cutoff |
| `laguna-xs-2.1` | not published | unknown | models_dev | - | 2026-07-02 | no_published_cutoff |
| `lfm-3-1.7b` | not published | unknown | models_dev | - | 2026-11-06 | no_published_cutoff |
| `lfm-3-1.7b:free` | not published | unknown | models_dev | - | 2026-11-06 | no_published_cutoff |
| `lfm2.5-24b-a2b` | not published | unknown | models_dev | - | 2026-10-13 | no_published_cutoff |
| `lightonocr-2-1b` | not published | unknown | models_dev | - | 2026-01-16 | no_published_cutoff |
| `ling-3.0-flash` | not published | unknown | models_dev | - | 2026-07-23 | no_published_cutoff |
| `ling-3.0-flash-fin` | not published | unknown | models_dev | - | 2026-08-27 | no_published_cutoff |
| `ling-3.0-flash-sante` | not published | unknown | models_dev | - | 2026-09-04 | no_published_cutoff |
| `ling-3.0-flash-vl` | not published | unknown | models_dev | - | 2026-09-10 | no_published_cutoff |
| `ling-3.0-tiny` | not published | unknown | models_dev | - | 2026-08-07 | no_published_cutoff |
| `ling-3.1-flash` | not published | unknown | models_dev | - | 2026-09-29 | no_published_cutoff |
| `ling-3.1-flash-1019` | not published | unknown | models_dev | - | 2026-10-30 | no_published_cutoff |
| `ling-3.2-air` | not published | unknown | models_dev | - | 2026-11-25 | no_published_cutoff |
| `ling-3.2-flash` | not published | unknown | models_dev | - | 2026-11-05 | no_published_cutoff |
| `lingsante-3.1-air-vl` | not published | unknown | models_dev | - | 2026-11-19 | no_published_cutoff |
| `llama-3.1-70b-instruct` | not published | unknown | models_dev | - | 2024-07-23 | no_published_cutoff |
| `llama-3.1-8b-instruct` | not published | unknown | models_dev | - | 2024-07-23 | unresolved_conflict |
| `llama-3.1-nemotron-70b-instruct` | not published | unknown | models_dev | - | 2025-04-15 | no_published_cutoff |
| `llama-3.2-11b-instruct` | not published | unknown | models_dev | - | 2024-09-25 | no_published_cutoff |
| `llama-3.2-11b-vision-instruct` | not published | unknown | models_dev | - | 2024-09-25 | no_published_cutoff |
| `llama-3.2-3b-instruct` | not published | unknown | models_dev | - | 2025-01-01 | no_published_cutoff |
| `llama-3.3-70b-instruct` | not published | unknown | models_dev | - | 2024-12-06 | unresolved_conflict |
| `llama-4-maverick-17b-128e-instruct-fp8` | not published | unknown | models_dev | - | 2025-04-05 | no_published_cutoff |
| `llama-4-maverick-17b-instruct` | not published | unknown | models_dev | - | 2025-04-05 | unresolved_conflict |
| `llama-4-scout-17b-16e-instruct` | not published | unknown | models_dev | - | 2025-04-05 | no_published_cutoff |
| `llama-4-scout-17b-instruct` | not published | unknown | models_dev | - | 2025-04-05 | unresolved_conflict |
| `llama-guard-3-8b` | not published | unknown | models_dev | - | 2024-07-23 | no_published_cutoff |
| `llama-guard-4-12b` | not published | unknown | models_dev | - | 2025-04-29 | no_published_cutoff |
| `llama-prompt-guard-2-22m` | not published | unknown | models_dev | - | 2025-04-29 | no_published_cutoff |
| `llama-prompt-guard-2-86m` | not published | unknown | models_dev | - | 2025-04-29 | no_published_cutoff |
| `longcat-2.0` | not published | unknown | models_dev | - | 2026-06-30 | no_published_cutoff |
| `longcat-2.5` | not published | unknown | models_dev | - | 2026-11-02 | no_published_cutoff |
| `longcat-2.5-preview` | not published | unknown | models_dev | - | 2026-09-25 | no_published_cutoff |
| `lyria-3-clip-preview` | not published | unknown | models_dev | - | 2026-03-25 | no_published_cutoff |
| `lyria-3-pro-preview` | not published | unknown | models_dev | - | 2026-03-25 | no_published_cutoff |
| `macaron-v1-tall` | not published | unknown | models_dev | - | 2026-07-21 | no_published_cutoff |
| `macaron-v1.1-venti` | not published | unknown | models_dev | - | 2026-09-22 | no_published_cutoff |
| `magistral-medium-latest` | 2025-06 | month | models_dev | secondary_agreement | 2025-03-17 | secondary_published |
| `magnum-v4-72b` | not published | unknown | models_dev | - | 2024-10-22 | no_published_cutoff |
| `mercury-2` | not published | unknown | models_dev | - | 2026-02-24 | no_published_cutoff |
| `mercury-3` | not published | unknown | models_dev | - | 2026-10-19 | no_published_cutoff |
| `midm-k-3.0-pro` | not published | unknown | models_dev | - | 2026-11-05 | no_published_cutoff |
| `mimo-v2-flash` | not published | unknown | models_dev | - | 2025-12-16 | no_published_cutoff |
| `mimo-v2.5` | not published | unknown | models_dev | - | 2026-04-22 | no_published_cutoff |
| `mimo-v2.5-pro` | not published | unknown | models_dev | - | 2026-04-22 | no_published_cutoff |
| `mimo-v2.6-flash` | not published | unknown | models_dev | - | 2026-09-22 | no_published_cutoff |
| `mimo-v2.6-flash-mopd` | not published | unknown | models_dev | - | 2026-09-27 | no_published_cutoff |
| `mimo-v2.6-pro` | not published | unknown | models_dev | - | 2026-09-22 | no_published_cutoff |
| `mimo-v2.6-pro-ultraspeed` | not published | unknown | models_dev | - | 2026-09-22 | no_published_cutoff |
| `minicpm-v-4.7-1b` | not published | unknown | models_dev | - | 2026-10-06 | no_published_cutoff |
| `minicpm-v-4.7-35b-a3b` | not published | unknown | models_dev | - | 2026-10-07 | no_published_cutoff |
| `minicpm5-2b` | not published | unknown | models_dev | - | 2026-09-06 | no_published_cutoff |
| `minimax-latest` | not published | unknown | models_dev | - | 2026-07-06 | no_published_cutoff |
| `minimax-m1-80k` | not published | unknown | models_dev | - | 2025-06-17 | no_published_cutoff |
| `minimax-m2.1-lightning` | not published | unknown | models_dev | - | 2025-12-23 | no_published_cutoff |
| `minimax-text-01` | not published | unknown | models_dev | - | 2025-01-15 | no_published_cutoff |
| `ministral-14b` | not published | unknown | models_dev | - | 2025-12-02 | no_published_cutoff |
| `ministral-14b-2512` | not published | unknown | models_dev | - | 2025-12-02 | no_published_cutoff |
| `ministral-3-14b-instruct-2512` | not published | unknown | models_dev | - | 2025-12-02 | no_published_cutoff |
| `ministral-3-3b-instruct-2512` | not published | unknown | models_dev | - | 2025-12-02 | no_published_cutoff |
| `ministral-3-8b-instruct-2512` | not published | unknown | models_dev | - | 2025-12-02 | no_published_cutoff |
| `ministral-3b` | not published | unknown | models_dev | - | 2024-10-22 | unresolved_conflict |
| `ministral-3b-2512` | not published | unknown | models_dev | - | 2025-12-02 | no_published_cutoff |
| `ministral-8b` | not published | unknown | models_dev | - | 2024-10-16 | no_published_cutoff |
| `ministral-8b-2512` | not published | unknown | models_dev | - | 2025-12-02 | no_published_cutoff |
| `mistral-embed` | not published | unknown | models_dev | - | 2023-12-11 | no_published_cutoff |
| `mistral-large` | not published | unknown | models_dev | - | 2024-02-26 | no_published_cutoff |
| `mistral-large-2407` | not published | unknown | models_dev | - | 2024-07-24 | no_published_cutoff |
| `mistral-large-2512` | 2023-10 | month | models_dev | secondary_agreement | 2025-12-02 | secondary_published |
| `mistral-large-4` | not published | unknown | models_dev | - | 2026-10-05 | no_published_cutoff |
| `mistral-large-latest` | not published | unknown | models_dev | - | 2024-11-01 | no_published_cutoff |
| `mistral-medium-2505` | not published | unknown | models_dev | - | 2025-05-07 | no_published_cutoff |
| `mistral-medium-2604` | not published | unknown | models_dev | - | 2026-04-28 | no_published_cutoff |
| `mistral-medium-3` | not published | unknown | models_dev | - | 2025-05-07 | no_published_cutoff |
| `mistral-medium-3-5` | not published | unknown | models_dev | - | 2026-04-28 | no_published_cutoff |
| `mistral-medium-latest` | not published | unknown | models_dev | - | 2026-04-28 | no_published_cutoff |
| `mistral-nemo` | not published | unknown | models_dev | - | 2024-07-18 | unresolved_conflict |
| `mistral-saba` | not published | unknown | models_dev | - | 2025-02-17 | no_published_cutoff |
| `mistral-small-24b-instruct-2501` | not published | unknown | models_dev | - | 2025-01-30 | no_published_cutoff |
| `mistral-small-2503` | not published | unknown | models_dev | - | 2025-03-01 | no_published_cutoff |
| `mistral-small-2506` | not published | unknown | models_dev | - | 2025-06-20 | unresolved_conflict |
| `mistral-small-2603` | 2025-06 | month | models_dev | secondary_agreement | 2026-03-16 | secondary_published |
| `mistral-small-3-1-24b-instruct-2503` | not published | unknown | models_dev | - | 2025-03-17 | no_published_cutoff |
| `mistral-small-3.1-24b-instruct` | not published | unknown | models_dev | - | 2025-03-17 | no_published_cutoff |
| `mistral-small-3.2-24b-instruct` | not published | unknown | models_dev | - | 2025-06-20 | unresolved_conflict |
| `mistral-small-latest` | 2025-06 | month | models_dev | secondary_agreement | 2026-03-16 | secondary_published |
| `mixtral-8x22b-instruct` | not published | unknown | models_dev | - | 2024-04-17 | no_published_cutoff |
| `mixtral-8x7b-instruct-v0.1` | not published | unknown | models_dev | - | 2023-12-11 | no_published_cutoff |
| `model-router` | not published | unknown | models_dev | - | 2025-05-19 | no_published_cutoff |
| `moondream3.1-9b-a2b` | not published | unknown | models_dev | - | 2026-07-07 | no_published_cutoff |
| `morph-v3-fast` | not published | unknown | models_dev | - | 2025-07-07 | no_published_cutoff |
| `morph-v3-large` | not published | unknown | models_dev | - | 2025-07-07 | no_published_cutoff |
| `motif-3` | not published | unknown | models_dev | - | 2026-11-02 | no_published_cutoff |
| `muse-ember-1.0` | not published | unknown | models_dev | - | 2026-11-09 | no_published_cutoff |
| `muse-glimmer-30b` | not published | unknown | models_dev | - | 2026-08-10 | no_published_cutoff |
| `muse-spark-1.1` | not published | unknown | models_dev | - | 2026-04-08 | no_published_cutoff |
| `muse-spark-1.2` | not published | unknown | models_dev | - | 2026-08-05 | no_published_cutoff |
| `muse-spark-1.2-contributor` | not published | unknown | models_dev | - | 2026-08-21 | no_published_cutoff |
| `muse-spark-1.3` | not published | unknown | models_dev | - | 2026-09-02 | no_published_cutoff |
| `muse-spark-1.3-contributor` | not published | unknown | models_dev | - | 2026-09-02 | no_published_cutoff |
| `muse-spark-open` | not published | unknown | models_dev | - | 2026-10-15 | no_published_cutoff |
| `muse-wonder-1.0` | not published | unknown | models_dev | - | 2026-10-12 | no_published_cutoff |
| `mythomax-l2-13b` | not published | unknown | models_dev | - | 2023-08-10 | no_published_cutoff |
| `nemotron-3-nano-30b-a3b` | not published | unknown | models_dev | - | 2025-12-15 | no_published_cutoff |
| `nemotron-3-nano-omni-30b-a3b-reasoning` | not published | unknown | models_dev | - | 2026-04-28 | no_published_cutoff |
| `nemotron-3-super-120b-a12b` | not published | unknown | models_dev | - | 2026-03-11 | no_published_cutoff |
| `nemotron-3-ultra-550b-a55b` | not published | unknown | models_dev | - | 2026-06-04 | no_published_cutoff |
| `nemotron-3.5-content-safety` | not published | unknown | models_dev | - | 2026-06-02 | no_published_cutoff |
| `nemotron-3.5-lightning` | not published | unknown | models_dev | - | 2026-08-11 | no_published_cutoff |
| `nemotron-3.5-super-vl-120b-a12b` | not published | unknown | models_dev | - | 2026-10-15 | no_published_cutoff |
| `nemotron-nano-12b-v2-vl` | not published | unknown | models_dev | - | 2025-10-28 | no_published_cutoff |
| `nemotron-nano-9b-v2` | not published | unknown | models_dev | - | 2025-08-18 | no_published_cutoff |
| `north-mini-code-1-0` | 2025-09-23 | day | models_dev | secondary_agreement | 2026-06-09 | secondary_published |
| `north-small-translate-1-0` | not published | unknown | models_dev | - | 2026-09-09 | no_published_cutoff |
| `nova-2-lite` | not published | unknown | models_dev | - | 2025-12-02 | no_published_cutoff |
| `nova-2-lite-v1` | not published | unknown | models_dev | - | 2025-12-02 | no_published_cutoff |
| `nova-lite` | not published | unknown | models_dev | - | 2024-12-03 | no_published_cutoff |
| `nova-lite-v1` | not published | unknown | models_dev | - | 2024-12-05 | no_published_cutoff |
| `nova-micro` | not published | unknown | models_dev | - | 2024-12-03 | no_published_cutoff |
| `nova-micro-v1` | not published | unknown | models_dev | - | 2024-12-05 | no_published_cutoff |
| `nova-premier` | not published | unknown | models_dev | - | 2025-04-30 | no_published_cutoff |
| `nova-pro` | not published | unknown | models_dev | - | 2024-12-03 | no_published_cutoff |
| `nova-pro-v1` | not published | unknown | models_dev | - | 2024-12-05 | no_published_cutoff |
| `nvidia-nemotron-3-5-lightning-30b-a3b` | not published | unknown | models_dev | - | 2026-11-28 | no_published_cutoff |
| `o1` | not published | unknown | models_dev | - | 2024-12-05 | unresolved_conflict |
| `o3` | 2024-05 | month | models_dev | secondary_agreement | 2025-04-16 | secondary_published |
| `o3-mini` | not published | unknown | models_dev | - | 2024-12-20 | unresolved_conflict |
| `o3-pro` | 2024-05 | month | models_dev | secondary_agreement | 2025-06-10 | secondary_published |
| `o4-mini` | not published | unknown | models_dev | - | 2025-04-16 | unresolved_conflict |
| `ornith-1.5-122b` | not published | unknown | models_dev | - | 2026-10-20 | no_published_cutoff |
| `ornith-1.5-35b-a3b` | not published | unknown | models_dev | - | 2026-08-18 | no_published_cutoff |
| `palmyra-vision-7b` | not published | unknown | models_dev | - | 2026-03-26 | no_published_cutoff |
| `palmyra-x4` | not published | unknown | models_dev | - | 2024-10-09 | no_published_cutoff |
| `palmyra-x5` | not published | unknown | models_dev | - | 2025-04-28 | no_published_cutoff |
| `pareto` | not published | unknown | models_dev | - | 2026-09-17 | no_published_cutoff |
| `pareto-code` | not published | unknown | models_dev | - | 2026-04-21 | no_published_cutoff |
| `particle-1` | not published | unknown | models_dev | - | 2026-10-28 | no_published_cutoff |
| `particle-1:free` | not published | unknown | models_dev | - | 2026-10-28 | no_published_cutoff |
| `perceptron-mk1` | not published | unknown | models_dev | - | 2026-05-12 | no_published_cutoff |
| `perceptron-mk1.5` | not published | unknown | models_dev | - | 2026-09-25 | no_published_cutoff |
| `phi-4` | not published | unknown | models_dev | - | 2025-01-10 | unresolved_conflict |
| `phi-4-mini` | not published | unknown | models_dev | - | 2025-02-26 | no_published_cutoff |
| `phi-4-mini-reasoning` | not published | unknown | models_dev | - | 2025-04-30 | no_published_cutoff |
| `phi-4-multimodal-instruct` | not published | unknown | models_dev | - | 2025-02-26 | no_published_cutoff |
| `phi-4-reasoning` | not published | unknown | models_dev | - | 2025-04-30 | no_published_cutoff |
| `pixtral-large-2502` | not published | unknown | models_dev | - | 2025-04-08 | no_published_cutoff |
| `qwen-flash` | 2024-04 | month | models_dev | secondary_agreement | 2025-07-28 | secondary_published |
| `qwen-flash-character` | not published | unknown | models_dev | - | 2026-01-13 | no_published_cutoff |
| `qwen-image` | not published | unknown | models_dev | - | 2026-03-01 | no_published_cutoff |
| `qwen-image-2.0` | not published | unknown | models_dev | - | 2026-03-03 | no_published_cutoff |
| `qwen-image-2.0-pro` | not published | unknown | models_dev | - | 2026-03-03 | no_published_cutoff |
| `qwen-max` | 2024-04 | month | models_dev | secondary_agreement | 2024-04-03 | secondary_published |
| `qwen-mt-flash` | not published | unknown | models_dev | - | 2025-11-11 | no_published_cutoff |
| `qwen-mt-lite` | not published | unknown | models_dev | - | 2025-11-19 | no_published_cutoff |
| `qwen-mt-plus` | 2024-04 | month | models_dev | secondary_single | 2025-07-24 | secondary_published |
| `qwen-plus` | 2024-04 | month | models_dev | secondary_agreement | 2024-01-25 | secondary_published |
| `qwen-plus-character` | not published | unknown | models_dev | - | 2026-01-30 | no_published_cutoff |
| `qwen-plus-character-ja` | 2024-04 | month | models_dev | secondary_single | 2024-01 | secondary_published |
| `qwen-plus-latest` | not published | unknown | models_dev | - | 2025-01-25 | no_published_cutoff |
| `qwen-turbo` | not published | unknown | models_dev | - | 2024-11-01 | no_published_cutoff |
| `qwen-vl-ocr` | 2024-04 | month | models_dev | secondary_agreement | 2024-10-28 | secondary_published |
| `qwen2-5-vl-72b-instruct` | not published | unknown | models_dev | - | 2025-01-26 | no_published_cutoff |
| `qwen2.5-72b-instruct` | not published | unknown | models_dev | - | 2024-09-19 | unresolved_conflict |
| `qwen2.5-7b-instruct` | not published | unknown | models_dev | - | 2024-09-19 | no_published_cutoff |
| `qwen2.5-coder-32b-instruct` | not published | unknown | models_dev | - | 2024-11-12 | no_published_cutoff |
| `qwen3-14b` | not published | unknown | models_dev | - | 2025-04-28 | unresolved_conflict |
| `qwen3-235b-a22b` | not published | unknown | models_dev | - | 2025-04-28 | no_published_cutoff |
| `qwen3-235b-a22b-instruct-2507` | not published | unknown | models_dev | - | 2025-07-21 | unresolved_conflict |
| `qwen3-235b-a22b-thinking-2507` | not published | unknown | models_dev | - | 2025-07-25 | unresolved_conflict |
| `qwen3-30b-a3b` | not published | unknown | models_dev | - | 2025-04-28 | unresolved_conflict |
| `qwen3-30b-a3b-instruct-2507` | not published | unknown | models_dev | - | 2025-07-28 | unresolved_conflict |
| `qwen3-32b` | not published | unknown | models_dev | - | 2025-04-28 | no_published_cutoff |
| `qwen3-8b` | not published | unknown | models_dev | - | 2025-04-29 | no_published_cutoff |
| `qwen3-asr-flash` | 2024-04 | month | models_dev | secondary_agreement | 2025-09-08 | secondary_published |
| `qwen3-coder-30b-a3b-instruct` | not published | unknown | models_dev | - | 2025-07-31 | unresolved_conflict |
| `qwen3-coder-480b-a35b-instruct` | not published | unknown | models_dev | - | 2025-07-23 | unresolved_conflict |
| `qwen3-coder-flash` | 2025-04 | month | models_dev | secondary_agreement | 2025-07-28 | secondary_published |
| `qwen3-coder-next` | not published | unknown | models_dev | - | 2026-02-03 | unresolved_conflict |
| `qwen3-embedding-0.6b` | not published | unknown | models_dev | - | 2025-06-05 | no_published_cutoff |
| `qwen3-embedding-4b` | not published | unknown | models_dev | - | 2025-06-05 | unresolved_conflict |
| `qwen3-embedding-8b` | not published | unknown | models_dev | - | 2025-06-05 | unresolved_conflict |
| `qwen3-max` | not published | unknown | models_dev | - | 2025-09-23 | no_published_cutoff |
| `qwen3-max-preview` | not published | unknown | models_dev | - | 2025-09-05 | no_published_cutoff |
| `qwen3-next-80b-a3b-instruct` | not published | unknown | models_dev | - | 2025-09-11 | unresolved_conflict |
| `qwen3-next-80b-a3b-thinking` | not published | unknown | models_dev | - | 2025-09 | no_published_cutoff |
| `qwen3-omni-flash` | 2024-04 | month | models_dev | secondary_agreement | 2025-09-15 | secondary_published |
| `qwen3-vl-235b-a22b-instruct` | not published | unknown | models_dev | - | 2025-09-23 | unresolved_conflict |
| `qwen3-vl-235b-a22b-thinking` | not published | unknown | models_dev | - | 2025-09-23 | no_published_cutoff |
| `qwen3-vl-30b-a3b` | 2025-04 | month | models_dev | secondary_single | 2026-11-17 | secondary_published |
| `qwen3-vl-30b-a3b-instruct` | not published | unknown | models_dev | - | 2025-10-04 | no_published_cutoff |
| `qwen3-vl-8b-instruct` | not published | unknown | models_dev | - | 2025-10-15 | no_published_cutoff |
| `qwen3-vl-plus` | 2025-04 | month | models_dev | secondary_agreement | 2025-09-23 | secondary_published |
| `qwen3.5-122b-a10b` | not published | unknown | models_dev | - | 2026-02-23 | no_published_cutoff |
| `qwen3.5-27b` | not published | unknown | models_dev | - | 2026-02-23 | no_published_cutoff |
| `qwen3.5-2b` | not published | unknown | models_dev | - | 2026-03-02 | no_published_cutoff |
| `qwen3.5-35b-a3b` | not published | unknown | models_dev | - | 2026-02-23 | unresolved_conflict |
| `qwen3.5-397b-a17b` | not published | unknown | models_dev | - | 2026-02-15 | unresolved_conflict |
| `qwen3.5-4b` | not published | unknown | models_dev | - | 2026-03-02 | no_published_cutoff |
| `qwen3.5-9b` | not published | unknown | models_dev | - | 2026-02-23 | no_published_cutoff |
| `qwen3.5-flash` | not published | unknown | models_dev | - | 2026-02-23 | unresolved_conflict |
| `qwen3.5-flash-02-23` | not published | unknown | models_dev | - | 2026-02-25 | no_published_cutoff |
| `qwen3.5-omni-flash` | not published | unknown | models_dev | - | 2026-03-30 | no_published_cutoff |
| `qwen3.5-omni-plus` | not published | unknown | models_dev | - | 2026-03-30 | no_published_cutoff |
| `qwen3.5-plus` | 2025-04 | month | models_dev | secondary_agreement | 2026-02-16 | secondary_published |
| `qwen3.5-plus-02-15` | not published | unknown | models_dev | - | 2026-02-16 | no_published_cutoff |
| `qwen3.5-plus-20260420` | not published | unknown | models_dev | - | 2026-04-27 | no_published_cutoff |
| `qwen3.6-27b` | not published | unknown | models_dev | - | 2026-04-22 | no_published_cutoff |
| `qwen3.6-35b-a3b` | not published | unknown | models_dev | - | 2026-04-17 | no_published_cutoff |
| `qwen3.6-flash` | not published | unknown | models_dev | - | 2026-04-27 | no_published_cutoff |
| `qwen3.6-max-preview` | not published | unknown | models_dev | - | 2026-04-20 | no_published_cutoff |
| `qwen3.6-plus` | 2025-04 | month | models_dev | secondary_agreement | 2026-04-02 | secondary_published |
| `qwen3.7-flash` | not published | unknown | models_dev | - | 2026-07-15 | no_published_cutoff |
| `qwen3.7-max` | not published | unknown | models_dev | - | 2026-05-21 | no_published_cutoff |
| `qwen3.7-plus` | 2025-04 | month | models_dev | secondary_agreement | 2026-06-02 | secondary_published |
| `qwen3.8-2.4t-a95b` | not published | unknown | models_dev | - | 2026-08-12 | no_published_cutoff |
| `qwen3.8-27b` | not published | unknown | models_dev | - | 2026-08-14 | no_published_cutoff |
| `qwen3.8-27b-uncensored` | not published | unknown | models_dev | - | 2026-09-15 | no_published_cutoff |
| `qwen3.8-flash` | not published | unknown | models_dev | - | 2026-08-26 | no_published_cutoff |
| `qwen3.8-flash-next` | not published | unknown | models_dev | - | 2026-08-27 | no_published_cutoff |
| `qwen3.8-max` | not published | unknown | models_dev | - | 2026-08-03 | no_published_cutoff |
| `qwen3.8-max-0902` | not published | unknown | models_dev | - | 2026-09-02 | no_published_cutoff |
| `qwen3.8-max-preview` | not published | unknown | models_dev | - | 2026-07-19 | no_published_cutoff |
| `qwen3.8-max-prime` | not published | unknown | models_dev | - | 2026-09-23 | no_published_cutoff |
| `qwen3.8-omni-flash` | not published | unknown | models_dev | - | 2026-09-17 | no_published_cutoff |
| `qwen3guard-gen-0.6b` | not published | unknown | models_dev | - | 2026-02-04 | no_published_cutoff |
| `qwen3guard-gen-8b` | not published | unknown | models_dev | - | 2026-02-04 | no_published_cutoff |
| `qwen4-max` | not published | unknown | models_dev | - | 2026-11-16 | no_published_cutoff |
| `reka-edge` | not published | unknown | models_dev | - | 2026-03-11 | no_published_cutoff |
| `reka-edge-2603` | not published | unknown | models_dev | - | 2026-10-09 | no_published_cutoff |
| `reka-flash-3` | not published | unknown | models_dev | - | 2025-03-10 | no_published_cutoff |
| `relace-apply-3` | not published | unknown | models_dev | - | 2025-09-26 | no_published_cutoff |
| `relace-search` | not published | unknown | models_dev | - | 2025-12-08 | no_published_cutoff |
| `remm-slerp-l2-13b` | not published | unknown | models_dev | - | 2023-07-22 | no_published_cutoff |
| `ripple-65b-preview` | not published | unknown | models_dev | - | 2026-11-04 | no_published_cutoff |
| `sakana-namazu` | not published | unknown | models_dev | - | 2026-08-03 | no_published_cutoff |
| `sarvam-105b` | not published | unknown | models_dev | - | 2026-02-18 | no_published_cutoff |
| `scaledown-extract-1` | not published | unknown | models_dev | - | 2026-10-20 | no_published_cutoff |
| `scaledown-summarize-1` | not published | unknown | models_dev | - | 2026-10-20 | no_published_cutoff |
| `schematron-v2-small` | not published | unknown | models_dev | - | 2026-04-16 | no_published_cutoff |
| `schematron-v2-turbo` | not published | unknown | models_dev | - | 2026-04-16 | no_published_cutoff |
| `seaglass-alpha-free` | not published | unknown | models_dev | - | 2026-11-26 | no_published_cutoff |
| `seed-1-8` | not published | unknown | models_dev | - | 2025-12-28 | no_published_cutoff |
| `seed-2-0-code-preview-260328` | not published | unknown | models_dev | - | 2026-03-28 | no_published_cutoff |
| `seed-2-0-lite-260428` | not published | unknown | models_dev | - | 2026-04-28 | no_published_cutoff |
| `seed-2-0-mini-260428` | not published | unknown | models_dev | - | 2026-04-28 | no_published_cutoff |
| `seed-2-0-pro-260328` | not published | unknown | models_dev | - | 2026-03-28 | no_published_cutoff |
| `seed-2.0-code` | not published | unknown | models_dev | - | 2026-02-14 | no_published_cutoff |
| `seed-2.0-lite` | not published | unknown | models_dev | - | 2026-04-28 | no_published_cutoff |
| `seed-2.0-mini` | not published | unknown | models_dev | - | 2026-04-28 | no_published_cutoff |
| `seed-2.0-pro` | not published | unknown | models_dev | - | 2026-02-14 | no_published_cutoff |
| `seed-2.1-lite` | not published | unknown | models_dev | - | 2026-09-15 | no_published_cutoff |
| `seed-2.1-pro` | not published | unknown | models_dev | - | 2026-06-23 | no_published_cutoff |
| `seed-2.1-turbo` | not published | unknown | models_dev | - | 2026-06-23 | no_published_cutoff |
| `seed-character` | not published | unknown | models_dev | - | 2026-06-23 | no_published_cutoff |
| `seed-evolving` | not published | unknown | models_dev | - | 2026-06-23 | no_published_cutoff |
| `seedance-2.0` | not published | unknown | models_dev | - | 2026-02-12 | no_published_cutoff |
| `skyfall-36b-v2` | not published | unknown | models_dev | - | 2025-03-10 | no_published_cutoff |
| `solar-mini-4-5` | not published | unknown | models_dev | - | 2026-11-25 | no_published_cutoff |
| `solar-mini-4-5:thinking` | not published | unknown | models_dev | - | 2026-11-25 | no_published_cutoff |
| `solar-mini4` | not published | unknown | models_dev | - | 2026-09-22 | no_published_cutoff |
| `solar-pro-4-contributor` | not published | unknown | models_dev | - | 2026-11-25 | no_published_cutoff |
| `solar-pro-4-contributor:thinking` | not published | unknown | models_dev | - | 2026-11-25 | no_published_cutoff |
| `solar-pro4` | not published | unknown | models_dev | - | 2026-08-06 | no_published_cutoff |
| `sonar` | not published | unknown | models_dev | - | 2025-02-19 | unresolved_conflict |
| `sonar-deep-research` | not published | unknown | models_dev | - | 2025-03-07 | no_published_cutoff |
| `sonar-pro` | not published | unknown | models_dev | - | 2025-03-07 | unresolved_conflict |
| `sonar-pro-search` | not published | unknown | models_dev | - | 2025-10-30 | no_published_cutoff |
| `sonar-reasoning-pro` | not published | unknown | models_dev | - | 2025-03-07 | unresolved_conflict |
| `step-1o-turbo-vision` | not published | unknown | models_dev | - | 2025-01-21 | no_published_cutoff |
| `step-3.5-flash` | not published | unknown | models_dev | - | 2026-01-29 | no_published_cutoff |
| `step-3.5-flash-2603` | not published | unknown | models_dev | - | 2026-04-02 | no_published_cutoff |
| `step-3.7-flash` | not published | unknown | models_dev | - | 2026-05-29 | no_published_cutoff |
| `step-5` | not published | unknown | models_dev | - | 2026-12-01 | no_published_cutoff |
| `step-5-preview` | not published | unknown | models_dev | - | 2026-09-16 | no_published_cutoff |
| `stepaudio-2.5-asr` | not published | unknown | models_dev | - | 2026-04-24 | no_published_cutoff |
| `stepaudio-2.5-chat` | not published | unknown | models_dev | - | 2026-05-09 | no_published_cutoff |
| `stepaudio-2.5-tts` | not published | unknown | models_dev | - | 2026-04-16 | no_published_cutoff |
| `summarize` | not published | unknown | models_dev | - | 2026-10-13 | no_published_cutoff |
| `ternary-bonsai-2-27b` | not published | unknown | models_dev | - | 2026-09-18 | no_published_cutoff |
| `ternary-bonsai-2-9b` | not published | unknown | models_dev | - | 2026-10-23 | no_published_cutoff |
| `text-embedding-3-large` | 2024-01 | month | models_dev | secondary_single | 2024-01-25 | secondary_published |
| `text-embedding-3-small` | 2024-01 | month | models_dev | secondary_single | 2024-01-25 | secondary_published |
| `text-embedding-ada-002` | 2022-12 | month | models_dev | secondary_single | 2022-12-15 | secondary_published |
| `tiny-aya-earth` | not published | unknown | models_dev | - | 2026-02-17 | no_published_cutoff |
| `tiny-aya-fire` | not published | unknown | models_dev | - | 2026-02-17 | no_published_cutoff |
| `tiny-aya-global` | not published | unknown | models_dev | - | 2026-02-17 | no_published_cutoff |
| `tiny-aya-water` | not published | unknown | models_dev | - | 2026-02-17 | no_published_cutoff |
| `toast-1` | not published | unknown | models_dev | - | 2026-08-13 | no_published_cutoff |
| `toolcall` | not published | unknown | models_dev | - | 2026-12-01 | no_published_cutoff |
| `toolcall:free` | not published | unknown | models_dev | - | 2026-12-01 | no_published_cutoff |
| `trinity-large-thinking` | not published | unknown | models_dev | - | 2026-04-01 | no_published_cutoff |
| `ui-tars-1.5-7b` | not published | unknown | models_dev | - | 2025-04-16 | no_published_cutoff |
| `ultramarine-1-flash` | not published | unknown | models_dev | - | 2026-11-12 | no_published_cutoff |
| `unslopnemo-12b` | not published | unknown | models_dev | - | 2024-11-08 | no_published_cutoff |
| `voxtral-mini-3b-2507` | not published | unknown | models_dev | - | 2025-07-15 | no_published_cutoff |
| `voxtral-mini-latest` | not published | unknown | models_dev | - | 2026-02-04 | no_published_cutoff |
| `voxtral-mini-tts-latest` | not published | unknown | models_dev | - | 2026-03-23 | no_published_cutoff |
| `voxtral-small-24b-2507` | not published | unknown | models_dev | - | 2025-07-15 | no_published_cutoff |
| `voxtral-small-2507` | not published | unknown | models_dev | - | 2025-07-15 | no_published_cutoff |
| `voxtral-small-latest` | not published | unknown | models_dev | - | 2025-07-15 | no_published_cutoff |
| `wan2.7-image` | not published | unknown | models_dev | - | 2026-05-29 | no_published_cutoff |
| `wan2.7-image-pro` | not published | unknown | models_dev | - | 2026-05-29 | no_published_cutoff |
| `weaver` | not published | unknown | models_dev | - | 2023-08-02 | no_published_cutoff |
| `whisper-1` | not published | unknown | models_dev | - | 2023-03-01 | no_published_cutoff |
| `whisper-large-v3` | not published | unknown | models_dev | - | 2023-11-06 | no_published_cutoff |
| `whisper-large-v3-turbo` | not published | unknown | models_dev | - | 2024-10-01 | no_published_cutoff |
| `wizardlm-2-8x22b` | not published | unknown | models_dev | - | 2024-04-15 | no_published_cutoff |
<!-- generated:coverage:end -->
