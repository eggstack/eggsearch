# M009 — Catalog Fact Coverage and Build-Time Sync

Status: closed
Date: 2026-12-01
Subsystem: knowledge-delta
Milestone class: capability and infrastructure (corrective to M005's recorded breadth limitation)
Planning baseline: `aef3e19713ee27eca5bc8128eee4ce36e6a68a9b` on `feat-auto-20261126-82ca75e6`
Corrects: the sixteen-ID catalog that M005 recorded as a breadth limitation, and the manual procedure that keeps it current. This milestone does not reopen M005 or alter its eleven published values.
Closure: `plans/closure/knowledge-delta/009-status.md`

## Decision authority

ADR-0029 Decision 2 (build-time refresh permitted; runtime metadata fetching stays out of scope), ADR-0020 as amended by ADR-0029, ADR-0021; `plans/000-long-term-specification.md` §§1–4, 7–9; `plans/003-planning-process.md` §7 and §10. The M005 archived plan's import-hygiene package (`plans/archive/implementation/knowledge-delta/005-verified-model-cutoff-coverage.md` §3) remains the governing constraint on what may be imported.

## References

- Manifest and validation: `src/meta/knowledge_delta/catalog.json` (194 lines, 6,313 bytes, 16 entries), `catalog.rs` — `CatalogEntry` (`:7`), `Catalog::embedded` (`:49`), `validate` (`:61`, cap at `:66`), `verify_snapshot` (`:222`).
- Bundled rows: `src/meta/knowledge_delta/snapshot.rs` (114 lines, 11 rows); `SnapshotRow` in `src/core/knowledge_delta.rs:502`; `resolve_cutoff` at `:513`.
- Call sites: `src/meta/knowledge_delta/execute.rs:12, 117, 906`; `tests/knowledge_delta_brief.rs:298, 440`; `tests/knowledge_delta_catalog.rs`.
- Operator documentation: `docs/knowledge-delta-cutoffs.md` (manual coverage table at `:50`), `docs/config.md:727-748`, `architecture/research.md:293`.
- Build and release: `Makefile:3` (`check`), `packaging/expected_release_assets.py`, `release/eggpack/github-policy.json` (`triggers: ["workflow_dispatch"]`), `packaging/check-workflow-pins.py`, `src/fetch/limits.rs:200` (2,000,000-byte body cap), `src/update.rs:22` (4 KiB checksum cap).
- Retained measurements: `~/eggsearch-evidence/2026-12-01/knowledge-delta-ladder/measurements.json`; models.dev digest `97a2861589ad1c449ab6233bfd3ebc4431fb7ac2c3c565918a8614d263f3c6df`, OpenRouter digest `77803d35a7de4834e602b64fd35b3b41ee2638ec5a89965cc25f0620d83f58cb`.

## Objective

Make the bundled catalog carry the facts the M008 ladder needs, at a scale that covers the models agents actually name, with a reproducible build-time procedure that keeps it current without adding a runtime network call.

The user-visible exit: a model that today resolves to nothing — `muse-spark-1.3`, `deepseek-v4-pro`, `glm-5.3`, or any gateway-prefixed spelling of an already-known ID — resolves to a published cutoff, a labelled derived cutoff, or an explicit conflict/no-cutoff disposition, and the operator can regenerate the catalog with one command and review the diff.

## Current implementation evidence

- The catalog holds sixteen IDs: eleven `verified`, five `no_published_cutoff`. `resolve_cutoff` reads only the compiled snapshot, so the five dispositions are invisible to callers, and no gateway-prefixed ID (`openai/gpt-6-astra` is the single alias present) matches. Under a provider-of-record rule only 137 distinct IDs carry a vendor-namespace cutoff in the sampled source; the 1,344 figure counts reseller namespaces, so the published tier is inherently small and the derived rung carries the long tail.
- `Catalog::validate` rejects more than 128 entries (`catalog.rs:66`), pinned by `tests/knowledge_delta_catalog.rs:209`. `verify_snapshot` requires exact field-for-field parity in both directions (`catalog.rs:222`), which is why the snapshot is hand-maintained.
- `snapshot.rs` uses `&'static str` rows; at roughly ten lines per row, 300 rows would be about 3,000 lines, over the 1,600-line rule in `AGENTS.md`. A generated Rust file is therefore not a viable target; the embedded manifest must become the table.
- `docs/knowledge-delta-cutoffs.md` mirrors the catalog by hand, and no test references it. It already states a count ("11 of 16") that a larger catalog would falsify.
- Source survey, measured 2026-12-01 and retained at the path above: models.dev serves 324 provider namespaces and 9,671 model entries, 5,450 of which carry a cutoff, resolving to 2,667 distinct IDs — 1,344 with a cutoff, 1,323 with a release date only, and none with neither. 100 of the 1,344 carry conflicting values across providers. OpenRouter serves 469 entries, 138 with a day-precision cutoff.
- Cross-source agreement over 101 overlapping IDs: 66 exact, 2 within a month, 33 disagreeing by more than a month. models.dev reproduces all eleven published catalog values exactly, and supplies a value for three of the five `no_published_cutoff` rows — one of which it contradicts itself on (`deepseek-v4-pro` has both 2025-05 and 2026-01).
- Transport facts for any future refresh: models.dev v1 `api.json` is 6,619,751 bytes and exceeds the 2,000,000-byte bounded body cap; its experimental v2 index is 68,248 bytes with per-provider shards of 27,569 (anthropic) and 112,263 (openai) bytes; OpenRouter is 909,875 bytes. Only the v2 index-plus-shard shape and OpenRouter fit the cap.
- The release pipeline declares `workflow_dispatch` as its only trigger and validates pins, so a scheduled sync workflow would require a policy change. The generator therefore belongs behind a Make target and a release-time freshness gate, not a new cron workflow.

## Contract and invariants

- **The manifest is the only source of truth.** The compiled table is generated from it; no row is hand-written twice. `verify_snapshot` survives as a generated-output parity check.
- **Tiers are labelled, never merged.** `origin` keeps `provider_official` for vendor-published values; secondary rows use `models_dev` or `openrouter` and carry `corroboration` (`official_confirmed`, `secondary_agreement`, `secondary_single`). A disagreement beyond precision coarsening is `unresolved_conflict` and never resolves. A secondary row never reports `provider_official: true`.
- **Provider of record.** Only a family's canonical vendor namespace may be promoted; reseller namespaces may corroborate or flag a conflict but never supply the promoted value. The mapping is data, recorded in the generator and reviewed with the diff.
- **Aliases are lookup keys, not identities.** Gateway prefixes are stripped for lookup; `.` and `-` are folded only between version digits; `-contributor`, `-free`, and `:batch` variants are their own catalog rows, because they ship as separate releases (kilo records `muse-spark-1.2-contributor` on 2026-08-21 against `muse-spark-1.2` on 2026-08-05).
- **Facts are precision-preserving.** A month-only source value stays `month`; a day value stays `day`; no promotion, no normalization to midnight.
- **Determinism.** Entries sort by `model_id`, aliases by name, and the generator is idempotent: two runs over the same inputs produce byte-identical files. The generator records the source digest it read.
- **No runtime network.** Nothing in this milestone fetches model metadata while serving. Tests are keyless and offline.
- **Bounds.** The manifest stays under 1,024 entries and 512 KB; the generator refuses to emit more and reports what it dropped.
- **Unchanged surface.** No tool, alias, preset, schema, or default change. The eleven published rows keep their dates, precision, sources, and anchors.

## Work packages

**P1 (S) — Tier policy and validation.** Add `corroboration` to `CatalogEntry`, extend `validate` to enforce tier rules (a secondary row needs a non-empty `source_url`; `official_confirmed` requires matching published text; a conflict must carry both URLs in `note`), and raise the cap to 1,024 with a bounded manifest size. Update `tests/knowledge_delta_catalog.rs:209` and add fixtures for each tier and each rejection.

**P2 (M) — Generated table.** Replace the hand-written rows with a table built from the embedded manifest: keep the name `BUNDLED_CUTOFF_SNAPSHOT` as a `OnceLock<Vec<CutoffRow>>` accessor (or an equivalent accessor with the call sites updated), give `resolve_cutoff` an owned row type, and build a `model_id`/`alias` index once so resolution stays linear-free. `tests/knowledge_delta_brief.rs:298,440` and `execute.rs:906` compute `catalog_as_of` from the table and must be updated together. Keep `verify_snapshot` as a check that the generated table matches the manifest.

**P3 (M) — Generator.** Add `packaging/sync-knowledge-cutoffs.py`: read models.dev (v1 when run locally without a bound, v2 index plus shards when the bounded path is used) and OpenRouter, apply the provider-of-record, alias, precision, conflict, and cap rules, merge into the existing manifest without dropping a `verified` row or its provenance, and emit `catalog.json` plus the generated table. It must print a summary (added, updated, conflicted, dropped, digest) and refuse to write when a published value would change without an explicit `--allow-update` for that ID.

**P4 (S) — Make targets.** `make catalog-sync` performs the network run and is never part of `check`. `make catalog-verify` regenerates offline from the checked-in manifest and diffs, and joins `packaging-check` inside `make check`. No new GitHub workflow: `release/eggpack/github-policy.json` allows `workflow_dispatch` only, so a refresh is either a maintainer run or a dispatch job.

**P5 (S) — Generated documentation and its guard.** Generate the coverage table and the count sentence in `docs/knowledge-delta-cutoffs.md` from the manifest, and add a test that regenerates and compares, so the table cannot rot silently. Update `docs/config.md:735-744`, `architecture/research.md:293`, and `docs/test-inventory.md` for any new suite.

**P6 (M) — Tests.** Tier admission and rejection, provider-of-record precedence, conflict disposition (`deepseek-v4-pro` must resolve to `unresolved_conflict`, never to 2025-05 or 2026-01), alias folding that must not merge `muse-spark-1.3` with `muse-spark-1.3-contributor`, precision preservation, cap and size bounds, generator idempotence, and a network-free guarantee for every test in the lane.

**P7 (S) — Freshness gate.** Fail `make release-check` when `catalog_as_of` is older than 120 days, naming the command that refreshes it. This is the mechanism that keeps the list current without a scheduler.

**P8 (S) — Closure record.** Write `plans/closure/knowledge-delta/009-status.md` with the achieved coverage (numerator and denominator), the conflict count, the generator digest, the idempotence run, and the retaken source digests.

## Ordering and dependencies

- **Hard:** ADR-0029 accepted. Satisfied 2026-12-01.
- **Hard:** M008 P1 defines the optional fact fields (`release_date`, `family`, `parent_model_id`, `measured_horizon`, `fact_origin`); this milestone fills them at scale and must not redefine them.
- **Hard within the milestone:** P1 and P2 before P3; P3 before P4–P6; P5 after P3.
- **Soft:** M008 P2–P6 consume the facts; the ladder is verifiable before this milestone lands.
- **No dependency** on the index, the browser path, or the egress feature.

## Verification

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test knowledge_delta_catalog
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_quality
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test docs_links
RUSTUP_TOOLCHAIN=1.89.0 make catalog-verify
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

The generator run is a maintainer action; its output is reviewed as a diff. Every gate is captured with its real exit status, and no test may require network access or credentials.

## Acceptance criteria

- At least 600 distinct model IDs resolve, of which at least 120 resolve from a published value; the record reports numerator, denominator, sampling date, and source digest for both figures, and states the 137-ID vendor-namespace ceiling it was measured against.
- Every secondary row carries `origin`, `corroboration`, `source_url`, and `verified_at`; no secondary row reports `provider_official: true`.
- `deepseek-v4-pro` resolves to `unresolved_conflict` with both values and both URLs recorded, and never to a chosen date.
- `muse-spark-1.3` and `muse-spark-1.3-contributor` are distinct rows with their own release dates; neither is an alias of the other.
- The eleven published rows keep their dates, precision, source, and aliases; no published value changes without an explicit, recorded decision.
- Two consecutive generator runs over the same inputs produce byte-identical `catalog.json` and generated table; `make catalog-verify` is green and runs inside `packaging-check`.
- The documentation table regenerates to the same bytes as the checked-in file; a deliberate manifest change fails the guard until the doc is regenerated.
- `make check` passes; no test reaches the network; no runtime fetch, new tool, preset, or advertised-schema change is introduced.
- `make release-check` fails when `catalog_as_of` is older than 120 days and passes after a refresh.

## Stop conditions and non-goals

**Stop:** a source's terms do not permit storing or deriving from its data (OpenRouter's terms are unverified — if they do not, restrict it to generation-time corroboration and ship only the derived disposition); a family has no unambiguous provider of record; the merged manifest cannot stay under 512 entries without dropping a priority family; a published value would have to change to make the tier policy work.

**Non-goals:** runtime metadata fetching or a background refresher; a new MCP tool or a `catalog` argument; scraping vendor pages as the primary tier (official values stay human-verified); treating a reseller value as a vendor value; extending the alias fold across version numbers; changing the comparison rule or the delta identity formula; publishing a count without its denominator.

## Sequencing note

M008 alone converts an empty result into a labelled derived cutoff for models whose facts are recorded. M009 alone enlarges the catalog but leaves the ladder without its gate. The user-visible fix for the motivating case requires both, in the order M008 then M009.
