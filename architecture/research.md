# Research Subsystem Deep Dive

**Path:** `src/core/research.rs`, `src/meta/research_planner.rs`, `src/meta/research_workflow.rs`, `src/meta/research_grouping.rs`, `src/meta/research_evidence_analysis.rs`, `src/meta/research_suggested_fetches.rs`, `src/meta/adapter/research.rs`, `src/mcp/tools/research_search.rs`
**Purpose:** Multi-source evidence discovery with typed subquery planning, workflow scaffolding, deterministic grouping, claim/conflict/gap analysis, and ranked fetch suggestions.

---

## Overview

`research_search` fans out one user query into a bounded set of role-annotated
subqueries, aggregates provider results with RRF, groups cards into evidence
kinds, then derives claims, conflicts, source quality, and evidence gaps. The
orchestrator is `MetadataSearchAdapter::research_search`
(`src/meta/adapter/research.rs`); domain policy lives in the typed
`research_*` modules. Shared mechanics (attempt ledger, fetch candidates) come
from `src/meta/workflow.rs` and `src/meta/fetch_ranking.rs` — the research
modules keep their own planner, grouping, and builders and are never flattened
into a generic workflow.

---

## Core Types (`src/core/research.rs`)

`ResearchDomain` (9 variants: `General` default, `SoftwareArchitecture`,
`ApiDesign`, `DistributedSystems`, `Security`, `Performance`,
`LanguageEcosystem`, `MachineLearning`, `Infrastructure`) with
`ResearchDomain::parse()` accepting aliases (`architecture`, `api`,
`distributed`, `ml`, `infra`, `ecosystem`).

`ResearchSourceType` (13 variants): `PrimarySources`, `OfficialDocs`,
`Specifications`, `ReferenceImplementations`, `DesignDiscussions`,
`Benchmarks`, `SecurityConsiderations`, `IssueThreads`, `ReleaseNotes`,
`AcademicOrFormalSources`, `RecentNews`, `CommunityDiscussion`,
`Counterpoints`. `ResearchSourceType::parse()` accepts short aliases (`docs`,
`specs`, `reference`, `issues`, `releases`, `academic`, `news`, `community`,
`counterpoint`, …).

`ResearchWorkflow` (8 variants, default `General`): `ApiEvaluation`,
`LibraryComparison`, `MigrationPlanning`, `SecurityReview`,
`PerformanceInvestigation`, `EcosystemSurvey`, `ArchitectureDecision`,
`General`. `ResearchDepth` (`Quick`, `Standard` default, `Deep`).

`ResearchSearchRequest` carries `query`, `research_domain`,
`desired_source_types` (validated to at most 12 entries),
`include_counterpoints` / `include_primary_sources` /
`include_recent_discussion` / `include_security_considerations`,
`max_results` / `max_groups` / `max_per_group`, `freshness`, `timeout_ms`,
`providers`, plus workflow fields `workflow`, `depth`, `compare_targets`,
`constraints`, `known_context`. Helpers `effective_workflow()` and
`effective_depth()` default to `General` / `Standard`.

`ResearchSearchResponse` carries `query`, `mode`
(`"research_metasearch"`), `research_domain`, `subqueries`, `groups`,
`suggested_fetches`, `providers_queried`, `providers_failed`, `warnings`,
`trust_markers`, optional `workflow_context` and `telemetry`, plus the
analysis block (`claims`, `conflicts`, `source_quality`, `evidence_gaps`) and
the postprocessing block (`workflow_coverage`, `retrieval_summary`,
`conflict_metadata`, `evidence_role_summary`).

---

## Query Planning (`src/meta/research_planner.rs`)

`build_research_search_plan()` returns `ResearchSearchPlan { domain,
subqueries }`:

1. Empty `desired_source_types` falls back to `default_source_types()` — 6
   entries: `PrimarySources`, `OfficialDocs`, `ReferenceImplementations`,
   `DesignDiscussions`, `SecurityConsiderations`, `Counterpoints`.
2. `include_*` flags append their source type when `Some(true)`, without
   duplicating an already-listed type; `dedup()` runs after expansion.
3. More than `MAX_SUBQUERIES` (8) entries are reduced by
   `prioritize_source_types()` using `PRIORITY_ORDER` (`PrimarySources`,
   `OfficialDocs`, `Specifications`, `ReferenceImplementations`,
   `SecurityConsiderations`, `DesignDiscussions`, `Counterpoints`), then
   truncated. Reaching 8 subqueries emits a `subquery_cap_applied` warning
   downstream.
4. Each entry becomes a `ResearchSubquery` with sequential id `rq_{i}`,
   rewritten query, mapped `SearchIntent`, and the request `freshness`.

`intent_for_source_type()` maps source types to `SearchIntent`: docs-ish
types to `Docs`, `ReferenceImplementations` to `Code`, `DesignDiscussions`
and `IssueThreads` to `Issues`, `ReleaseNotes` to `Releases`,
`SecurityConsiderations` to `Security`, `RecentNews` to `News`, and
`Benchmarks` / `CommunityDiscussion` / `Counterpoints` to `Web`.

`build_query_for_source_type()` appends intent-specific suffixes, e.g.
`PrimarySources` → `"official docs source repository maintainer"`,
`Benchmarks` → `"benchmark performance latency throughput comparison"`,
`Counterpoints` → `"drawbacks limitations tradeoffs criticism
alternatives"`, `ReleaseNotes` → `"release notes changelog migration
breaking changes"`.

---

## Semantic Roles

Every planned subquery carries typed intended roles. The adapter maps each
`ResearchSubquery` into a `PlannedSubquery` (`label`, `query`, `priority`
from `research_subquery_priority()`, `intended_roles` from
`intended_roles_for_research_source_type()`, `repo_scope: None`,
`excerpt_count: 0`), where the roles vector is
`EvidenceRole::from_research_source_type(st)`. Roles flow into
`dispatch_subqueries()` and into each `RetrievalAttempt`, so the retrieval
summary can account per evidence role instead of per raw query string.

---

## Depth Control (`src/meta/research_workflow.rs`)

`max_subqueries_for_depth()` bounds total dimension subqueries: `Quick` → 4,
`Standard` → 8, `Deep` → 12. `build_workflow_dimensions()` generates the
deterministic per-workflow `ResearchDimension { name, purpose, source_types,
subqueries }` sets, then drops trailing dimensions (and finally truncates the
last dimension) until the total fits the depth budget.

Dimension builders and their literal names:

- `architecture_decision_dimensions` — 7 dimensions (`Official Docs &
  Specs`, `Reference Implementations`, `Design Discussions`, `Benchmarks &
  Performance`, `Security & Failure Modes`, `Migration & Adoption`,
  `Counterpoints & Tradeoffs`).
- `api_evaluation_dimensions` — 6 (`Official API Documentation`, `Examples
  & Tutorials`, `Source Implementation`, `Issues & Known Pitfalls`, `Version
  & Release Notes`, `Security & Compatibility`).
- `library_comparison_dimensions(query, compare_targets)` — an
  `Official Docs per Target` dimension plus `Benchmarks`,
  `Maintenance & Release Cadence`, `Security Advisories`,
  `Migration & Interoperability`, and a bounded (max 3)
  `Per-Target Deep Dives` dimension when more than one target is given.
- `migration_planning_dimensions` — 5 (`Migration Guides`, `Changelogs &
  Breaking Changes`, `Breaking-Change Issues`, `Before/After Examples`,
  `Security Changes`).
- `security_review_dimensions` — 5 (`Security Advisories`, `Threat
  Modeling`, `Hardening Guides`, `Issue Discussion`, `Community Analysis`).
- `performance_investigation_dimensions` — 4 (`Benchmarks`, `Profiling &
  Optimization`, `Performance Issues`, `Comparative Analysis`).
- `ecosystem_survey_dimensions` — 5 (`Ecosystem Overview`, `Popular
  Libraries`, `Community Sentiment`, `Recent Developments`, `Security
  Landscape`).
- `general_dimensions` — 5 (`Official Documentation`, `Implementation
  Evidence`, `Design Discussions`, `Security Considerations`,
  `Counterpoints`).

`build_interpreted_question()` prefixes the query per workflow
(`LibraryComparison` renders `"Compare a vs b regarding: …"`).
`build_workflow_context()` assembles `ResearchWorkflowContext` (workflow,
interpreted question, dimensions, coverage, gaps, first 5 suggested fetches
as `recommended_next_fetches`, gap-derived warnings).
`build_research_telemetry()` records workflow, depth, dimensions/subqueries
generated, diversity caps applied, coverage gaps, and later the routing
decision plus `CapabilityEnforcementTelemetry::for_research_search()`.

---

## Shared Primitives, Typed Policy

`src/meta/workflow.rs` owns domain-free mechanics shared by repo, research,
and security: `PlannedLane`, `RetrievalAttemptSet` (with `record`,
`extend`, `as_slice`, `From<Vec<RetrievalAttempt>>`), `NormalizedLaneResults`,
`EvidenceGroup<K>`, `CoverageSummary`, `FetchCandidateSet`, and
`WorkflowExecution` (`new(scope)`, `record_attempt` / `extend_attempts`,
`push_cards`, `coverage()`).

Research uses these without adopting domain policy: the adapter wraps
dispatch attempts via `RetrievalAttemptSet::from(dispatch.attempts.clone())`
and passes `attempt_set.as_slice()` to `provider_failures()`,
`build_retrieval_failures()`, and `postprocess()`. Suggested fetches are
built with `FetchCandidateBuilder::from_card()` and ranked through
`rank_and_select()` in `FetchRankMode::Research` mode. Planners
(`build_research_search_plan`, `build_workflow_dimensions`), grouping
(`classify_research_group`, `group_research_results`), and fetch builders
(`generate_research_suggested_fetches`) stay typed per domain — shared
helpers never absorb source-type taxonomy, quality signals, or reason codes.

When no native code-search provider is selected, each planned `repo_search`
text-query fallback is prefixed with `repo:<owner>/<repo>` when a repository
locator resolves. `repo_hints_not_enforced_natively` reports when no locator
resolved and the fallback could not be qualified.

---

## Result Grouping (`src/meta/research_grouping.rs`)

`classify_research_group()` honors an explicit `ResearchSourceType` hint via
`source_type_to_group_kind()`; otherwise it classifies by `SourceKind` plus
URL/title/snippet heuristics (RFC/spec hosts → `Specifications`, arxiv/acm →
`AcademicOrFormalSources`, benchmark keywords → `Benchmarks`, drawback /
limitation / tradeoff / criticism → `Counterpoints`, PRs and RFC-like issues
→ `DesignDiscussions`, plain issues → `IssueThreads`).

`group_research_results()` delegates to the shared `build_card_groups()`
with `CANONICAL_GROUP_ORDER` (13 kinds plus `Unknown`), per-kind labels from
`research_group_label()`, `max_per_group`, and `max_groups`; each card lands
in exactly one group and empty groups are omitted.

`classify_evidence_quality()` produces `EvidenceQuality` (12 variants:
`OfficialPrimary`, `MaintainerPrimary`, `StandardsOrSpecification`,
`VendorPrimary`, `PackageRegistry`, `AcademicOrFormal`, `BenchmarkOrMeasurement`,
`SecurityAdvisory`, `CommunityDiscussion`, `NewsOrPress`, `BlogOrTutorial`,
`Unknown`) from `SourceKind`, domain priors, and provider id.

---

## Claims, Gaps, Conflicts (`src/meta/research_evidence_analysis.rs`)

`analyze_research_evidence()` orchestrates `compute_source_qualities()`,
`extract_claims()`, `detect_conflicts()`, and `detect_evidence_gaps()`.

- `classify_source_class()` → `ResearchSourceClass` (14 variants:
  `OfficialDocs`, `ReferenceDocs`, `RepositorySource`, `MaintainerIssue`,
  `ReleaseNotes`, `Benchmark`, `Paper`, `StandardSpec`, `SecurityAdvisory`,
  `VendorBlog`, `EngineeringBlog`, `ForumThread`, `NewsArticle`, `Unknown`).
- `classify_quality_signals()` → `ResearchQualitySignal` (12 variants:
  `PrimarySource`, `MaintainedCurrent`, `VersionSpecific`, `CommitPinned`,
  `ReproducibleBenchmark`, `PeerReviewed`, `StandardSpecSource`,
  `MaintainerAuthored`, `StaleSource`, `SecondarySource`, `AnecdotalSource`,
  `MarketingSource`); stale detection uses year patterns in the URL.
- `extract_claims()` (bounded by `MAX_CLAIMS = 10`) emits one claim per
  group with ≥ 2 results; `Counterpoints` groups produce challenge text and
  their ids are appended to the last non-counterpoint claim's
  `conflicting_source_ids`. Confidence comes from the group's quality
  summary via `compute_claim_confidence()`.
- `detect_conflicts()` (bounded by `MAX_CONFLICTS = 5`) emits
  `conflict_counterpoints_0` when a counterpoint group exists, plus
  `conflict_quality_{kind}` entries for groups mixing high-tier
  (`OfficialDocs`, `StandardSpec`, `SecurityAdvisory`) and low-tier
  (`ForumThread`, `NewsArticle`) classes.
- Workflow gaps (`detect_gaps()` → `ResearchGapKind`, 8 variants:
  `NoPrimarySources`, `NoRecentSources`, `NoCounterpoints`,
  `NoImplementationEvidence`, `NoBenchmarks`, `NoSecurityDiscussion`,
  `NoMigrationDocs`, `ProviderCoverageLimited`) are workflow- and
  flag-conditional, and live in `src/meta/research_workflow.rs`.
  Evidence gaps (`detect_evidence_gaps()` → bounded by
  `MAX_GAPS = 9`, `ResearchEvidenceGapKind`, 8 variants: `NoPrimarySource`,
  `NoRecentSource`, `NoBenchmarkSource`, `NoSecuritySource`,
  `NoMigrationChangelog`, `OnlySecondarySources`,
  `ConflictingEvidenceUnresolved`, `VersionContextMissing`) each carry
  `AgentNextAction` follow-ups. Do not mix the two vocabularies.

`compute_coverage()` (also `src/meta/research_workflow.rs`) folds groups
into `ResearchCoverage`
(`primary_sources_found`, `official_docs_found`,
`implementation_sources_found`, `benchmark_sources_found`,
`security_sources_found`, `counterpoints_found`, `recent_sources_found`).

---

## Suggested Fetches (`src/meta/research_suggested_fetches.rs`)

`generate_research_suggested_fetches()` takes the first card of each
non-empty group, builds a `FetchCandidate` via `FetchCandidateBuilder`
(`group`, `expected_kind` from `expected_kind_for_group()`,
`recommended_extract_mode` from `recommended_extract_mode_for_group()`
— `None` for `ReferenceImplementations`, `Markdown` otherwise — plus
`source_role` / `evidence_confidence` carried from code evidence), and ranks
with `DiversityConfig { max_per_domain: 2, max_per_group: 0, total_cap: 8 }`.
Output `ResearchSuggestedFetch` entries carry sequential `priority`,
`score`, `rank_reasons`, `information_gain`, `source_class`,
`reason_code` (from `resolve_reason_code()`: `commit_pinned_evidence`,
`primary_advisory`, `official_docs`, `maintainer_source`,
`symbol_hint_match`, or per-group `counterpoint_evidence` /
`primary_source_evidence` / `benchmark_evidence` / `security_evidence` /
`release_notes_evidence` / `suggested_evidence`), and a `batch_item` via
`url_to_batch_web_item()`.

---

## RRF and Postprocessing (`src/meta/adapter/research.rs`)

Dispatch uses `candidate_pool_size(final_max, max_results_cap)` and
`dispatch_subqueries()`; `aggregate_source_cards()` merges engine rows with
RRF (`aggregate_rrf()`, `RRF_K = 60.0`) into sanitized `SourceCard`s. After
grouping and `apply_diversity_caps()`, each group's cards pass through
`materialize_evidence_roles()`, and the full card set plus
`providers_failed`, `queried_ids`, the resolved workflow model (via
`resolve_workflow_model_with_context()` mapping research workflows and
research domains to `WorkflowKind`), and `attempt_set.as_slice()` go through
`evidence_postprocess::postprocess()`, yielding `workflow_coverage`,
`retrieval_summary`, `conflict_metadata`, and `evidence_role_summary`.
Gap-driven next actions come from `generate_gap_driven_next_actions()`; the
tool (`run_research_search`) falls back to `research_search_next_actions()`
only when the adapter produced none. Warnings stay explicit:
`subquery_cap_applied`, `freshness_unenforced`,
`diversity_cap: group … capped …`, `generic_context_untrusted`.

---

## Knowledge brief (`src/meta/knowledge_delta/`)

`knowledge_brief` is a separate typed planner. It does not add a
`ResearchWorkflow` variant and does not call `build_research_search_plan`.
It uses `MetadataSearchAdapter`, `RetrievalAttemptSet`, and
`FetchCandidateBuilder`. The topic string is one subquery. Further
subqueries may append a closed English hint list; coverage says those hints
are not a translation. A delta's date is labelled. `date_source: provider_index` comes from a provider's own index timestamp and always wins; `date_source: document_metadata` comes from an article-scoped declaration in the page the brief fetched (JSON-LD `datePublished`, `article:published_time`, `og:article:published_time`) and never from prose, snippets, URL slugs, relative strings, or `<time datetime>`. A provider must advertise `result_timestamps` to supply the first source; the second needs no provider capability, no JavaScript, and no browser. The shipped keyless defaults (`duckduckgo`, `brave`, `yahoo`) do not advertise that capability, so a default-only brief has only the declaration source, and most pages declare nothing, so `no_dated_sources` remains a legitimate default outcome. Provider capability is reported, not used to change routing. `knowledge_brief_cutoff_unverifiable_no_timestamp_providers` is emitted only when a live retrieval phase ran with a resolved cutoff and no timestamp-capable provider; an index-only read emits no such warning.

Cutoff resolution walks caller override, operator entry, then the bundled table (`bundled_cutoff_snapshot()`). The catalog is a static manifest at `src/meta/knowledge_delta/catalog.json`, and the table is projected from it at first use rather than written out per row, so a value is recorded once. Only a status that publishes a value enters the table (`verified`, `secondary_published`); a disposition does not. A caller override that declares `precision: unknown` resolves no date: `model_resolution` reports `status: "unknown"` with `cutoff_disposition: "caller_declared_unknown"`, keeps the caller's `reason` and `source`, and carries no `cutoff_date`, so the response never claims a resolution or renders a year for the declaration. A validator rejects an entry with a tier/label mismatch, an alias collision, a duplicate ID, or a date that contradicts its declared precision, and a test compares the table against the manifest and against the independently rendered documentation table. `model_resolution.catalog_as_of` reports the newest `verified_at` in the shipped table, so a stale catalog is visible without a schema change, and `make release-check` fails once it is older than 120 days. Unknown models stay `unknown`.

With `cutoff_policy: upper_bound` (the default) a model whose cutoff no source published resolves from the best recorded bound instead. The ladder prefers a vendor collection end, then a model release date; both are used as-is because each sits at or after the true cutoff, so each may support an `after_cutoff` claim. It then falls back to a measured horizon plus `MEASURED_MARGIN_DAYS`, a parent model's cutoff, and a family's first release, which are lower bounds: each can only label its claims `after_estimated_cutoff`. A derived cutoff reports `cutoff_basis: derived`, a `confidence`, and a `derivation` naming the policy, the policy version, the offset in days, and the fact it used, and it emits `knowledge_brief_cutoff_derived: ...`. Only a bound at or above the true cutoff may support `after_cutoff`; the comparison rule itself is unchanged. A recorded conflict never resolves. `cutoff_policy: published_only` resolves published values only and reproduces the pre-ladder response byte for byte.

Coverage accounts for selected live cards with `selected_cards`, `dated`, `undated`, `at_or_before_cutoff`, and `not_after_cutoff`; `dated + undated` equals `selected_cards`. The two cutoff counts are zero when no cutoff resolves. `at_or_before_cutoff` counts confirmed on-or-before comparisons, while `not_after_cutoff` also includes dated cards whose precision leaves the comparison indeterminate. `index_status` is one of `not_opened`, `disabled`, `open`, `degraded`, or `offline`: `disabled` means the request asked to read or retain while `[knowledge_delta.index].enabled` is false, and it is distinct from `offline`, which means the file exists in configuration but could not be opened. `empty_state_reason` is one of `no_cutoff_resolved`, `no_selected_sources`, `no_dated_sources`, `all_sources_at_or_before_cutoff`, `index_not_seeded`, `index_stale`, `index_disabled`, `no_matching_index_hits`, `retrieval_failed` when live retrieval has no successful provider and a cutoff resolved, `retrieval_deadline_exhausted` when the live deadline cut a zero-card retrieval before any delta candidate was produced, whether the attempt ledger or the aggregate deadline names the cut, or `deltas_emitted`; the two index-freshness reasons appear only for an `index` refresh, and a status probe failure degrades the index instead of failing the call. Every non-emitting reason is also a `knowledge_brief_<reason>: ...` warning. Empty-state selection is a fixed ladder: no resolved cutoff first (`no_cutoff_resolved`), then the ledger-deadline classification for a zero-card live run whose attempt ledger holds a cut or timed-out row and no completed-with-results row (`retrieval_deadline_exhausted`), then zero-provider live failure when the aggregate-deadline signal is not set (`retrieval_failed`), then aggregate-deadline exhaustion (`retrieval_deadline_exhausted`), and only then the date and index accounting that yields `deltas_emitted`, the index-refresh reasons, `no_selected_sources`, `no_dated_sources`, or `all_sources_at_or_before_cutoff`. A resolved cutoff never has `no_temporal_claim`; a caller override that declares no date resolves no cutoff, so that arm keeps `no_temporal_claim: true` and reports the caller's declaration instead of asking for `cutoff_override` again, and without any cutoff the reason is `no_cutoff_resolved`. Coverage lists the selected providers and the subset that advertises `result_timestamps`.

Comparison is at the coarser precision. A publication-only delta is labeled
publication. The brief performs bounded source fetches for selected candidates
through the existing fetch path; it does not parse HTML dates. `fetch` may
also appear in `next_actions` for follow-up inspection.

Omitted `refresh` is live and writes nothing. `retain` writes only fetched,
bounded excerpts and source spans from already selected deltas when the
response passes anonymous HTTP cacheability checks. Search-card snippets
alone are not retained. Private, `no-store`, profile-scoped, browser, and
otherwise non-cacheable responses are refused. `prefer_live` unions index hits
and labels them `index_only`.

The cacheability check reads the fetch layer's own `cache_status` vocabulary
(`miss`, `hit`, `revalidated`, `bypassed`, `not_cacheable`) and asks
`CacheStatus::is_storable()` whether the fetch layer may store that response.
Only `miss`, `hit`, and `revalidated` are storable; `bypassed` and
`not_cacheable` are not, and an unrecognised status is never indexable. The
rule lives with the vocabulary in `src/fetch/cache.rs`, so a new fetch status
is classified once rather than at every caller.

A retain publishes a top-level `retain` object: `requested` is true,
`retained` is the number of index records written, `skipped` is the number of
selected deltas not written, and `skipped_reasons` counts each reason —
`expanded_delta` (the delta came from topic expansion rather than a direct
selection), `provenance_not_live_checked` (the delta's provenance is not a live
check), `evidence_not_cacheable` (the fetch layer may not store the page), and
`document_date_source` (the date came from a page declaration, and the index
has no declaration-source field). A cacheable document-dated delta carries the
actual evidence cacheability and is skipped as `document_date_source`; an
un-cacheable one keeps `evidence_not_cacheable`. Retention planning runs over the
selected delta set before output budgeting, so a candidate omitted from the
returned `deltas` by `max_chars` or `max_items` is still written and counted
rather than disappearing from `retained + skipped` or producing a false
no-candidate warning. A retain that writes nothing also emits
`knowledge_brief_nothing_retained: ...`, naming the same reason, so a write
that stored nothing is never reported as a silent success. When a bounded source
fetch failed with no selected delta candidate, the warning carries the source id
and URL and the nothing-retained message identifies the fetch failure instead of
claiming no candidate was selected. The
`index_not_seeded` empty-state advice names only behaviour the call can have,
and it has one arm per reachable state. A caller that asked to retain is told
that an index refresh selects no live candidates, so this call retained nothing,
and that the seeding call's own warning names the reason anything was skipped.
A caller that never asked to retain is told that a live call with
`retain: true` is the seeding step and that the call reports what it retained
and what it skipped. No arm of it names a skip reason: an index refresh
performs no live retrieval, so its retain plan holds nothing to write and
nothing to skip, and the index holds no record of a retain that wrote nothing.
The skip reason rides on the retain call's own `knowledge_brief_nothing_retained`
warning; the seeding call itself carries it.
`index` does not search live. `related_topics` reads one source-backed
index step and does not open a new host. Expanded deltas carry
`edge_source_ids`. An edge without a stored span is not created. Every
delta explicitly carries `trust: external_untrusted`, including index hits
and responses with `sanitize_output = false`; disabling framing does not
change the trust classification.

The index never persists the caller's topic. Its legacy topic column stays
empty; primary subjects and expansion edges are derived from indexed public
titles and excerpts. Schema v1 is atomically scrubbed to v2, preserving
evidence rows while clearing caller-topic fields and rebuilding derived
subjects and edges. Every index connection enables SQLite core `secure_delete`;
schema setup and migration ensure FTS5 `secure-delete` before removing legacy
terms. Regression coverage checks the migrated database file for residual
caller-topic bytes. On Unix, partition directories are restricted to mode
0700 and database files to 0600. An explicitly configured database file
under a shared parent is refused. SQLite uses the `DELETE` rollback journal,
with a five-second busy timeout and one additional retry after `SQLITE_BUSY`
or `SQLITE_LOCKED`; the 100 ms retry delay is bounded, for a maximum of
10.1 seconds across both attempts for a busy operation. The rollback journal
is a transient sibling of the database, so it remains inside the owner-only
partition directory and SQLite removes it on commit or rollback; SQLite
recovers and removes a hot journal on the next open. No WAL sidecars are used.
`secure_delete` remains enabled, avoiding retained old page images in a WAL
file; WAL was rejected because its sidecar checkpoint and cleanup lifecycle
would add filesystem handling beyond SQLite's rollback-journal lifecycle. On
Windows, the index and transient journal inherit the ACL of the parent
directory, so configured paths should remain user-private.

---

**Back to:** [overview.md](overview.md)
