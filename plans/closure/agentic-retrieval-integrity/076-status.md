# M076 — Document-Declared Publication Dates for `knowledge_brief` — Closure Evidence

Status: closed
Date: 2026-12-03

## Source plan and roadmap

Source plan: `plans/implementation/agentic-retrieval-integrity/076-document-declared-publication-dates.md`

Roadmap: `plans/subsystems/agentic-retrieval-integrity-roadmap.md` M076

Registered by: `plans/registry.md` revision 15, from the 2026-12-02 decision that a page-declared
date is labelled, not hidden. Revision 16 recorded the implementation landing while the milestone
stayed `active`; revision 20 records this closure.

Decision authority: `plans/003-planning-process.md` §7 and the 2026-12-02 operator decision. The
authorisation covered one **response-side** key and nothing else: no new tool, argument, preset,
provider, default, `WarningCode`, or advertised-schema key.

## Repository baseline reviewed

Reviewed base: the plan's `0887a68` on `release/v0.4.5`. The implementation landed in `c478f0e`
on the same branch, which is also `origin/release/v0.4.5`; that commit carries M076 and M077, whose
hunks interleave, and it sits on top of `7c67254` (the `calamine`/`pin-project-lite` remediation) and
`2a194ba` (the README performance section). The closure evidence below was produced on
that commit, not on the earlier uncommitted tree the plan's `Implementation state` section named.

## Executive finding

M076 is closed. `knowledge_brief` has a second, declared source for an evidence date: an
article-scoped publication declaration in the page the brief already fetches. Every delta now
states `date_source`, `provider_index` or `document_metadata`, so a provider's index timestamp
and a claim the page makes about itself are no longer indistinguishable. The provider timestamp
still wins; a page that declares nothing leaves the card `undated` and `no_dated_sources` remains
a legitimate empty state.

The source is bounded and static. The scan reads at most 64 KiB from the front of the body, at most
eight JSON-LD blocks of at most 32 KiB each at a nesting depth of at most 32, and keeps at most
eight declarations. Accepted values are JSON-LD `datePublished` and the
`article:published_time` / `og:article:published_time` meta values written as ISO-8601 dates or
date-times; prose, relative strings, URL slugs, and `<time datetime>` are refused, a malformed
block yields nothing rather than an error, and a declared date before 1990-01-01 or after tomorrow
is unusable. Disagreeing declarations keep the delta `conflicted` and `indeterminate` at the
coarsest precision. Document-dated evidence is never written to the index: the delta carries
`indexable: false` and `retain` emits `knowledge_brief_document_dates_not_retained`.

The measured rate is low and is reported as such: three of eighteen fetched pages declared a usable
date (0.167 of fetched, 0.15 of the sample of twenty). M076 therefore makes no claim that
`no_dated_sources` is resolved under the shipped keyless defaults, and it does not claim M074 F4.

## Requirement-to-evidence matrix

| Requirement | Evidence | Result |
|---|---|---|
| WP1 — JSON-LD `datePublished` is read with its field and precision | `json_ld_date_published_is_read_with_its_field_and_precision`; `@graph` and reduced precision in `json_ld_graph_and_reduced_precision_are_read` | pass |
| WP1 — both accepted meta values are read | `article_published_time_meta_values_are_read` (both in one fixture) | pass |
| WP1 — a page without a declaration yields nothing | `a_page_without_a_declaration_yields_nothing` | pass |
| WP1 — malformed JSON-LD is not an error | `malformed_json_ld_yields_nothing_rather_than_an_error` | pass |
| WP1 — prose, relative, and non-ISO values are refused | `prose_relative_and_non_iso_values_are_refused` | pass |
| WP1 — `<time datetime>` without an article-scoped selector is refused | `time_elements_are_not_read_without_an_article_scoped_selector` | pass |
| WP1 — the scan stops at its byte ceiling | `the_scan_stops_at_its_byte_ceiling` | pass |
| WP1 — the declaration count is bounded and repeats deduplicate | `the_declaration_count_is_bounded`; `repeated_identical_declarations_are_deduplicated` | pass |
| WP2 — the declaration reaches `FetchedEvidence`, absent when none | `src/mcp/tools/knowledge_brief.rs:144-159`; `a_page_without_a_declaration_leaves_the_empty_state_unchanged` | pass |
| WP2 — the `fetch` payload documents the new field | `docs/tool-matrix.md:210`; `batch_fetch_retrieval` 33 passed | pass |
| WP3 — an undated card is dated from the document | `a_document_declared_date_dates_an_undated_card` | pass |
| WP3 — a provider timestamp keeps `provider_index` | `a_provider_timestamp_keeps_the_provider_index_source` | pass |
| WP3 — a declaration outside the sanity bound is not used | `declared_dates_outside_the_sanity_bound_are_not_used` | pass |
| WP3 — disagreeing declarations stay conflicted | `disagreeing_declarations_stay_conflicted` | pass |
| WP4 — every delta carries `date_source` | `after_cutoff_publication_is_emitted_and_labeled`; `published_only_matches_the_pinned_response_body_bytes`; `date_accounting_matches_selected_cards_and_emitted_deltas` | pass |
| WP4 — the advertised surface and the pinned fingerprints are unchanged | `full_preset_advertisement_is_byte_identical_to_the_pinned_surface`: `2497d6cf7194bedd` at 32,862 bytes and `28b4e2b35bcb18f6` at 22,113 bytes | pass |
| WP1 — the cache key moves to renderer version 8 | `src/fetch/cache.rs:724`; `derived_key_renderer_version_isolates_pre_encryption_refusal_entries`, `cache_derived_does_not_serve_pre_encryption_refusal_entries`, `cache_derived_does_not_serve_pre_container_fidelity_entries` | pass |
| Non-goal — document-dated evidence is not laundered into the index | `document_dated_deltas_are_not_retained_and_say_so`; `src/meta/knowledge_delta/execute.rs:499` | pass |
| WP5 — coverage measured and retained before any claim | `~/eggsearch-evidence/2026-12-02/m076/probe-20261202T200152Z.json` and `summary.json`: 20 sampled, 18 fetched, 3 declared | pass |
| WP6 — the gate | `make check` exit 0 at `c478f0e` | pass |

## Production implementation evidence

- `src/fetch/extract.rs`: `extract_declared_publication_dates` (:535) is the bounded static scan;
  `normalize_declared_date` (:664) accepts `YYYY`, `YYYY-MM`, `YYYY-MM-DD`, and an ISO date-time
  whose date part is one of those forms. The ceilings are `MAX_DECLARED_DATE_SCAN_BYTES` (64 KiB),
  `MAX_DECLARED_DATE_BLOCKS` (8), `MAX_DECLARED_DATE_VALUES` (8), `MAX_JSON_LD_BLOCK_BYTES`
  (32 KiB), and `MAX_JSON_LD_DEPTH` (32).
- `src/fetch/client.rs:1562`: the scan runs only for HTML when the extract mode is not
  `MetadataOnly`.
- `src/core/document.rs:511`: `FetchDocument.declared_dates`, serialized only when non-empty.
- `src/fetch/cache.rs:323` counts the declaration strings in the entry size; `:724` sets
  `renderer_version: 8`.
- `src/mcp/tools/knowledge_brief.rs:144`: the brief reads `document.declared_dates` into
  `FetchedEvidence`, defaulting to absent rather than a fabricated date.
- `src/meta/knowledge_delta/execute.rs`: `judge_document_dates` (:697) applies the bounds and the
  agreement rule; `document_dated_delta` (:759) builds the dated delta with
  `DATE_SOURCE_DOCUMENT_METADATA`; the retain branch (:499) counts document-dated deltas and warns
  instead of writing them.
- `src/core/knowledge_delta.rs:103,106`: `DATE_SOURCE_PROVIDER_INDEX` and
  `DATE_SOURCE_DOCUMENT_METADATA` are the only two values.
- Documentation: `docs/tool-matrix.md:210` (the payload list), `docs/agent-workflows.md:254` (the
  dated-evidence contract), `architecture/evidence-workflow.md:298` (the two sources).

## Verification executed

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief      # 31 passed
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_quality    # 5 passed
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract          # 26 passed
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_2026_protocol          # 14 passed
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test batch_fetch_retrieval      # 33 passed
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration      # 159 passed, 1 ignored
RUSTUP_TOOLCHAIN=1.89.0 make check                                                           # exit 0
```

`make check` at `c478f0e` ran every target: `fmt`, `clippy --all-targets --all-features -- -D
warnings`, the no-default-features check, the documents feature-off parity lane,
`cargo test --all-features`, `hygiene`, `dependency-policy` (`advisories ok, bans ok, licenses
ok, sources ok`), and `packaging-check` (`workflow-pin-check: ok`, `packaged-assets: ok`,
`planning-consistency: ok`, `catalog-verify: manifest and coverage table are current`).

The m010 pinned response fixture was re-pinned through its sanctioned regeneration path
(`EGGSEARCH_REGENERATE_M010_PUBLISHED_ONLY_FIXTURE`), because every delta now carries
`date_source`; `published_only_matches_the_pinned_response_body_bytes` compares the regenerated
bodies byte for byte.

## Invariant review

- No tool, argument, preset, provider, default, configuration key, or `WarningCode` was added.
- The advertised schema is unchanged: `deltas` remains an unconstrained array, and both pinned
  fingerprints and byte counts still match.
- Trust is unchanged: document-declared dates stay `external_untrusted` and are labelled as
  page-authored evidence rather than promoted to a provider timestamp.
- `no_dated_sources`, `no_temporal_claim`, and `not_evidence_of_absence` keep their meanings; an
  unknown cutoff stays unknown.
- A declared date is refused rather than guessed when it is malformed, out of bounds, or written in
  a form the extractor does not accept.

## Migration and compatibility review

- Every `knowledge_brief` delta gains `date_source`; no field is removed or renamed. A caller that
  ignored the key is unaffected, and one that reads it can now distinguish the two sources.
- `fetch` gains `document.declared_dates`, absent when a page declares none, so existing payload
  consumers see no empty new key.
- The cache extraction key moves to renderer version 8, so entries written before the declaration
  scan existed are not served as if they had been scanned. The bump is intentional and pinned in
  three tests.
- The m010 response-body fixture changes only by the added `date_source` key, through the
  documented regeneration flag.

## Deviations

1. **The implementation landed in a shared commit.** M076 and M077 share one commit (`c478f0e`)
   because their hunks interleave in `src/mcp/tools/web_fetch.rs`,
   `src/fetch/client.rs`, `src/core/warning.rs`, `plans/registry.md`, and `CHANGELOG.md`; a
   dedicated M076 commit would have required hunk surgery with no guarantee that the intermediate
   tree compiled. The plan's `Implementation state` line, which named an uncommitted tree on
   `0c0dafb`, was updated to name the commit. The dependency remediation is the earlier, separate
   commit `7c67254`.
2. **The probe script was not retained.** The WP5 summary records the invocation, the binary, the
   sample composition, the per-URL results, and the interpretation, and states that the driving
   script lived in `/tmp` and was not kept. Reproduction therefore requires rebuilding the driver
   from that description; the retained JSON is the evidence.
3. **`og:article:published_time` has no live hit.** The sample exercised JSON-LD `datePublished`
   once and `article:published_time` twice; the `og:` variant appeared zero times, so its support
   rests on the extractor test rather than on the measurement. This is stated in the summary's
   `interpretation.fields`.

## Known limitations

1. **The rate is low and bounded by the call.** Three of eighteen fetched pages declared a usable
   date (0.167 of fetched, 0.15 of sampled). The pass covers only candidate cards the brief already
   selected and fetched, at most three undated cards per call, so it bounds how often the new source
   can fire, not how many pages on the web declare a date.
2. **The sample is one date on one egress class.** Twenty URLs across nine page categories, fetched
   keyless and directly on 2026-12-02. The summary explicitly does not claim precision or accuracy
   of declared dates, and no declaration was cross-checked against an authoritative
   first-publication timestamp.
3. **The index has no declaration-source field.** Document-dated deltas are not retained; `retain`
   warns with `knowledge_brief_document_dates_not_retained` instead of laundering a page claim into
   a provider timestamp. Migrating the index schema is a separate decision.
4. **`dateModified` and HTTP `Last-Modified` stay deferred.** A modification time is not a
   publication event, and the index path would report it as `after_cutoff`.
5. **`no_dated_sources` is not resolved.** Under the shipped default provider set no provider
   advertises `result_timestamps`, so a default-only brief can still return the empty state; M074
   F4 remains disclosed and closed on its own terms.

## Unresolved findings by severity

- **High:** none.
- **Medium:** M074 F4 (no timestamp-capable provider under the shipped defaults) remains; M076 adds
  a second source but does not change the provider set.
- **Low:** the WP5 probe driver was not retained; the measurement is reproducible only from its
  recorded invocation and sample.

## Roadmap disposition

M076 is closed. The workstream stays `active` under the written rule because M075 is `ready`;
M001–M074 and M076–M077 are closed and nothing else is outstanding.

## Registry updates

- `plans/registry.md`: the subsystem row reads `active; M001–M074 closed; M075 ready; M076 closed;
  M077 closed` and revision 20 records this closure; the milestone row is `closed` and points at
  this record.
- `plans/subsystems/agentic-retrieval-integrity-roadmap.md`: the status line, the dependency graph,
  the milestone row, and § 9 record M076 closed.
- The source plan's `Status:` header is `closed`.

## Recommendation

Keep the source, and keep the labelling: a declared date is useful only while a caller can tell it
from a provider timestamp. Do not claim the empty state improved; if that claim is wanted, the next
step is a larger sample under a fixed egress class and a decision about a timestamp-capable default
or a provider-selection surface, both of which are contract changes. M075 is the next registered
milestone.
