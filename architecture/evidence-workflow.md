# Evidence & Workflow Deep Dive

**Path:** `src/core/evidence_bundle.rs`, `src/core/evidence_role.rs`, `src/core/workflow_coverage.rs`, `src/core/conflict.rs`, `src/core/retrieval_status.rs`, `src/core/evidence_postprocess.rs`, `src/meta/evidence_bundle.rs`, `src/meta/workflow.rs`, `src/meta/fetch_ranking.rs`, `src/mcp/tools/evidence_bundle.rs`
**Purpose:** Evidence packaging, role taxonomy, workflow guidance, conflict detection, retrieval tracking, and suggested-fetch ranking.

---

## Non-Summarizing Portable Bundles

An `EvidenceBundle` (`src/core/evidence_bundle.rs`) is a
deterministic container for multi-agent handoff. It packages
already-selected evidence for reuse without repeating search and
fetch work. The bundle is not a conclusion: it never summarizes or
reinterprets untrusted content.

```
EvidenceBundle
  ├── bundle_id: String (FNV-1a, prefix "bundle_")
  ├── goal: Option<String>
  ├── created_at: String (RFC 3339)
  ├── sources: Vec<EvidenceBundleSource>
  ├── fetched_items: Vec<EvidenceBundleFetchedItem>
  ├── source_links: Vec<EvidenceBundleLink>
  ├── trust_summary: EvidenceTrustSummary
  ├── provider_summary: EvidenceProviderSummary
  ├── gaps: Vec<EvidenceGap>
  ├── warnings: Vec<SearchWarning>
  ├── structured_warnings: Vec<AgentWarning>
  ├── limits: EvidenceBundleLimits
  ├── research_claims: Option<Vec<ResearchClaim>>
  └── research_conflicts: Option<Vec<ResearchConflict>>
```

`EvidenceBundleSource` preserves source identity: deterministic
`source_id` (`src_<hash>`), `original_id`, `url`, `title`,
`source_kind`, `source_role`, `provider_id`, `rank`, `score`,
`rank_reasons`, `trust`, `trust_markers`, `quality`, `stable`, a
structured repo-fetch locator, full `metadata`, and
`evidence_role`. `EvidenceBundleFetchedItem` preserves fetch
identity: `fetch_id` (`fetch_<hash>`), `source_id`, `url`, `locator`,
`fetched`, `content_type`, `language`, `selected_span`,
`code_span_id`, `line_start`, `line_end`, bounded `text`,
`truncated`, `trust`, `trust_markers`, `warnings`.

Request caps (`EvidenceBundleRequest`): `max_sources` (default
`DEFAULT_MAX_SOURCES = 50`), `max_fetched_items` (default
`DEFAULT_MAX_FETCHED_ITEMS = 20`), `max_total_chars` (default
`DEFAULT_MAX_TOTAL_CHARS = 100_000`), clamped to server caps
`MAX_SOURCES_CAP = 200`, `MAX_FETCHED_ITEMS_CAP = 100`,
`MAX_TOTAL_CHARS_CAP = 500_000`. `include_unfetched_sources`
defaults to `true`. Fetch-item caps run before source linking:
`max_fetched_items` truncates first, every remaining item is clipped in
order against the shared `max_total_chars` budget (items after
exhaustion become empty and `truncated`), and `source_links` plus any
`include_unfetched_sources: false` retention are reconciled with the
retained fetch set so no link dangles. `EvidenceBundleLimits` records
the applied caps plus `sources_truncated`, `fetched_items_truncated`,
and `total_chars_exceeded`.

`EvidenceGapKind` (26 variants): `NoPrimarySourceFound`,
`ProviderDegraded`, `NativeRepoFilterNotEnforced`,
`SecurityApplicabilityUnknown`, `FetchFailed`, `SourceUnfetched`,
`AllResultsExternalUntrusted`, `LocalCheckoutDirty`,
`LocalRemoteMismatch`, `LocalGeneratedOrVendorOnly`,
`LocalUntrackedFile`, `LocalSourceUnfetched`,
`NativeAdvisoryUnavailable`, `SymbolHintNoNativeProvider`,
`IssueSearchNoNativeProvider`, `ReleaseSearchNoNativeProvider`,
`FreshnessNotEnforced`, `PackageResolutionFailed`,
`NoFixedVersionFound`, `NoCounterpointFound`, `NoBenchmarksFound`,
`MissingTests`, `MissingExamples`, `MissingManifest`,
`MissingChangelog`, `MissingSecurityPolicy`. Each `EvidenceGap`
carries `kind`, `message`, optional `source_id` / `provider_id`,
`affected_source_ids`, and optional `evidence_role`.

Source-to-fetch links (`EvidenceBundleLink`) use one of four
`EvidenceBundleLinkReason` values: `SourceIdMatch` (explicit caller
link, highest priority), `UrlMatch` (trailing-slash and case
normalized), `LocatorMatch` (host/owner/repo/path comparison), or
`Explicit`.

---

## 19-Role Taxonomy

`EvidenceRole` (`src/core/evidence_role.rs`) defaults to
`UnknownOrWeakContext`. The remaining 18 variants:
`PrimaryImplementation`, `InterfaceOrApiDefinition`, `UsageExample`,
`TestOrBehavioralSpecification`, `ConfigurationOrFeatureGate`,
`ManifestOrDependencyMetadata`, `OfficialDocumentation`,
`ArchitectureOrDesignDocument`, `ReleaseNoteOrChangelog`,
`MigrationGuidance`, `BenchmarkOrPerformanceEvidence`,
`IssueOrIncidentDiscussion`, `PullRequestOrDesignReview`,
`AuthoritativeSecurityAdvisory`, `VendorSecurityGuidance`,
`IndependentCorroboration`, `CounterpointOrConflictingEvidence`,
`CommunityDiscussion`. Serialization is `snake_case`
(`"primary_implementation"`); `label()` gives the display form.

Five deterministic converters map domain taxonomies onto the unified
role: `from_source_kind()` (`SourceKind`), `from_source_role()`
(`SourceRole`: `Implementation`/`Generated` collapse to
`PrimaryImplementation`; `Vendor`/`Unknown` collapse to
`UnknownOrWeakContext`), `from_research_source_class()`
(`ResearchSourceClass`: `Paper` maps to `IndependentCorroboration`,
`VendorBlog` to `VendorSecurityGuidance`),
`from_security_source_tier()` (`SecuritySourceTier`:
`PrimaryAdvisory`/`PackageRegistryAdvisory` collapse to
`AuthoritativeSecurityAdvisory`), and `from_research_source_type()`
(`ResearchSourceType`; only `Counterpoints` maps to
`CounterpointOrConflictingEvidence`).

`assign_evidence_role()` prefers the card's explicit
`metadata.evidence_role`, then code-evidence `source_role`, then
`source_kind`. `materialize_evidence_roles()` backfills every card;
`compute_evidence_role_summary()` counts roles (sorted by count, ties
by label, truncated to 30 entries) and derives a generic
coverage status from `PrimaryImplementation` /
`OfficialDocumentation` presence.

---

## Coverage Models per `WorkflowKind`

`WorkflowKind` (10 variants, `as_str()` snake-case, `parse()`
accepting short aliases like `"api"`, `"migration"`, `"security"`):
`ApiComprehension`, `RepositoryArchitecture`, `ErrorInvestigation`,
`VersionMigration`, `SecurityReview`, `DependencyEvaluation`,
`PerformanceInvestigation`, `ComparativeResearch`,
`PreChangeEvidence`, `PostChangeReview`. `to_model()` returns the
corresponding `WorkflowCoverageModel` (`workflow_id`, `title`,
`required`, `recommended`, `optional`).

| Model | Required | Recommended |
|-------|----------|-------------|
| `api_comprehension` | InterfaceOrApiDefinition, PrimaryImplementation | OfficialDocumentation, UsageExample, TestOrBehavioralSpecification |
| `repo_architecture` | PrimaryImplementation, ArchitectureOrDesignDocument | OfficialDocumentation, ConfigurationOrFeatureGate, ManifestOrDependencyMetadata |
| `error_investigation` | IssueOrIncidentDiscussion, PrimaryImplementation | OfficialDocumentation, TestOrBehavioralSpecification |
| `version_migration` | ReleaseNoteOrChangelog, MigrationGuidance | OfficialDocumentation, IssueOrIncidentDiscussion |
| `security_review` | AuthoritativeSecurityAdvisory, VendorSecurityGuidance | PrimaryImplementation, ConfigurationOrFeatureGate, ManifestOrDependencyMetadata |
| `dependency_evaluation` | ManifestOrDependencyMetadata | OfficialDocumentation, ReleaseNoteOrChangelog, AuthoritativeSecurityAdvisory |
| `performance_investigation` | BenchmarkOrPerformanceEvidence | PrimaryImplementation, OfficialDocumentation, IndependentCorroboration |
| `comparative_research` | OfficialDocumentation, PrimaryImplementation | BenchmarkOrPerformanceEvidence, IndependentCorroboration, CounterpointOrConflictingEvidence |
| `pre_change_evidence` | PrimaryImplementation, TestOrBehavioralSpecification | OfficialDocumentation, ConfigurationOrFeatureGate |
| `post_change_review` | TestOrBehavioralSpecification | PrimaryImplementation, OfficialDocumentation, ConfigurationOrFeatureGate |

`CoverageStatus`: `Sufficient` (required + recommended found),
`UsableWithGaps` (required found, recommended missing),
`Insufficient` (required missing), `IndeterminateDueToFailures`
(required role hit a capability/policy skip or an indeterminate
retrieval). `RetrievalFailureKind` (9 variants) distinguishes
`NoMatchingEvidenceFound`, `ProviderCapabilityUnavailable`,
`ProviderSkippedByPolicy`, `ProviderFailed`,
`DeadlinePreventedCompletion`, `ResultTruncatedByCap`,
`EvidenceRoleNotRequested`, `EvidenceRoleRequestedButNotFound`, and
`EvidenceRoleIndeterminateBecauseRetrievalFailed`.
`compute_coverage()` evaluates a model against found roles and
failures; `generate_gap_driven_next_actions()` turns missing roles
into `AgentNextAction` hints via `role_to_next_tool()`.

Model selection carries its precedence layer in
`ResolutionSource`: `ExplicitWorkflow`, `Profile`, `Mode`,
`Domain`, `Default`. `resolve_workflow_model_with_context()` takes a
`WorkflowResolutionContext` (tool, explicit workflow, profile,
research domain, exact-error flag); the legacy
`resolve_workflow_model()` maps `repo_search` (exact-error forces
error investigation; `security`/`research` profiles select their
models), `research_search` (by research domain), `security_search`
(always security review), and `web_search` (no model).

---

## Conflict Detection Scoped to Canonical Entities

`ConflictClass` (8 variants): `DifferingVersionRanges`,
`ConflictingReleaseDates`, `MutuallyExclusiveStatusFields`,
`DivergentBenchmarkNumbers`, `DocumentationImplementationMismatch`,
`MutableVsCommitPinnedContent`, `DifferentProviderMetadata`,
`Unknown` (default). `ConflictSeverity`: `Critical`, `High`,
`Medium`, `Low`, `Informational` (default). `ConflictResolution`:
`PreferCommitPinned`, `PreferAuthoritativeSource`, `PreferNewerDate`,
`PreferHigherVersion`, `ManualReviewRequired`, `NoRecommendation`
(default). Each `EvidenceConflict` carries a deterministic
`conflict_<hash>` id, `source_ids`, `conflict_class`,
`compared_fields`, `values`, `directly_comparable`, `severity`,
`resolution`, and `message`.

Comparison is entity-scoped so unrelated sources never conflict.
`ConflictEntityType`: `Vulnerability`, `Package`, `Benchmark`,
`Repository`, `Documentation`. `ConflictEntityKey` is
(entity_type, `canonical_id`, `field`); `extract_entity_key()`
derives it from card metadata — vulnerability cards via the first
CVE, GHSA, or OSV id; repository cards via `code.repo`. Cards without
an identifiable entity return `None` and are skipped.
`detect_entity_scoped_conflicts()` groups cards by (entity type,
canonical id), requires at least two cards with `stable_id`s per
group, and only emits conflicts for directly comparable values.
`detect_mutable_vs_pinned()` fires when one repo key has both mutable
branch and commit-pinned (`commit_sha`) sources. `postprocess()`
combines both paths through `detect_structured_conflicts()`, capped
at `MAX_CONFLICTS = 20`.

---

## Retrieval Ledger

`RetrievalAttempt` records one terminal provider operation:
`provider_id`, `subquery_id`, `operation_id` (a
`RetrievalOperationIdentity::stable_id()` — never raw query text),
`intended_roles`, `outcome`, `result_count`, `error_class`,
`deadline_interrupted`, `truncated`, `truncation_evidence`,
`query_fingerprint` (`fp_<hash>`, non-recoverable), `duration_ms`.

`RetrievalAttemptOutcome` (10 variants): `SuccessWithResults`,
`SuccessZeroResults`, `Failed`, `TimedOut`, `RateLimited`,
`SkippedByPolicy`, `SkippedCapabilityUnavailable`, `NotApplicable`,
`InterruptedByDeadline`, `TruncatedAfterPartialSuccess`.
`TruncationEvidence`: `None` (default), `LimitReachedUnknown`,
`ConfirmedByEggsearch`, `ConfirmedByProvider`;
`effective_truncation_evidence()` infers confirmation from the
`truncated` flag or partial-success outcome.
`RetrievalOperationIdentity`: `SearchSubquery`,
`AdvisoryLookupById`, `AdvisoryQueryByPackage`, `KevLookup`, rendered
as `search:{id}`, `advisory-id:{fp}`,
`advisory-package:{eco}:{fp}:{fp|none}`, `kev:{fp}`.

Uniqueness invariant: at most one terminal attempt per
(`provider_id`, operation identity, evidence role) tuple.
`validate_attempt_ledger()` enforces it plus cross-field invariants
(`AttemptLedgerViolation`, 9 variants:
`DuplicateProviderOperationRole`, `EmptyProviderId`,
`DuplicateRoleInAttempt`, `ResultCountWithFailure`,
`ZeroResultWithCount`, `SuccessWithZeroResults`,
`DeadlineWithoutFlag`, `TruncationWithoutSuccess`,
`CapabilitySkipWithEmptyRoles`); `debug_validate_attempt_ledger()`
panics on violation in debug/test builds and is a no-op in release.
`map_provider_to_intended_roles()` derives intended roles from the
subquery label (`advisory`, `vendor`, `source`, `issues`,
`releases`, `docs`, `benchmarks`, `research`, `error_*`, …) with a
provider-id fallback.

The authoritative coarse state is `RetrievalDimensionState` (8
states): `Satisfied`, `CompletedNoMatch`, `Failed`,
`SkippedByPolicy`, `CapabilityUnavailable`, `Interrupted`, `Partial`,
`NotApplicable`. `attempt_outcome_to_dimension_state()` maps outcomes
to states; confirmed truncation takes precedence and maps to
`Partial`, while `LimitReachedUnknown` stays `Satisfied`.
`EvidenceAbsenceKind` (10 variants) carries the legacy absence
context alongside each dimension. State-aware helpers:
`summarize_retrieval()` (dimension-level), `summarize_retrieval_with_attempts()`
(authoritative path: job counts from attempts, dimension counts from
role-expanded dimensions), `is_absence_only()`,
`is_failure_only()`, `has_indeterminate()`, `absent_roles()`,
`failed_providers()`, `classify_absence()`,
`attempts_to_failures()` / `to_retrieval_failures()` (attempts to
`RetrievalFailure` records for coverage input).

Count invariants: `attempted_job_count == completed + failed +
policy_skipped + capability_skipped`; `attempted_dimension_count ==
dimensions.len() >= attempted_job_count`. `not_applicable` is counted
at both levels (`not_applicable_count` for dimensions,
`not_applicable_job_count` for attempts) and folds into completed
counts, never failure counts.

---

## Suggested-Fetch Ranking

`FetchCandidate` (internal, converted to public suggested-fetch types
by the caller) carries `url`, a structured repo-fetch flag,
`group`, kinds (`expected_kind`, `source_kind`, `source_role`,
`evidence_confidence`), stability flags (`is_pinned_permalink`,
`is_raw_url`, `is_browser_url`, `stable`, `domain`), `score`,
`reasons`, `information_gain`, `original_order`, and
`source_card_stable_id` linking back to the originating card.

`FetchCandidateBuilder` is shared by repo, research, and security
paths: `new(url)` for synthetic candidates (derives domain and
stability flags from the URL), `from_card(card, url)` for
card-derived candidates (derives role, confidence, and card linkage).
Callers set `group`, kinds, order, and structured locators
explicitly; `build()` applies ranking defaults (score 0, stable
false). `score_candidate()` layers provenance scoring, confidence
scoring, a mode pass (`FetchRankMode::Normal`, `ExactError`,
`PackageMigration`, `Security`, `Research`), and query-context
scoring. `rank_and_select()` scores all candidates, stable-sorts by
descending score (original order breaks ties deterministically),
applies diversity caps (`DiversityConfig` default: `max_per_domain =
2`, `max_per_group = 2`, `total_cap = 8`), and assigns
`information_gain` (1.0 first-seen domain+group, 0.7 near-duplicate,
0.4 otherwise). Domains are parsed and normalized (lowercase host;
default ports dropped, non-default ports kept) before diversity
matching. Repo suggested fetches keep scored candidates first and
assign complementary inferred suggestions the next 1-based priorities
so priority-capped projections retain scored suggestions.

Shared execution substrate (`src/meta/workflow.rs`) keeps domain
policy typed while mechanics stay common: `PlannedLane` (label,
query, priority, `intended_roles`, repo scope, excerpt demand),
`RetrievalAttemptSet` (deterministic ledger wrapper),
`NormalizedLaneResults` (insertion-ordered cards; RRF dedup stays in
the aggregation path), `EvidenceGroup`, `CoverageSummary`,
`FetchCandidateSet`, and `WorkflowExecution` (one call's ledger plus
cards). Domain planners, grouping, and builders stay typed per
workflow and are never flattened into one generic path.

`knowledge_brief` reuses those mechanics without joining the research
workflow enum. Its deltas are candidate evidence, not verified facts. A delta requires a resolved cutoff and a date from one of two labelled sources.
`date_source: provider_index` is a provider's own index timestamp and always
wins when present. `date_source: document_metadata` is a publication date the
freshly fetched page declares about itself, read only from JSON-LD
`datePublished` and the `article:published_time` / `og:article:published_time`
meta values; prose, URL slugs, relative strings, and `<time datetime>` are
refused, and two disagreeing declarations keep the delta `conflicted` with an
`indeterminate` relationship instead of picking one. Document-dated evidence is
never written to the index, because the index holds no field for its source, so
`retain` warns rather than laundering a page claim into a provider timestamp. The default keyless
web providers do not advertise `result_timestamps`, so an operator may need a
selected timestamp-capable provider for a dated result. Coverage reports the
selected-card date counts (`selected_cards`, `dated`, `undated`,
`at_or_before_cutoff`, `not_after_cutoff`), a `document_dates` block accounting
the declaration pass (sampled, declared, used, conflicted, rejected,
not-after-cutoff, and the per-field counts), selected providers, providers
advertising result timestamps, an `index_status` (`not_opened`,
`disabled`, `open`, `degraded`, or `offline`), and one `empty_state_reason`:
`no_cutoff_resolved`, `retrieval_failed`, `retrieval_deadline_exhausted`,
`no_selected_sources`, `no_dated_sources`, `all_sources_at_or_before_cutoff`,
`no_matching_index_hits`, `index_not_seeded`, `index_stale`, `index_disabled`,
or `deltas_emitted`. `no_selected_sources` means live retrieval completed with at least one
successful provider but selected no card, so no live card was date-compared. Retained index hits read
under `prefer_live` are classified separately and may be rejected as at or before the cutoff, so this
reason does not claim that no index comparison happened. `no_dated_sources`
requires at least one selected card and none with a parseable provider timestamp;
`all_sources_at_or_before_cutoff` requires at least one dated selected card.
`index_disabled`, `index_not_seeded`, `index_stale`, and `no_matching_index_hits` are reachable only under `refresh == Index`: the first means the local index is disabled, the second that the partition holds no retained documents, the third that every retained document is past `retention_days`, and the fourth that an open, readable index holds no matching post-cutoff delta. Each non-emitting reason is also returned as a
`knowledge_brief_<reason>: ...` warning. `no_temporal_claim` is true when no cutoff was
resolved and false when one was resolved; false does not mean the response makes or supports
a temporal claim. `not_evidence_of_absence` appears at the top level and in `coverage` when no
live provider succeeds or retrieval reaches `retrieval_deadline_exhausted`, warning that an
empty delta set in those cases does not establish that no developments occurred.

When live search and an evidence fetcher are available and the budget can accommodate a reserve, `knowledge_brief` holds time for the dated-evidence fetch and uses the remainder for retrieval. The retrieval share is divided across the remaining planned subquery waves — one wave is one subquery's parallel provider fan-out — so each fan-out receives `clamp(remaining / waves_left, 250 ms, 5,000 ms)`, and one provider attempt cannot consume the whole retrieval budget. Deadline warnings report the split, or that the full budget remained with retrieval when no reserve applies. If the live deadline expires before a delta candidate is produced, `empty_state_reason` is `retrieval_deadline_exhausted`, distinct from `retrieval_failed` when no provider returns a result. The brief has two deadline signals: the loop-level aggregate-deadline flag, which says the budget expired before any provider answered, and the per-attempt ledger rows, which say which provider the budget cut. The per-attempt ledger is authoritative for a provider attempt; the aggregate flag is authoritative only for the retrieval as a whole. The brief reads the fan-out's own attempt ledger, so it can name the providers the retrieval deadline cut: an attempt the deadline cut is recorded as `interrupted_by_deadline` with `error_class: timeout`, while a provider that raises its own timeout stays `timed_out` and a rate limit, a blocked page, or a parse failure keeps its own outcome. With zero selected cards, at least one `interrupted_by_deadline` or `timed_out` ledger row, and no attempt completed with results, the reason is `retrieval_deadline_exhausted`, even if other attempts completed with zero results or failed. A completed-with-results attempt prevents that ledger classification. Its warning says that attempts timed out or were interrupted; it claims aggregate exhaustion only when the aggregate deadline signal is set. A run with at least one selected card and none dated still reports `no_dated_sources`.

Model lookup checks an exact catalog ID or recorded alias first, then tries normalized forms in order: case folding, `.`/`-` separator variants, leading `~` removal, trailing `:free` removal, and provider-prefix removal before the first `/`. A normalized form resolves through its case-folded key only when that key names exactly one catalog row. Two lookup surfaces share the rule — the catalog entry surface and the bundled cutoff table — and both take an exact key first, so a row reachable through one is reachable through the other and a key refused by one is refused by the other. A key that names two or more rows is ambiguous: it resolves to neither, the response reports `model_resolution.status: "unknown"` with the colliding spellings as `model_resolution.candidates`, and no row's status is adopted, so an ambiguous key cannot rescue a conflicted row or shadow a published one. Under `published_only`, a known non-conflicted row without a published cutoff reports `status` and `cutoff_disposition` as `no_published_cutoff` and identifies `policy: "published_only"`; an unlisted id remains `unknown` without a disposition. The normalization details are in [knowledge-delta-cutoffs.md](../docs/knowledge-delta-cutoffs.md).

Index hits stay external-untrusted. An expanded delta is admissible only
when an already indexed document supplies the source id and span.

---

## `build_evidence_bundle`: Sync, Local-Only, Identity-Preserving

`run_build_evidence_bundle` (`src/mcp/tools/evidence_bundle.rs`)
validates caps (rejects `max_sources > 200`, `max_fetched_items >
100`, `max_total_chars > 500_000`), requires at least one source or
fetch input, and calls the pure sync builder
`meta::evidence_bundle::build_evidence_bundle()` — no I/O, no
provider dispatch, no summarization. The 11-phase pipeline:
convert inputs with deterministic ids, dedupe sources by URL (richer
metadata wins), apply the source cap, convert fetches, link
(`SourceIdMatch` → `UrlMatch` → `LocatorMatch`), optionally drop
unfetched sources, apply fetch caps and the char budget, compute
trust/provider summaries and deterministic gaps, and derive
`compute_bundle_id(goal, source_ids, fetch_ids)`.

Identity is preserved end to end: `src/core/identity.rs` FNV-1a ids
supply `compute_source_id` (provider + url + title + kind) and
`compute_fetch_id` (url/locator + line range + text prefix), and
`compute_bundle_id` (goal + source ids + fetch ids) lives alongside
the bundle type in `src/core/evidence_bundle.rs`. The tool accepts
`response_detail` but projection is a passthrough for
`build_evidence_bundle`: canonical content is identical in all modes.

---

**Back to:** [overview.md](overview.md)
