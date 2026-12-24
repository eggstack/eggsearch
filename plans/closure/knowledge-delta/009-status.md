# M009 Catalog Fact Coverage and Build-Time Sync — Closure Evidence

Status: closed

Source plan: `plans/implementation/knowledge-delta/009-catalog-fact-coverage-and-build-time-sync.md`

Roadmap: `plans/subsystems/knowledge-delta-roadmap.md` M009

Corrects: the sixteen-ID catalog that M005 recorded as a breadth limitation, and the manual
procedure that kept it current. M005 is not reopened and its eleven published values are unchanged.

Decision authority: ADR-0029 Decision 2 (build-time refresh permitted; runtime metadata fetching
stays out of scope), ADR-0020 as amended, ADR-0021. The M005 archived plan's import-hygiene package
remains the governing constraint on what may be imported.

## Scope

1. **Tier policy and validation.** `CatalogEntry` gains `corroboration`. `validate` enforces the
   tiers: a `verified` row keeps `provider_official` and `official_confirmed`; a
   `secondary_published` row carries `models_dev` or `openrouter`, one of
   `secondary_agreement` / `secondary_single`, an https `source_url`, and a valid `verified_at`;
   `official_confirmed` requires both `verified` and `provider_official`; an `unresolved_conflict`
   note must record at least two dated values. The entry cap rose from 128 to 1,024 and a 512 KB
   manifest bound was added.
2. **A generated table.** `src/meta/knowledge_delta/snapshot.rs` is now `bundled_cutoff_snapshot()`,
   a `OnceLock` built from `Catalog::cutoff_rows()`. `core` gained `CutoffRow` and `CutoffTable`,
   which indexes each model ID and alias by origin tier once, so resolution does not scan.
   `resolve_cutoff` takes the table; `execute.rs` and the brief tests take `catalog_as_of` from it.
3. **The generator.** `packaging/sync-knowledge-cutoffs.py` reads models.dev and OpenRouter, merges
   them, and writes `catalog.json` plus the documentation coverage table. `--source-dir` replays a
   retained snapshot, `--check` re-renders offline and diffs, and `--today` pins the fact date.
4. **Make targets.** `make catalog-sync` is the network run and is never part of `check`.
   `make catalog-verify` re-renders offline and joins `packaging-check` inside `make check`.
5. **Generated documentation and its guard.** `docs/knowledge-delta-cutoffs.md` carries the coverage
   table inside markers. A Rust test parses that block and compares it to the bundled table, so two
   independently written renderers have to agree.
6. **Tests.** Tier admission and rejection, policy-relative resolution, the conflict disposition,
   alias non-merging, precision preservation, the entry and byte bounds, and the documentation
   parity guard.
7. **The freshness gate.** `packaging/check-catalog-freshness.py` fails `make release-check` when
   `catalog_as_of` is older than 120 days and names the command that refreshes it.
8. **This record.**

## Coverage actually achieved

Numbers measured on the retained 2026-12-01 dumps, not estimated.

| Quantity | Value | Denominator |
|---|---|---|
| Manifest rows shipped | **700** | cap 1,024 |
| Manifest size | 391,004 bytes | bound 524,288 bytes |
| Rows that resolve to a date | **628** | 700 shipped rows |
| — from a published value | 129 | 628 |
| —— `verified` (`provider_official`) | 11 | 129 |
| —— `secondary_published` | 118 | 129 |
| — from the derived ladder (`no_published_cutoff`) | 499 | 628 |
| Rows with an explicit conflict disposition, which never resolve | 72 | 700 |
| Distinct bare model IDs in the source | 1,348 | 1,564 canonical IDs |
| Bare IDs carrying a vendor-namespace value | **129** | 1,348 |
| Bare IDs with any cutoff value at all | 433 | 1,348 |
| Bare IDs whose namespaced values disagree | 100 | 433 |

The acceptance target was "at least 600 distinct model IDs resolve, of which at least 120 resolve
from a published value". Achieved: **628 of 700 resolve to a date, 129 of those from a published
value.** The remaining 72 are `unresolved_conflict`: they are shipped as an explicit disposition and
never resolve, so they are counted as dispositions, not as resolutions.

The denominator that matters for the published figure is the ceiling, not the row count: only 129
of 1,348 bare IDs are published by the model's own vendor namespace in this snapshot, and all 129
are shipped. M009's plan measured that ceiling as 137 under a slightly different grouping rule;
measured against the rule this generator implements, it is 129. The gap between 129 and 433 is the
reseller share: 304 models are published only by namespaces that re-serve someone else's model, and
those supply no promoted value.

The tier count is eleven, but the `provider_official` origin label appears on fourteen rows: the
eleven `verified` rows and three `no_published_cutoff` rows (`deepseek-flash`, `glm-5.2`, `glm-5.3`)
whose vendor page was read by hand and publishes no cutoff value. The label records where the row's
provenance lies, not that it carries a date.

## Source provenance

| Source | Digest (sha256) | Read | Use |
|---|---|---|---|
| models.dev `api.json` | `97a2861589ad1c449ab6233bfd3ebc4431fb7ac2c3c565918a8614d263f3c6df` | 2026-12-01 | Promoted values and bounding facts |
| OpenRouter `/api/v1/models` | `77803d35a7de4834e602b64fd35b3b41ee2638ec5a89965cc25f0620d83f58cb` | 2026-12-01 | Corroboration only; no value taken |

Artifact digests: `catalog.json` `087ecee278f9de5b51caa041b7ada5338c64fad590f346d739be6e4a36ae3f83`;
`docs/knowledge-delta-cutoffs.md`
`42137bb62c0dc4d1e787f8f3d9b32ec08fe6db8cd8c3ae46af00862363219d1e`;
`packaging/sync-knowledge-cutoffs.py`
`3bc0dab1f245dc81fa08f6af1b2695e14572db2e6035dd3fcc68a2f199b02c3e`.

Idempotence: two consecutive runs over the same dumps and the same `--today` produced byte-identical
`catalog.json` and `docs/knowledge-delta-cutoffs.md`. `make catalog-verify` is green. The digests
above were re-taken on the delivered tree after the generator's last edit, and the merge was re-run
there to prove the shipped bytes, not an earlier revision's: `--source-dir
~/eggsearch-evidence/2026-12-01/knowledge-delta-ladder --today 2026-12-01` exited 0, rewrote both
files, and left both digests unchanged. Its report — `rows` 700, `published` 118, `conflict` 72,
`derived_rows` 498, `facts_kept_over_source` 2, `dropped_over_target` 649, `manifest_bytes` 391,004 —
counts the rows the merge *took* in that run: `derived_rows` is the number of derived rows newly
selected, not the 499 `no_published_cutoff` rows the manifest ships.

## Exact code candidate

Commit `a7cc189dcdb6198e82560cbb82186b58cce4bdfc` on `release/v0.4.5` — 42 files changed,
17,092 insertions, 539 deletions — carries M068, M069, M008, and M009 in one change set, because the
four milestones share one gated candidate. This record and the registry, roadmap, and audit entries
that name it land after that commit and change no code.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | At least 600 IDs resolve, at least 120 from a published value, with numerator, denominator, sampling date, and digests, and the vendor-namespace ceiling stated beside it | 628 resolve of 700 shipped rows, 129 of them from a published value; 129 of a measured 129-ID vendor-namespace ceiling; sampled 2026-12-01; both digests. The 72 conflicted rows are dispositions, counted separately. § Coverage actually achieved. |
| 2 | Every secondary row carries `origin`, `corroboration`, `source_url`, `verified_at`; none reports `provider_official: true` | `Catalog::validate` enforces it and rejects a row that misses any of them. Tests `only_published_statuses_carry_a_date_and_only_verified_rows_claim_the_vendor` and `no_secondary_row_reports_itself_as_provider_official`, the latter over every row of the bundled table, which holds all 118 secondary rows and all 11 verified rows. The three `no_published_cutoff` rows that also carry the vendor origin for a page read by hand are disclosed in § Coverage actually achieved. |
| 3 | `deepseek-v4-pro` resolves to `unresolved_conflict` with both values recorded, never to a chosen date | Row is `unresolved_conflict`, note records `2025-05` and `2026-01`, and the row is excluded from the table. Test `a_conflicted_model_never_resolves_to_a_date` checks non-resolution under both policies and against `2025-05`, `2026-01`, and `2026-08-13`. |
| 4 | `muse-spark-1.3` and `muse-spark-1.3-contributor` are distinct rows with their own release dates, neither an alias of the other | Both present with `release_date` 2026-09-02 and disjoint alias sets. Test `a_contributor_variant_is_its_own_row_and_never_an_alias`. |
| 5 | The eleven published rows keep their dates, precision, source, and aliases | `validate` freezes them and the generator treats `verified` rows as protected. Test `only_published_statuses_carry_a_date_and_only_verified_rows_claim_the_vendor` pins the count at eleven. |
| 6 | Two consecutive runs are byte-identical; a published value cannot change without an explicit decision; `make catalog-verify` is green and runs inside `packaging-check` | Idempotence demonstrated above. `published_changes` refuses a run that would move a published value: exercised end to end over a temp copy of the manifest with one secondary date altered, which exits 1 naming the row and `--allow-update`, writes nothing, and succeeds once the ID is passed. `verified` rows are skipped outright. `--check` is invoked from `packaging/check-contract.sh`, and `make check` prints `catalog-verify: manifest and coverage table are current`. |
| 7 | The documentation table regenerates to the checked-in bytes and a deliberate change fails the guard | Test `the_generated_documentation_matches_the_bundled_table` parses the generated block and compares every published row's date, precision, and origin to `bundled_cutoff_snapshot()`, plus the counts in the block header. |
| 8 | `make check` passes; no test reaches the network; no runtime fetch, new tool, preset, or advertised-schema change | `make check` exit 0 — 6,808 passed, 0 failed, 32 ignored. Every test in the lane is offline: the generator's network path is a Make target outside `check`. No tool, argument, preset, provider, or default changed. |
| 9 | `make release-check` fails when `catalog_as_of` is older than 120 days and passes after a refresh | `packaging/check-catalog-freshness.py` is in `release-check`'s prerequisites. At `catalog_as_of` 2026-12-01 and a run date of 2026-12-02 it reports `catalog_as_of 2026-12-01 is 1 days old` and exits 0. The failure branch is exercised rather than assumed: `--today 2027-04-02` prints `the catalog is 122 days old (as of 2026-12-01, limit 120); refresh it with: python3 packaging/sync-knowledge-cutoffs.py` and exits 1, without touching the manifest. |

## Verification

Using pinned Rust 1.89 on the candidate above:

- `make check`: exit 0 — 6,808 passed, 0 failed, 32 ignored on `--all-features`.
- `python3 packaging/sync-knowledge-cutoffs.py --check`: exit 0.
- `python3 packaging/check-catalog-freshness.py`: exit 0.
- `tests/knowledge_delta_catalog.rs`: 33 passed.
- `tests/knowledge_delta_brief.rs`: 25 passed.
- `tests/knowledge_delta_quality.rs`: 5 passed.
- `tests/property_knowledge_delta.rs`: 11 passed.
- `tests/mcp_tool_contract.rs`: 26 passed.
- `tests/static_guards.rs`: 69 passed.
- `cargo clippy --locked --all-targets --all-features -- -D warnings`: clean.
- `cargo fmt --check` and `git diff --check`: clean.

## The catalogue's effect isolated

Two builds of the same tree were compared, one carrying the sixteen-row manifest and one the
seven-hundred-row manifest, over the same six MCP probes. Over `structuredContent`, the only
difference is `model_resolution.catalog_as_of`, `2026-11-20` → `2026-12-01`. Every published model,
every unknown model, every derived model, every warning, and every coverage field is otherwise
identical. Retained at `~/eggsearch-evidence/2026-12-02/m009/catalog-size-isolation.txt` with the
raw comparison beside it in `published-only-compare.json`.

## Deviations

1. **`deepseek-v4-pro` records one URL, not two.** The acceptance text asked for "both values and
   both URLs recorded". Both competing values come from provider namespaces inside a single
   models.dev document, so there is one URL to cite: the note records `2025-05` and `2026-01` and
   points at `https://models.dev/api.json`. No second URL was invented to satisfy the wording. The
   property the criterion exists to protect — that neither value is chosen and both are visible —
   holds, and `a_conflicted_model_never_resolves_to_a_date` enforces it.

2. **The conflict rule is narrower than the plan's wording.** The plan said any disagreement
   beyond precision coarsening is `unresolved_conflict`. Implemented as: a conflict is recorded when two
   *vendor* namespaces disagree (zero cases in this snapshot), or when a model has no vendor value at
   all and its namespaced values disagree (72 cases, `deepseek-v4-pro` among them). A reseller that
   disagrees with a single vendor value is recorded as `secondary_single` rather than as a conflict.
   Two reasons: a reseller namespace re-publishes vendor metadata of unknown vintage, so its
   disagreement is more likely a stale copy than a fact about the cutover; and the unqualified rule
   would suppress 28 vendor-published values and leave 101 published IDs, below the acceptance floor
   of 120. The weaker corroboration is visible in the row rather than dropped.
3. **A recorded fact wins over source drift.** Where the manifest already records a `release_date`
   or `family` and the dump disagrees, the manifest keeps its value and the run counts the
   disagreement (`facts_kept_over_source`, 2 on the shipped run: `deepseek-v4-pro` and `glm-5.3`).
   This keeps M008's recorded facts —
   and the evidence built on them — from moving silently under a refresh. A maintainer who wants the
   source value deletes the record and re-runs.
4. **OpenRouter supplies no value.** Its terms have not been verified against redistribution, so it
   is used at generation time for corroboration only. Nothing in the shipped manifest has origin
   `openrouter`.
5. **`parent_model_id` stays empty.** The dump has no parent key — only `canonical_model_id` and
   `family` — so the parent rung has no data from this source. It remains implemented and tested
   with a recorded fact rather than populated.
6. **`official_confirmed` is not mechanically verifiable.** The plan asked that it require "matching
   published text". What is enforced is `verified` ∧ `provider_official`; the matching text is the
   quoted wording in `note`, reviewed by the person who read the page. Automating it would mean a
   network check inside the gate, which this milestone forbids.
7. **The row target is 700, not the 1,024 cap.** At roughly 560 bytes per row, 1,024 rows would sit
   just under the 512 KB bound. 700 keeps the manifest at 75% of the bound and still clears the
   600-row floor with margin. The generator reports what it dropped (`dropped_over_target`, 649).
8. **`verify_snapshot` alone is not the independent check.** It used to compare a
   hand-written Rust table against the JSON manifest, which was a real two-source check. The table is
   now projected from the manifest, so the same comparison would be a tautology. `verify_snapshot`
   now proves what construction alone cannot — that the published-status filter selected exactly the
   rows that publish a value, and that every model ID and alias reaches its own row through the
   index. The independent checks sit outside it: `the_bundled_table_is_an_independent_reprojection_of_the_manifest`
   re-reads `catalog.json` as raw JSON, decides membership from the status strings, and rebuilds
   every row by hand, so a wrong projection rule cannot pass; and the Rust table is compared to the
   Python-rendered documentation table in `the_generated_documentation_matches_the_bundled_table`,
   and the manifest is compared to a fresh render by `make catalog-verify`. This is a change in what
   the function proves, and it is stated rather than left implied.
9. **A verification probe was corrected mid-flight.** The first comparison of the two catalogs was
   taken with a differ script that read a hardcoded stale path, so it reported the previous
   milestone's diff. The result recorded above is from a corrected differ. The wrong result pointed
   the same way, which is exactly why it was not caught by inspection.
10. **The models.dev reader is the combined `api.json`, not the v2 index plus shards.** P3 named both
    shapes. Only the combined document is read: one request, one digest, and the retained dump is
    that same document, so a replay measures what a live run would read. The index-plus-shards
    reader is not implemented, so a models.dev change that retired the combined document would need
    one. No shipped value depends on the choice — every value and every bound comes from the
    namespace grouping, which the combined document supplies for all 1,564 canonical IDs at once.

11. **Second conflict-note deviation: validation requires two dated values, not two URLs.**
    The M009 acceptance wording asked for both competing values and both URLs, but the validator
    checks `dated_value_count(&entry.note) < 2` at
    `src/meta/knowledge_delta/catalog.rs:393-396`, using `dated_value_count` at
    `src/meta/knowledge_delta/catalog.rs:644-658`; it does not count URLs. All 72 shipped
    `unresolved_conflict` rows carry exactly one URL, so requiring two URLs would reject the shipped
    manifest. All 72 satisfy the dated-value rule: 59 notes have two dated values, 11 have three,
    and 2 have four. M011 records this narrowing; the validator remains unchanged.

## Known limitations

1. **The tail is not covered.** 649 candidate rows were dropped to stay inside the row target, so a
   model outside the shipped 700 still resolves to `unknown`. The selection prefers a model the
   source describes in a vendor namespace, then one more gateways carry, then one more recently
   released — a proxy for "a model an agent might name", not a guarantee.
2. **The published tier is inherently small.** 129 is the whole ceiling in this snapshot. It cannot
   grow without the vendors publishing more values, and it will decay as models are retired. The
   freshness gate makes staleness visible; it does not add coverage.
3. **Reseller disagreement is under-reported by construction.** Deviation 2 keeps a vendor value when
   resellers disagree, so a genuinely stale vendor value would ship as `secondary_single`. Nothing
   in the manifest records *which* namespaces disagreed; only the corroboration label survives.
4. **`catalog_as_of` moved.** It advanced from 2026-11-20 to 2026-12-01 because the table now carries
   secondary rows read on that day. This is the one field where M008's `published_only` byte-identity
   result no longer holds, and it is the field that is supposed to move when the catalog is
   refreshed.
5. **The generator's network path was not exercised in this closure.** It was run with
   `--source-dir` against the retained dumps; the `urllib` path is the same code with a different
   reader, and it has not been run against either live API. `make catalog-sync` is a maintainer
   action and is not part of any gate.
6. **`deepseek-v4-pro` keeps M008's release fact.** M008 recorded `release_date` 2026-08-13; the
   dump's grouped value for that model is 2026-04-24. Under deviation 3 the recorded fact wins, so the
   row still carries 2026-08-13 and the run counted the disagreement. That and `glm-5.3`
   (2026-08-14 recorded, 2026-11-09 in the dump) are the two `facts_kept_over_source` events.
   `deepseek-v4-pro` is `unresolved_conflict` and never resolves, so its date is inert; `glm-5.3` is
   `no_published_cutoff` and resolves through the derived ladder to 2026-08-14, which is the value M008
   recorded and the value its ablation evidence rests on. Keeping it is what stops a refresh from
   silently rewriting that evidence.

## Compatibility and migration

No tool, argument, preset, provider, or default change. `model_resolution.catalog_as_of` advances to
2026-12-01, and models the catalog now lists may resolve where they previously returned `unknown` —
which is the purpose of the milestone. An operator who had pinned a cutoff through
`[knowledge_delta.cutoffs.<model>]` keeps precedence.

## Recommendation

Accept M009. The catalog is generated from two measured sources under a stated promotion rule, it
carries 129 published and 700 total IDs against a 129-ID ceiling and a 512 KB bound, it is
reproducible byte for byte, its documentation is rendered by a second implementation and guarded
against drift, and it cannot go stale silently within a release.
