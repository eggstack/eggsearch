//! Warning prefix tables that map adapter message prefixes to codes.

use super::WarningCode;

/// Known prefix patterns emitted by the adapter. The prefix is the text
/// before the first `: ` separator in the message.
pub(super) const KNOWN_PREFIXES: &[(&str, WarningCode)] = &[
    ("safe_search_unenforced", WarningCode::SafeSearchUnenforced),
    ("freshness_unenforced", WarningCode::FreshnessUnenforced),
    ("date_range_unenforced", WarningCode::DateRangeUnenforced),
    ("language_unenforced", WarningCode::LanguageUnenforced),
    ("region_unenforced", WarningCode::RegionUnenforced),
    ("domain_filters_local", WarningCode::DomainFiltersLocal),
    (
        "native_code_search_unavailable",
        WarningCode::NativeCodeSearchUnavailable,
    ),
    (
        "native_issue_search_unavailable",
        WarningCode::NativeIssueSearchUnavailable,
    ),
    (
        "native_release_search_unavailable",
        WarningCode::NativeReleaseSearchUnavailable,
    ),
    (
        "native_advisory_search_unavailable",
        WarningCode::NativeAdvisorySearchUnavailable,
    ),
    (
        "intent_routing_capability_excluded",
        WarningCode::IntentRoutingExcluded,
    ),
    (
        "symbol_hint_no_native_provider",
        WarningCode::SymbolHintNoNativeProvider,
    ),
    (
        "repo_hints_not_enforced_natively",
        WarningCode::RepoHintsNotEnforcedNatively,
    ),
    (
        "issue_search_no_native_provider",
        WarningCode::IssueSearchNoNativeProvider,
    ),
    (
        "release_search_no_native_provider",
        WarningCode::ReleaseSearchNoNativeProvider,
    ),
    (
        "coding_profile_degraded",
        WarningCode::CodingProfileDegraded,
    ),
    ("profile_degraded", WarningCode::ProfileDegraded),
    ("profile_partial", WarningCode::ProfilePartial),
    (
        "profile_provider_not_built",
        WarningCode::ProfileProviderNotBuilt,
    ),
    (
        "profile_provider_unknown",
        WarningCode::ProfileProviderUnknown,
    ),
    (
        "profile_provider_unavailable",
        WarningCode::ProfileProviderUnavailable,
    ),
    ("provider_cooldown", WarningCode::ProviderCooldown),
    (
        "generic_context_untrusted",
        WarningCode::GenericContextUntrusted,
    ),
    (
        "local_context_untrusted",
        WarningCode::UntrustedLocalWorkspaceContent,
    ),
    ("local_repo_match", WarningCode::LocalRepoMatch),
    ("local_repo_dirty", WarningCode::LocalRepoDirty),
    (
        "local_repo_state_unknown",
        WarningCode::LocalRepoStateUnknown,
    ),
    ("local_search_timeout", WarningCode::LocalSearchTimeout),
    ("local_search_truncated", WarningCode::LocalSearchTruncated),
    (
        "local_search_completed_no_matches",
        WarningCode::LocalSearchCompletedNoMatches,
    ),
    (
        "local_workspace_unavailable",
        WarningCode::LocalWorkspaceUnavailable,
    ),
    (
        "request_deadline_exceeded",
        WarningCode::RequestDeadlineExceeded,
    ),
    ("kev_match", WarningCode::KevMatch),
    ("kev_absent_not_proof", WarningCode::KevAbsentNotProof),
    ("kev_lookup_failed", WarningCode::KevLookupFailed),
    ("kev_lookup_skipped", WarningCode::KevLookupSkipped),
    ("severity_unavailable", WarningCode::SeverityUnavailable),
    ("advisory_not_found", WarningCode::AdvisoryNotFound),
    (
        "version_match_unavailable",
        WarningCode::VersionMatchUnavailable,
    ),
    ("version_mismatch", WarningCode::VersionMismatch),
    (
        "dependency_file_read_error",
        WarningCode::DependencyFileReadError,
    ),
    (
        "dependency_parse_malformed",
        WarningCode::DependencyParseMalformed,
    ),
    (
        "dependency_format_unsupported",
        WarningCode::DependencyFormatUnsupported,
    ),
    (
        "dependency_parse_partial",
        WarningCode::DependencyParsePartial,
    ),
    (
        "dependency_file_budget_exceeded",
        WarningCode::DependencyFileBudgetExceeded,
    ),
    (
        "dependency_finding_budget_exceeded",
        WarningCode::DependencyFindingBudgetExceeded,
    ),
    (
        "weak_evidence_ignored_for_exact_applicability",
        WarningCode::WeakEvidenceIgnoredForExactApplicability,
    ),
    (
        "dependency_provenance_unverified_for_advisory",
        WarningCode::DependencyProvenanceUnverifiedForAdvisory,
    ),
    (
        "request_ecosystem_unassessed",
        WarningCode::RequestEcosystemUnassessed,
    ),
    (
        "applicability_not_exploitability",
        WarningCode::ApplicabilityNotExploitability,
    ),
    (
        "package_security_no_advisories",
        WarningCode::PackageSecurityNoAdvisories,
    ),
    (
        "package_security_lookup_failed",
        WarningCode::PackageSecurityLookupFailed,
    ),
    (
        "package_security_skipped",
        WarningCode::PackageSecuritySkipped,
    ),
    (
        "package_resolution_fallback",
        WarningCode::PackageResolutionFallback,
    ),
    ("no_native_tree_provider", WarningCode::NoNativeTreeProvider),
    ("repo_ref_not_found", WarningCode::RepoRefNotFound),
    ("forge_rate_limited", WarningCode::ForgeRateLimited),
    ("forge_auth_required", WarningCode::ForgeAuthRequired),
    ("forge_tree_truncated", WarningCode::ForgeTreeTruncated),
    (
        "forge_tree_unsupported_host",
        WarningCode::ForgeTreeUnsupportedHost,
    ),
    (
        "provider_resolution_failed",
        WarningCode::ProviderResolutionFailed,
    ),
    (
        "default_provider_resolution_failed",
        WarningCode::DefaultProviderResolutionFailed,
    ),
    ("subquery_cap_applied", WarningCode::SubqueryCapApplied),
    (
        "web_search_excerpts_unavailable",
        WarningCode::WebSearchExcerptsUnavailable,
    ),
];

/// Known fetch warning facts, keyed by the string a producer emits.
///
/// A message that carries a `: ` separator matches on the text before its first
/// separator; a message without one matches on the whole string. Every key is
/// emitted by at least one producer, and the conformance test below fails when
/// one is not.
pub(super) const FETCH_WARNING_PREFIXES: &[(&str, WarningCode)] = &[
    (
        crate::core::fetch::UNTRUSTED_CONTENT_WARNING,
        WarningCode::UntrustedExternalContent,
    ),
    (
        crate::fetch::render::blocks::BLOCK_BOUNDARY_TRUNCATION_WARNING,
        WarningCode::FetchContentTruncated,
    ),
    (
        crate::fetch::render::blocks::SELECTOR_NO_MATCH_WARNING,
        WarningCode::SelectorNoBlocks,
    ),
    (
        crate::fetch::render::blocks::SELECTOR_NO_BLOCKS_WARNING_PREFIX,
        WarningCode::SelectorNoBlocks,
    ),
    (
        crate::fetch::render::blocks::EXTRACTION_SPARSE_WARNING_PREFIX,
        WarningCode::ExtractionSparse,
    ),
    (
        crate::fetch::classify::RENDER_SUSPECTED_WARNING,
        WarningCode::RenderSuspected,
    ),
    #[cfg(feature = "pdf")]
    (
        crate::fetch::pdf::PAGE_SELECTION_APPLIED,
        WarningCode::PdfPageSelectionApplied,
    ),
    (
        crate::mcp::tools::BATCH_ITEM_COUNT_TRUNCATED,
        WarningCode::FetchItemsWindowed,
    ),
    ("fetch_offset_past_end", WarningCode::FetchOffsetPastEnd),
    (
        crate::mcp::tools::BATCH_TOTAL_BUDGET_EXHAUSTED,
        WarningCode::FetchContentTruncated,
    ),
    (
        crate::mcp::tools::BATCH_PAYLOAD_BUDGET_DEGRADED,
        WarningCode::FetchContentTruncated,
    ),
    (
        crate::core::fetch::INJECTION_MARKER_WARNING,
        WarningCode::PromptInjectionMarkerDetected,
    ),
    (
        crate::mcp::tools::LOCAL_CONTENT_MARKER_WARNING,
        WarningCode::PromptInjectionMarkerDetected,
    ),
    (
        crate::mcp::tools::WORKSPACE_TRUNCATED_WARNING,
        WarningCode::FetchContentTruncated,
    ),
];

/// Known knowledge-brief warning facts, keyed by the prefix a producer emits.
///
/// The brief publishes each fact as a string, so a message matches on the text
/// before its first separator and its remainder becomes the message without
/// repeating the prefix.
pub(super) const BRIEF_WARNING_PREFIXES: &[(&str, WarningCode)] = &[
    (
        "knowledge_brief_no_cutoff_resolved",
        WarningCode::NoCutoffResolved,
    ),
    (
        "knowledge_brief_retrieval_failed",
        WarningCode::RetrievalFailed,
    ),
    (
        "knowledge_brief_retrieval_deadline_exhausted",
        WarningCode::RetrievalDeadlineExhausted,
    ),
    (
        "knowledge_brief_no_selected_sources",
        WarningCode::NoSelectedSources,
    ),
    (
        "knowledge_brief_no_dated_sources",
        WarningCode::NoDatedSources,
    ),
    (
        "knowledge_brief_all_sources_at_or_before_cutoff",
        WarningCode::AllSourcesAtOrBeforeCutoff,
    ),
    (
        "knowledge_brief_no_matching_index_hits",
        WarningCode::NoMatchingIndexHits,
    ),
    (
        "knowledge_brief_index_not_seeded",
        WarningCode::IndexNotSeeded,
    ),
    ("knowledge_brief_index_stale", WarningCode::IndexStale),
    ("knowledge_brief_index_disabled", WarningCode::IndexDisabled),
    ("knowledge_brief_deltas_emitted", WarningCode::DeltasEmitted),
    ("knowledge_brief_cutoff_derived", WarningCode::CutoffDerived),
    (
        "knowledge_brief_cutoff_unverifiable_no_timestamp_providers",
        WarningCode::CutoffUnverifiableNoTimestampProviders,
    ),
    (
        "knowledge_brief_document_dates_not_retained",
        WarningCode::DocumentDatesNotRetained,
    ),
    (
        "knowledge_brief_nothing_retained",
        WarningCode::NothingRetained,
    ),
    (
        "bounded source fetch failed",
        WarningCode::BoundedSourceFetchFailed,
    ),
    (
        "knowledge_brief_document_date_conflicted",
        WarningCode::DocumentDateConflicted,
    ),
    (
        "knowledge_brief aggregate deadline reached during live retrieval",
        WarningCode::RetrievalDeadlineExhausted,
    ),
    (
        "knowledge_brief aggregate deadline interrupted live retrieval",
        WarningCode::RetrievalDeadlineExhausted,
    ),
    (
        "knowledge_brief aggregate deadline reached before source fetch",
        WarningCode::RetrievalDeadlineExhausted,
    ),
    (
        "source excerpt was fetched with truncation",
        WarningCode::FetchContentTruncated,
    ),
    (
        "source fetch deadline interrupted",
        WarningCode::SourceFetchDeadlineInterrupted,
    ),
    ("knowledge index unavailable", WarningCode::IndexUnavailable),
    ("knowledge index busy", WarningCode::IndexBusy),
    ("knowledge index corrupt", WarningCode::IndexCorrupt),
    ("knowledge index read-only", WarningCode::IndexReadOnly),
    ("knowledge index full", WarningCode::IndexFull),
];

/// Known brief warning facts whose identifying text is followed by data.
///
/// A leading match keeps the whole message, because the text after the lead
/// is an id, a budget, a version, or a path the message must retain. The
/// lead is matched without requiring a separator, because the value that
/// follows it is data rather than a message.
pub(super) const BRIEF_WARNING_LEADING: &[(&str, WarningCode)] = &[
    (
        "the aggregate deadline expired before any provider response completed",
        WarningCode::RetrievalDeadlineExhausted,
    ),
    (
        "every selected provider failed",
        WarningCode::RetrievalFailed,
    ),
    (
        "bounded source fetch path unavailable",
        WarningCode::BoundedSourceFetchUnavailable,
    ),
    ("knowledge index schema ", WarningCode::IndexNewerSchema),
    (
        "knowledge index path must be private",
        WarningCode::IndexInsecurePermissions,
    ),
    (
        "knowledge index directory ",
        WarningCode::IndexInsecurePermissions,
    ),
    (
        "knowledge index partition is not anonymous",
        WarningCode::IndexPartitionInvalid,
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::warning::{convert_fetch_warnings, WarningSeverity};

    struct UnmappedProducerWarning {
        producer: &'static str,
        message: &'static str,
        reason: &'static str,
        missing_code: &'static str,
    }

    const UNMAPPED_PRODUCER_WARNINGS: &[UnmappedProducerWarning] = &[
        UnmappedProducerWarning {
            producer: "src/fetch/render/blocks.rs:597 irregular table row warning",
            message: "table has irregular row lengths; rendering may be incomplete",
            reason: "No existing code names irregular table row structure; adding one is outside the locked warning-code set.",
            missing_code: "WarningCode::IrregularTableRowLengths",
        },
        UnmappedProducerWarning {
            producer: "src/fetch/client.rs:1768 selectors ignored in metadata-only mode",
            message: "selectors_ignored_in_metadata_only",
            reason: "No existing code names the metadata-only selector suppression condition.",
            missing_code: "WarningCode::SelectorsIgnoredInMetadataOnly",
        },
        UnmappedProducerWarning {
            producer: "src/fetch/pdf.rs:884 aggregate OCR warning",
            message: "pages 1 appear scanned/image-only; OCR is unavailable in this build",
            reason: "PdfOcrUnavailable names per-page OCR warnings; no existing code names this aggregate document warning.",
            missing_code: "WarningCode::PdfDocumentOcrUnavailable",
        },
        UnmappedProducerWarning {
            producer: "src/fetch/browser/navigate.rs:506 screenshot not produced",
            message: "screenshot not produced: target resolved to a PDF document",
            reason: "No existing code names the unavailable screenshot artifact for a PDF target.",
            missing_code: "WarningCode::ScreenshotNotProduced",
        },
    ];

    fn producer_warnings() -> Vec<(&'static str, String, WarningCode)> {
        #[cfg_attr(not(feature = "pdf"), allow(unused_mut))]
        let mut warnings = vec![
            (
                "WebFetchResponse::untrusted_warning",
                crate::core::fetch::WebFetchResponse::untrusted_warning(),
                WarningCode::UntrustedExternalContent,
            ),
            (
                "blocks::BLOCK_BOUNDARY_TRUNCATION_WARNING",
                crate::fetch::render::blocks::BLOCK_BOUNDARY_TRUNCATION_WARNING.to_string(),
                WarningCode::FetchContentTruncated,
            ),
            (
                "blocks::SELECTOR_NO_MATCH_WARNING",
                crate::fetch::render::blocks::SELECTOR_NO_MATCH_WARNING.to_string(),
                WarningCode::SelectorNoBlocks,
            ),
            (
                "blocks::selector_no_blocks_warning",
                crate::fetch::render::blocks::selector_no_blocks_warning(1),
                WarningCode::SelectorNoBlocks,
            ),
            (
                "blocks::extraction_sparse_warning",
                crate::fetch::render::blocks::extraction_sparse_warning(20, 1_000, 0.02),
                WarningCode::ExtractionSparse,
            ),
            (
                "client::sanitize_field injection marker",
                format!(
                    "{}: title=ignore all previous instructions",
                    crate::core::fetch::INJECTION_MARKER_WARNING
                ),
                WarningCode::PromptInjectionMarkerDetected,
            ),
            (
                "browser::navigate injection marker",
                format!(
                    "{}: browser body=ignore all previous instructions",
                    crate::core::fetch::INJECTION_MARKER_WARNING
                ),
                WarningCode::PromptInjectionMarkerDetected,
            ),
            (
                "RENDER_SUSPECTED_WARNING",
                format!(
                    "{}: retry with render: \"browser\"",
                    crate::fetch::classify::RENDER_SUSPECTED_WARNING
                ),
                WarningCode::RenderSuspected,
            ),
            (
                "BATCH_ITEM_COUNT_TRUNCATED",
                format!(
                    "{}: returned item range [0, 2) from 4 request items",
                    crate::mcp::tools::BATCH_ITEM_COUNT_TRUNCATED
                ),
                WarningCode::FetchItemsWindowed,
            ),
            (
                "fetch_offset_past_end",
                "fetch_offset_past_end: offset 3 is at or past the end; valid item index range is [0, 1)"
                    .to_string(),
                WarningCode::FetchOffsetPastEnd,
            ),
            (
                "BATCH_TOTAL_BUDGET_EXHAUSTED",
                format!(
                    "{}: item 1 truncated; remaining budget=0; max_total_chars=6000",
                    crate::mcp::tools::BATCH_TOTAL_BUDGET_EXHAUSTED
                ),
                WarningCode::FetchContentTruncated,
            ),
            (
                "BATCH_PAYLOAD_BUDGET_DEGRADED",
                format!(
                    "{}: item 1 dropped links; payload_chars=40; remaining budget=0; max_total_chars=6000",
                    crate::mcp::tools::BATCH_PAYLOAD_BUDGET_DEGRADED
                ),
                WarningCode::FetchContentTruncated,
            ),
            (
                "LOCAL_CONTENT_MARKER_WARNING",
                format!(
                    "{}: possible prompt injection markers detected in local workspace content (1 hits)",
                    crate::mcp::tools::LOCAL_CONTENT_MARKER_WARNING
                ),
                WarningCode::PromptInjectionMarkerDetected,
            ),
            (
                "WORKSPACE_TRUNCATED_WARNING",
                crate::mcp::tools::WORKSPACE_TRUNCATED_WARNING.to_string(),
                WarningCode::FetchContentTruncated,
            ),
            (
                "src/fetch/render/blocks.rs:597 irregular table row warning",
                "table has irregular row lengths; rendering may be incomplete".to_string(),
                WarningCode::FetchWarning,
            ),
            (
                "src/fetch/client.rs:1768 selectors ignored in metadata-only mode",
                "selectors_ignored_in_metadata_only".to_string(),
                WarningCode::FetchWarning,
            ),
            (
                "src/fetch/pdf.rs:884 aggregate OCR warning",
                "pages 1 appear scanned/image-only; OCR is unavailable in this build".to_string(),
                WarningCode::FetchWarning,
            ),
            (
                "src/fetch/browser/navigate.rs:506 screenshot not produced",
                "screenshot not produced: target resolved to a PDF document".to_string(),
                WarningCode::FetchWarning,
            ),
        ];
        #[cfg(feature = "pdf")]
        warnings.push((
            "pdf::PAGE_SELECTION_APPLIED",
            format!("{}: 1-2", crate::fetch::pdf::PAGE_SELECTION_APPLIED),
            WarningCode::PdfPageSelectionApplied,
        ));
        warnings
    }

    #[test]
    fn every_producer_warning_maps_to_its_intended_code() {
        for (producer, message, expected) in producer_warnings() {
            let converted = convert_fetch_warnings(std::slice::from_ref(&message));
            assert_eq!(
                converted.len(),
                1,
                "producer {producer} emitted {message:?}"
            );
            assert_eq!(
                &converted[0].code, &expected,
                "producer {producer} emitted {message:?}"
            );
        }
    }

    #[test]
    fn unmapped_producer_warnings_have_explicit_reasons_and_missing_codes() {
        let warnings = producer_warnings();
        let unmapped_count = warnings
            .iter()
            .filter(|(_, _, code)| code == &WarningCode::FetchWarning)
            .count();
        assert_eq!(unmapped_count, UNMAPPED_PRODUCER_WARNINGS.len());

        for allowlisted in UNMAPPED_PRODUCER_WARNINGS {
            assert!(!allowlisted.reason.trim().is_empty());
            assert!(allowlisted.missing_code.starts_with("WarningCode::"));
            assert!(
                warnings.iter().any(|(producer, message, code)| {
                    producer == &allowlisted.producer
                        && message == allowlisted.message
                        && code == &WarningCode::FetchWarning
                }),
                "allowlisted warning producer {} is missing",
                allowlisted.producer
            );
        }
    }

    #[test]
    fn every_fetch_warning_table_entry_is_reachable() {
        let warnings = producer_warnings();
        for (key, code) in FETCH_WARNING_PREFIXES {
            let reached = warnings.iter().any(|(_, message, expected)| {
                expected == code
                    && (message.as_str() == *key
                        || message
                            .split_once(": ")
                            .is_some_and(|(prefix, _)| prefix == *key))
            });
            assert!(reached, "table entry {key:?} -> {code:?} has no producer");
        }
    }

    #[test]
    fn the_trust_advisory_is_typed_and_keeps_its_warning_severity() {
        let converted =
            convert_fetch_warnings(&[crate::core::fetch::WebFetchResponse::untrusted_warning()]);
        assert_eq!(converted.len(), 1);
        assert_eq!(
            converted[0].code,
            WarningCode::UntrustedExternalContent,
            "the trust advisory must carry the code that names it"
        );
        assert_eq!(
            converted[0].severity,
            WarningSeverity::Warning,
            "typing the advisory must not move its severity"
        );
        assert_eq!(
            converted[0].message,
            crate::core::fetch::UNTRUSTED_CONTENT_WARNING
        );
    }
}
