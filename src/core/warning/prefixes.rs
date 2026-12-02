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
    ("local_repo_match", WarningCode::LocalRepoMatch),
    ("local_repo_dirty", WarningCode::LocalRepoDirty),
    (
        "local_repo_state_unknown",
        WarningCode::LocalRepoStateUnknown,
    ),
    ("local_search_timeout", WarningCode::LocalSearchTimeout),
    ("local_search_truncated", WarningCode::LocalSearchTruncated),
    (
        "request_deadline_exceeded",
        WarningCode::RequestDeadlineExceeded,
    ),
    ("kev_match", WarningCode::KevMatch),
    ("kev_absent_not_proof", WarningCode::KevAbsentNotProof),
    ("kev_lookup_failed", WarningCode::KevLookupFailed),
    ("kev_lookup_skipped", WarningCode::KevLookupSkipped),
    ("severity_unavailable", WarningCode::SeverityUnavailable),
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
    ("selector_no_blocks", WarningCode::SelectorNoBlocks),
    ("extraction_sparse", WarningCode::ExtractionSparse),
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
        WarningCode::FetchContentTruncated,
    ),
    (
        crate::mcp::tools::BATCH_TOTAL_BUDGET_EXHAUSTED,
        WarningCode::FetchContentTruncated,
    ),
    (
        crate::mcp::tools::BATCH_PAYLOAD_BUDGET_DEGRADED,
        WarningCode::FetchContentTruncated,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::warning::{convert_fetch_warnings, WarningSeverity};

    fn producer_warnings() -> Vec<(&'static str, String, WarningCode)> {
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
                    "{}: requested 4 items, processing 2 from index 0 (batch_max_items=2)",
                    crate::mcp::tools::BATCH_ITEM_COUNT_TRUNCATED
                ),
                WarningCode::FetchContentTruncated,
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
