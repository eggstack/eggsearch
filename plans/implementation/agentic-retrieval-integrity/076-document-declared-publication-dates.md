# M076 — Document-Declared Publication Dates for `knowledge_brief`

Status: closed
Date: 2026-12-02
Subsystem: agentic retrieval integrity
Milestone class: capability (evidence dating; bounded fetch extraction)
Baseline: commit `0887a68` on `release/v0.4.5`
Extends: M074 F4 (disclosed, closed) and knowledge-delta M001/M004 (closed). It records the
operator decision of 2026-12-02 that a page-declared date carries `date_source: document_metadata`.
Closure: `plans/closure/agentic-retrieval-integrity/076-status.md`

Decision authority: `plans/003-planning-process.md` §7. The 2026-12-02 decision authorises one new
**response-side** key and nothing else: no new tool, argument, preset, provider, default,
`WarningCode`, or advertised-schema key.
References: `src/fetch/extract.rs`; `src/fetch/cache.rs`; `src/mcp/tools/knowledge_brief.rs`;
`src/meta/knowledge_delta/execute.rs`; `src/core/knowledge_delta.rs`; `src/mcp/output_schema.rs`;
`docs/tool-matrix.md`; `architecture/fetch.md`; `architecture/evidence-workflow.md`; ADR-0020.

## Objective

Give `knowledge_brief` a second, declared source for an evidence date: a bounded static read of
article-scoped machine-readable publication declarations in the page it already fetches, labelled
per delta as `date_source: document_metadata`. The provider's index timestamp stays the first
source and keeps `date_source: provider_index`.

This milestone exists because the two date axes fail differently. The model axis is covered: 129 of
700 catalog rows resolve a published cutoff and the rest are ladder-backed on models.dev facts. The
evidence axis has exactly one source, `card.metadata.published_at`
(`src/meta/knowledge_delta/execute.rs:546-568`), so under the shipped keyless defaults it is empty and
the brief reports `no_dated_sources`.

## Current implementation evidence

- No HTML date extractor exists. `src/fetch/extract.rs` builds blocks and chunks only; the sole date
  parsing in `src/` is PubMed's structured `pubdate`/`epubdate`
  (`src/meta/engines/pubmed.rs:263-310`). The absence was recorded when the tool was planned
  (`plans/archive/implementation/knowledge-delta/001-cutoff-aware-knowledge-brief.md:56`) and still
  holds.
- Deltas already carry `date_basis`, `precision`, `temporal_relationship`, `conflicted`, and
  `normalized_date` (`src/meta/knowledge_delta/execute.rs:924-948`), and `DateBasis` already includes
  `publication` and `page_update` (`src/core/knowledge_delta.rs:53-70`). What is missing is the
  declaration source, not the vocabulary.
- `TemporalRelationship` has exactly three values, `after_cutoff`, `on_or_before_cutoff`, and
  `indeterminate` (`src/core/knowledge_delta.rs:86-99`). There is no weaker relationship to reuse, so
  a page-declared publication date is compared exactly like a provider date and is distinguished only
  by `date_source`.
- `knowledge_brief` advertises `deltas` as an unconstrained array with `additionalProperties: true`
  (`src/mcp/output_schema.rs:9-24,132-145`), and the input-schema parity test compares request types
  only (`tests/tool_inventory_parity.rs:417-436`). A response-side `date_source` therefore leaves the
  advertised surface and the pinned fingerprints untouched: `2497d6cf7194bedd` with 32,862 bytes and
  `28b4e2b35bcb18f6` with 22,113 bytes (`tests/mcp_tool_contract.rs:717-737`). The earlier assumption
  that this field would need an authorised re-pin was wrong; it does not.

## Decision recorded

A page-declared date is labelled, never hidden. Every delta states its `date_source`, so an agent can
tell a provider index timestamp from a claim the page makes about itself, and the fetched document
keeps its `trust: external_untrusted` marker. The alternative - reusing `date_basis: publication` with
no declaration source - was declined because a lower-trust date would silently inherit the credibility
of a provider timestamp.

## Contract and invariants

- Accepted declarations, article-scoped only: JSON-LD `datePublished` and
  `<meta property="article:published_time">` / `og:article:published_time`, both mapped to
  `publication`. Nothing else in this milestone.
- Refused: prose date strings, URL-slug date segments, relative strings such as `2 days ago`,
  `<time datetime>` without an article-scoped selector, and any client-side execution.
- Sanity bound: a declared date before 1990-01-01 or after now + 1 day is unusable; the delta stays
  undated.
- Two declarations that disagree produce `conflicted: true` and `temporal_relationship: indeterminate`.
  Never pick-first.
- `date_source` is one of `provider_index` (the existing behaviour and the default) or
  `document_metadata`.
- A page that declares nothing leaves the card `undated`, and `no_dated_sources` stays a legitimate
  empty state.
- An unknown cutoff stays unknown: `no_temporal_claim` and `not_evidence_of_absence` are unchanged.
- The pinned fingerprints and advertised byte counts do not change. If a package cannot land without
  changing them, it stops and returns a decision.
- No new `WarningCode`, argument, provider, or default.

## Work packages

### WP1 — Bounded static extractor for article-scoped declarations (P1, M)

Add a head-scoped scan to the fetch extraction path that reads JSON-LD `datePublished` and the
`article:published_time` / `og:article:published_time` meta values, bounded by a byte ceiling and a
declaration count. Accept strict ISO-8601 dates and date-times only, and report the declaration field
and the source URL with the value.

`renderer_version` moves 7 to 8 (`src/fetch/cache.rs:721`), with its pinned assertions updated
(`src/fetch/cache/tests.rs:1054,1087,1118`).

Acceptance: a static fixture page declaring `datePublished` yields the date, its precision, and the
field name; a page with no declaration yields nothing; a page whose JSON-LD is malformed yields
nothing rather than an error; the scan never reads past its byte ceiling.

### WP2 — Carry the declared date to the brief (P1, S)

Carry the extracted declaration on the fetched document and into `FetchedEvidence`, which today has no
date field (`src/mcp/tools/knowledge_brief.rs`). If the value surfaces in the `fetch` payload it is
documented for `fetch` in the same change, and `tests/batch_fetch_retrieval.rs:2097` must still pass.

Acceptance: the brief's fetcher receives the declared date and its field name for a fixture page; the
value is absent, not defaulted, when the page declares none.

### WP3 — Date a candidate from the document when the provider is silent (P1, M)

A card with no provider timestamp but a fetched document declaration becomes a dated candidate with
`date_basis: publication` and `date_source: document_metadata`. A provider-dated card keeps
`provider_index` even when a document declaration also exists.

Acceptance: a fixture page yields a delta with `date_source: document_metadata` and the relationship
the comparison rule gives; the same page served with a provider timestamp keeps
`provider_index`.

### WP4 — Emit `date_source` on every delta (P1, S)

Every delta states `date_source`. Response-side only: the advertised output schema stays permissive and
the pinned fingerprints stay unchanged.

Acceptance: every emitted delta carries the key; the four pinned values in
`tests/mcp_tool_contract.rs:717-737` are unchanged; `tests/mcp_2026_protocol.rs:148,165` still passes.

### WP5 — Measure the coverage before calling it a fix (P2, S)

Measure what share of representative keyless-fetched pages declare a machine-readable publication
date, and retain the run under `~/eggsearch-evidence/2026-12-02/m076/` with probe identifiers, the
date, the version, and the egress class.

Acceptance: the record names the sample, the hit rate, and the per-field counts. The milestone does
not claim F4 is resolved before this number exists, and it reports the rate even when it is low.

### WP6 — Verification (P1, S)

Add the extractor, plumbing, and emission tests, then run the gate.

Acceptance: each new test fails when its change is reverted, and `make check` passes.

## Ordering and dependencies

WP1 precedes WP2, which precedes WP3. WP4 lands with WP3. WP5 follows WP3 and precedes any claim that
the empty state improved. WP6 runs last.

Dependencies: hard - none. Interface - M074 (closed, the F4 record), knowledge-delta M004 (closed),
ADR-0020 (accepted, the request and comparison contract), ADR-0006 (keyless HTML engines are
first-class).

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_quality
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_2026_protocol
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test batch_fetch_retrieval
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Acceptance criteria

- A static page declaring JSON-LD `datePublished` produces a delta with `date_basis: publication` and
  `date_source: document_metadata`.
- A static page declaring `article:published_time` produces the same.
- A page with no declaration leaves the card `undated` and the empty state unchanged.
- Two disagreeing declarations produce `conflicted: true` and `indeterminate`.
- A future-dated or pre-1990 declaration is not used.
- A provider-dated card keeps `date_source: provider_index`.
- The advertised fingerprints and byte counts are unchanged.
- The coverage measurement is retained and reported with its sample and hit rate.
- `make check` passes.

## Stop conditions and non-goals

Stop and return a decision if the field cannot land without changing a fingerprint pin or an
advertised byte count; if the scan cannot be bounded by bytes and declaration count; if a declaration
can only be read by executing JavaScript; or if the milestone would need prose, slug, or relative-date
inference to reach its acceptance criteria.

Non-goals: prose, slug, or relative-date inference; JavaScript execution; `dateModified` and HTTP
`Last-Modified` (deferred, because a modification time is not a publication event and the index path
would currently report it as `after_cutoff`); adding a `providers` argument; changing the default
provider set; claiming that `no_dated_sources` is resolved before WP5 reports its rate.

## Implementation state

Committed in `c478f0e` on `release/v0.4.5` — `make check` exits 0 on it.

| Package | State | Where it landed |
|---|---|---|
| WP1 | done | `extract_declared_publication_dates` and `normalize_declared_date` in `src/fetch/extract.rs`, under byte, block, value, size, and depth ceilings; `renderer_version` 8 with its three pinned assertions moved |
| WP2 | done | `FetchDocument.declared_dates`, carried into `FetchedEvidence`; the value is absent, not defaulted, when a page declares none |
| WP3 | done | `judge_document_dates` and `document_dated_delta`; a provider timestamp still wins and two disagreeing declarations stay conflicted |
| WP4 | done | `date_source` on every delta; the advertised fingerprints and byte counts are unchanged |
| WP5 | done | `~/eggsearch-evidence/2026-12-02/m076/probe-20261202T200152Z.json` with `summary.json` — 3 of 18 fetched pages declared a usable date |
| WP6 | done | gate green; the m010 fixture re-pinned through its sanctioned regeneration path |

Measured outcome: the new source fires on a minority of pages, so `no_dated_sources` remains a
legitimate default outcome and this milestone makes no claim that F4 is resolved.

Not done, as recorded in the non-goals: `dateModified` and HTTP `Last-Modified` stay deferred, and
the index schema is not migrated, so document-dated deltas are not retained and `retain` warns
instead of laundering a page claim into a provider timestamp.
