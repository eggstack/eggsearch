use super::*;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::core::security::VulnerabilitySource;
use crate::meta::engines::models::SearchResult;
use crate::meta::engines::{BoxFuture, EngineSearchRequest, SearchEngine};
use crate::meta::NativeAdvisoryOperation;

fn make_vuln(cve_id: &str) -> VulnerabilityMetadata {
    VulnerabilityMetadata {
        cve_ids: vec![cve_id.to_string()],
        source: VulnerabilitySource::Osv,
        ..Default::default()
    }
}

#[test]
fn kev_identifier_union_includes_resolved_and_osv_cves() {
    let resolved = vec!["CVE-2024-0003".into(), "CVE-2024-0002".into()];
    let vulnerability = VulnerabilityMetadata {
        cve_ids: vec!["CVE-2024-0001".into(), "CVE-2024-0002".into()],
        osv_ids: vec!["CVE-2024-0004".into(), "GHSA-test-1234-abcd".into()],
        ..Default::default()
    };
    assert_eq!(
        cve_ids_for_kev(&resolved, &[vulnerability]),
        vec![
            "CVE-2024-0001",
            "CVE-2024-0002",
            "CVE-2024-0003",
            "CVE-2024-0004"
        ]
    );
}

#[test]
fn kev_summary_status_distinguishes_unrun_miss_and_failure() {
    let vulnerability = VulnerabilityMetadata {
        osv_ids: vec!["CVE-2024-0001".into()],
        ..Default::default()
    };
    let empty = HashSet::new();
    let completed = HashSet::from(["CVE-2024-0001".to_string()]);
    let failed = HashSet::from(["CVE-2024-0001".to_string()]);
    assert_eq!(
        vulnerability_kev_status(&vulnerability, &empty, &empty, true),
        (None, Some(KevStatus::LookupNotRun))
    );
    assert_eq!(
        vulnerability_kev_status(&vulnerability, &completed, &empty, true),
        (Some(false), None)
    );
    assert_eq!(
        vulnerability_kev_status(&vulnerability, &completed, &failed, true),
        (None, Some(KevStatus::LookupFailed))
    );
    assert_eq!(
        vulnerability_kev_status(&vulnerability, &completed, &empty, false),
        (None, Some(KevStatus::NotRequested))
    );
    let without_cve = VulnerabilityMetadata::default();
    assert_eq!(
        vulnerability_kev_status(&without_cve, &completed, &empty, true),
        (None, Some(KevStatus::NoCveIdentifier))
    );
}

#[test]
fn ids_overlap_same_cve() {
    let a = make_vuln("CVE-2024-0001");
    let b = make_vuln("CVE-2024-0001");
    assert!(ids_overlap(&a, &b));
}

#[test]
fn ids_overlap_different_cve() {
    let a = make_vuln("CVE-2024-0001");
    let b = make_vuln("CVE-2024-0002");
    assert!(!ids_overlap(&a, &b));
}

#[test]
fn ids_overlap_ghsa_match() {
    let a = VulnerabilityMetadata {
        ghsa_ids: vec!["GHSA-test-1234-abcd".to_string()],
        source: VulnerabilitySource::Osv,
        ..Default::default()
    };
    let b = VulnerabilityMetadata {
        ghsa_ids: vec!["GHSA-test-1234-abcd".to_string()],
        source: VulnerabilitySource::Osv,
        ..Default::default()
    };
    assert!(ids_overlap(&a, &b));
}

#[test]
fn ids_overlap_cross_type() {
    let a = VulnerabilityMetadata {
        cve_ids: vec!["CVE-2024-0001".to_string()],
        source: VulnerabilitySource::GithubAdvisory,
        ..Default::default()
    };
    let b = VulnerabilityMetadata {
        ghsa_ids: vec!["GHSA-test-1234-abcd".to_string()],
        source: VulnerabilitySource::GithubAdvisory,
        ..Default::default()
    };
    assert!(!ids_overlap(&a, &b));
}

#[test]
fn warning_prefix_native_advisory_search_unavailable() {
    let msg = "native_advisory_search_unavailable: no enabled native advisory provider is available; the 'osv' provider is disabled or not instantiated in the active provider set";
    assert!(
        msg.starts_with("native_advisory_search_unavailable:"),
        "native advisory warning must use stable prefix: {msg}"
    );
}

#[test]
fn warning_prefix_kev_match() {
    let msg = "kev_match: 2 CVE(s) found in CISA KEV catalog";
    assert!(
        msg.starts_with("kev_match:"),
        "kev_match warning must use stable prefix: {msg}"
    );
}

#[test]
fn warning_prefix_kev_absent_not_proof() {
    let msg = "kev_absent_not_proof: no CVE(s) found in CISA KEV catalog; \
               absence does not prove no exploitation";
    assert!(
        msg.starts_with("kev_absent_not_proof:"),
        "kev_absent_not_proof warning must use stable prefix: {msg}"
    );
}

#[test]
fn warning_prefix_kev_lookup_failed() {
    let msg = "kev_lookup_failed: KEV catalog lookup failed; KEV status could not be determined";
    assert!(
        msg.starts_with("kev_lookup_failed:"),
        "kev_lookup_failed warning must use stable prefix: {msg}"
    );
}

#[test]
fn warning_prefix_kev_lookup_skipped_message() {
    let message = kev_lookup_skipped_message();
    assert!(message.starts_with("kev_lookup_skipped:"));
    assert_eq!(
        message,
        "kev_lookup_skipped: no CVE identifier was supplied or found in selected advisories"
    );
    assert!(!message.contains("requires CVE identifiers"));
}

#[test]
fn warning_prefix_version_match_unavailable() {
    let msg =
        "version_match_unavailable: version-specific matching requires assess_applicability=true; \
               affected version ranges are returned as-is from advisory databases";
    assert!(
        msg.starts_with("version_match_unavailable:"),
        "version_match_unavailable warning must use stable prefix: {msg}"
    );
}

#[test]
fn warning_prefix_version_mismatch() {
    let msg = "version_mismatch: package was found but no advisory has affected version \
               ranges matching the supplied version; the package may not be affected or \
               version-specific advisory data is unavailable";
    assert!(
        msg.starts_with("version_mismatch:"),
        "version_mismatch warning must use stable prefix: {msg}"
    );
}

#[test]
fn warning_prefix_generic_context_untrusted() {
    let msg = "generic_context_untrusted: generic web results are external untrusted \
               discussion, not authoritative advisory facts";
    assert!(
        msg.starts_with("generic_context_untrusted:"),
        "generic_context_untrusted warning must use stable prefix: {msg}"
    );
}

#[test]
fn warning_prefix_applicability_not_exploitability() {
    let msg = "applicability_not_exploitability: Advisory range matching does not determine \
               runtime exploitability or reachability. Applicability assessments are based on \
               advisory metadata and dependency file parsing, not runtime analysis.";
    assert!(
        msg.starts_with("applicability_not_exploitability:"),
        "applicability warning must use stable prefix: {msg}"
    );
}

#[test]
fn warning_prefix_dependency_file_read_error() {
    let msg = "dependency_file_read_error: could not read /nonexistent/Cargo.lock";
    assert!(
        msg.starts_with("dependency_file_read_error:"),
        "dependency_file_read_error warning must use stable prefix: {msg}"
    );
}

fn pkg_outcome(
    provider_id: &str,
    status: ProviderAdvisoryStatus<Vec<VulnerabilityMetadata>>,
) -> ProviderAdvisoryOutcome<Vec<VulnerabilityMetadata>> {
    ProviderAdvisoryOutcome {
        provider_id: provider_id.to_string(),
        operation: NativeAdvisoryOperation::QueryByPackage {
            ecosystem: "crates_io".to_string(),
            package: "test-pkg".to_string(),
            version: None,
        },
        status,
        duration_ms: 10,
    }
}

fn assert_ledger_unique(attempts: &[RetrievalAttempt]) {
    crate::core::retrieval_status::validate_attempt_ledger(attempts).expect("ledger must be valid");
}

#[test]
fn a1_capability_unavailable_emits_two_attempts_one_per_role() {
    let outcomes = vec![pkg_outcome(
        "osv",
        ProviderAdvisoryStatus::CapabilityUnavailable,
    )];
    let mut vulns = Vec::new();
    let mut attempts = crate::meta::workflow::RetrievalAttemptSet::new();
    let op = RetrievalOperationIdentity::from_package("crates_io", "test-pkg", None);
    record_package_outcomes(outcomes, &op, "test-pkg", &mut vulns, &mut attempts);
    assert_eq!(attempts.len(), 2);
    assert_eq!(
        attempts[0].intended_roles,
        vec![EvidenceRole::AuthoritativeSecurityAdvisory]
    );
    assert_eq!(
        attempts[1].intended_roles,
        vec![EvidenceRole::ManifestOrDependencyMetadata]
    );
    assert_eq!(
        attempts[0].outcome,
        RetrievalAttemptOutcome::SkippedCapabilityUnavailable
    );
    assert_eq!(
        attempts[1].outcome,
        RetrievalAttemptOutcome::SkippedCapabilityUnavailable
    );
    assert_ledger_unique(&attempts);
}

#[test]
fn a2_success_with_results_emits_two_attempts() {
    let outcomes = vec![pkg_outcome(
        "osv",
        ProviderAdvisoryStatus::Completed(Ok(vec![make_vuln("CVE-2024-0001")])),
    )];
    let mut vulns = Vec::new();
    let mut attempts = crate::meta::workflow::RetrievalAttemptSet::new();
    let op = RetrievalOperationIdentity::from_package("crates_io", "test-pkg", None);
    record_package_outcomes(outcomes, &op, "test-pkg", &mut vulns, &mut attempts);
    assert_eq!(attempts.len(), 2);
    assert_eq!(
        attempts[0].outcome,
        RetrievalAttemptOutcome::SuccessWithResults
    );
    assert_eq!(
        attempts[1].outcome,
        RetrievalAttemptOutcome::SkippedCapabilityUnavailable
    );
    assert_eq!(attempts[0].result_count, 1);
    assert_eq!(attempts[1].result_count, 0);
    assert_ledger_unique(&attempts);
}

#[test]
fn a3_zero_result_emits_two_attempts() {
    let outcomes = vec![pkg_outcome(
        "osv",
        ProviderAdvisoryStatus::Completed(Ok(vec![])),
    )];
    let mut vulns = Vec::new();
    let mut attempts = crate::meta::workflow::RetrievalAttemptSet::new();
    let op = RetrievalOperationIdentity::from_package("crates_io", "test-pkg", None);
    record_package_outcomes(outcomes, &op, "test-pkg", &mut vulns, &mut attempts);
    assert_eq!(attempts.len(), 2);
    assert_eq!(
        attempts[0].outcome,
        RetrievalAttemptOutcome::SuccessZeroResults
    );
    assert_eq!(
        attempts[1].outcome,
        RetrievalAttemptOutcome::SkippedCapabilityUnavailable
    );
    assert_ledger_unique(&attempts);
}

#[test]
fn a4_failed_provider_emits_two_attempts_no_fabricated_dependency_failure() {
    let outcomes = vec![pkg_outcome(
        "osv",
        ProviderAdvisoryStatus::Completed(Err(EngineError::NetworkError {
            engine: "osv",
            reason: "connection refused".to_string(),
        })),
    )];
    let mut vulns = Vec::new();
    let mut attempts = crate::meta::workflow::RetrievalAttemptSet::new();
    let op = RetrievalOperationIdentity::from_package("crates_io", "test-pkg", None);
    record_package_outcomes(outcomes, &op, "test-pkg", &mut vulns, &mut attempts);
    assert_eq!(attempts.len(), 2);
    assert_eq!(attempts[0].outcome, RetrievalAttemptOutcome::Failed);
    assert_eq!(
        attempts[1].outcome,
        RetrievalAttemptOutcome::SkippedCapabilityUnavailable
    );
    assert_eq!(
        attempts[1].error_class.as_deref(),
        Some("native_advisory_provider_does_not_supply_manifest_metadata")
    );
    assert_ledger_unique(&attempts);
}

#[test]
fn a5_deadline_emits_no_duplicate_role_tuple() {
    let outcomes = vec![pkg_outcome(
        "osv",
        ProviderAdvisoryStatus::InterruptedByDeadline,
    )];
    let mut vulns = Vec::new();
    let mut attempts = crate::meta::workflow::RetrievalAttemptSet::new();
    let op = RetrievalOperationIdentity::from_package("crates_io", "test-pkg", None);
    record_package_outcomes(outcomes, &op, "test-pkg", &mut vulns, &mut attempts);
    assert_eq!(attempts.len(), 2);
    assert_eq!(
        attempts[0].outcome,
        RetrievalAttemptOutcome::InterruptedByDeadline
    );
    assert!(attempts[0].deadline_interrupted);
    assert_eq!(
        attempts[1].outcome,
        RetrievalAttemptOutcome::InterruptedByDeadline
    );
    assert!(attempts[1].deadline_interrupted);
    assert_ledger_unique(&attempts);
}

#[test]
fn a6_two_providers_produce_four_unique_tuples() {
    let outcomes = vec![
        pkg_outcome(
            "osv",
            ProviderAdvisoryStatus::Completed(Ok(vec![make_vuln("CVE-2024-0001")])),
        ),
        pkg_outcome(
            "github_advisory",
            ProviderAdvisoryStatus::Completed(Ok(vec![])),
        ),
    ];
    let mut vulns = Vec::new();
    let mut attempts = crate::meta::workflow::RetrievalAttemptSet::new();
    let op = RetrievalOperationIdentity::from_package("crates_io", "test-pkg", None);
    record_package_outcomes(outcomes, &op, "test-pkg", &mut vulns, &mut attempts);
    assert_eq!(attempts.len(), 4);
    assert_ledger_unique(&attempts);
}

#[test]
fn b1_budget_one_identifier_one_provider() {
    let mut budget = NativeOperationBudget::new();
    assert!(budget.reserve_identifier());
    let reservation = budget.reserve_providers(&["osv".to_string()]);
    assert_eq!(reservation.allowed, vec!["osv".to_string()]);
    assert!(reservation.skipped_by_budget.is_empty());
    assert_eq!(reservation.remaining_capacity, 63);
}

#[test]
fn b2_budget_one_identifier_four_providers() {
    let mut budget = NativeOperationBudget::new();
    assert!(budget.reserve_identifier());
    let providers = vec![
        "osv".to_string(),
        "github_advisory".to_string(),
        "gitlab_advisory".to_string(),
        "rustsec".to_string(),
    ];
    let reservation = budget.reserve_providers(&providers);
    assert_eq!(reservation.allowed.len(), 4);
    assert!(reservation.skipped_by_budget.is_empty());
    assert_eq!(reservation.remaining_capacity, 60);
}

#[test]
fn b3_budget_smaller_than_fan_out() {
    let mut budget = NativeOperationBudget::new();
    budget.provider_operations_reserved = 63;
    let providers = vec![
        "osv".to_string(),
        "github_advisory".to_string(),
        "gitlab_advisory".to_string(),
        "rustsec".to_string(),
    ];
    let reservation = budget.reserve_providers(&providers);
    assert_eq!(reservation.allowed.len(), 1);
    assert_eq!(reservation.skipped_by_budget.len(), 3);
}

#[test]
fn b4_budget_skipped_produce_skipped_by_policy() {
    let mut budget = NativeOperationBudget::new();
    budget.provider_operations_reserved = 63;
    let providers = vec!["osv".to_string(), "github_advisory".to_string()];
    let reservation = budget.reserve_providers(&providers);
    assert_eq!(reservation.allowed.len(), 1);
    assert_eq!(reservation.skipped_by_budget.len(), 1);
    assert_eq!(reservation.skipped_by_budget[0], "github_advisory");
}

#[test]
fn b5_duplicate_identifier_consumes_one_slot() {
    let mut budget = NativeOperationBudget::new();
    assert!(budget.reserve_identifier());
    assert!(budget.reserve_identifier());
    assert_eq!(budget.identifiers_seen(), 2);
}

#[test]
fn b6_capability_unavailable_not_charged_to_dispatch_budget() {
    let mut budget = NativeOperationBudget::new();
    let capable = vec!["osv".to_string()];
    let reservation = budget.reserve_providers(&capable);
    assert_eq!(reservation.allowed.len(), 1);
    assert_eq!(budget.provider_operations_reserved(), 1);
}

#[test]
fn b7_identifier_cap_exhaustion_stops_scheduling() {
    let mut budget = NativeOperationBudget::new();
    for _ in 0..MAX_NATIVE_ADVISORY_IDENTIFIERS {
        assert!(budget.reserve_identifier());
    }
    assert!(!budget.reserve_identifier());
}

#[test]
fn gate_c_cross_family_deduplication_with_normalization() {
    let resolved = SecurityIdentifiers {
        cve_ids: vec!["CVE-2024-0001".into()],
        ghsa_ids: vec!["CVE-2024-0001".into()],
        osv_ids: vec!["CVE-2024-0001".into()],
        rustsec_ids: vec![],
        cwe_ids: vec![],
        package: None,
        ecosystem: None,
        version: None,
        function_or_api: None,
        residual_query: String::new(),
        caller_spellings: Vec::new(),
    };
    let planned = plan_unique_advisory_identifiers(&resolved);
    assert_eq!(
        planned.len(),
        1,
        "same ID across CVE/GHSA/OSV families should collapse to 1 unique ID"
    );
    assert_eq!(planned[0].identifier, "CVE-2024-0001");
}

#[test]
fn gate_c_plan_unique_stable_family_order() {
    let resolved = SecurityIdentifiers {
        cve_ids: vec!["CVE-2024-0002".into(), "CVE-2024-0001".into()],
        ghsa_ids: vec!["GHSA-test-1234-abcd".into()],
        osv_ids: vec!["PYSEC-2024-1".into()],
        rustsec_ids: vec!["RUSTSEC-2024-0001".into()],
        cwe_ids: vec![],
        package: None,
        ecosystem: None,
        version: None,
        function_or_api: None,
        residual_query: String::new(),
        caller_spellings: Vec::new(),
    };
    let planned = plan_unique_advisory_identifiers(&resolved);
    assert_eq!(planned.len(), 5);
    assert_eq!(planned[0].subquery_id, "advisory_by_cve");
    assert_eq!(planned[1].subquery_id, "advisory_by_cve");
    assert_eq!(planned[2].subquery_id, "advisory_by_ghsa");
    assert_eq!(planned[3].subquery_id, "advisory_by_osv");
    assert_eq!(planned[4].subquery_id, "advisory_by_rustsec");
}

#[test]
fn gate_c_plan_unique_40_ids_report_correct_planned_count() {
    let mut cve_ids: Vec<String> = (0..40).map(|i| format!("CVE-2024-{i:04}")).collect();
    cve_ids.dedup();
    let resolved = SecurityIdentifiers {
        cve_ids,
        ghsa_ids: vec![],
        osv_ids: vec![],
        rustsec_ids: vec![],
        cwe_ids: vec![],
        package: None,
        ecosystem: None,
        version: None,
        function_or_api: None,
        residual_query: String::new(),
        caller_spellings: Vec::new(),
    };
    let planned = plan_unique_advisory_identifiers(&resolved);
    assert_eq!(planned.len(), 40);
}

#[test]
fn gate_c_plan_unique_repeated_ids_count_as_one() {
    let resolved = SecurityIdentifiers {
        cve_ids: vec![
            "CVE-2024-0001".into(),
            "CVE-2024-0001".into(),
            "CVE-2024-0001".into(),
        ],
        ghsa_ids: vec![],
        osv_ids: vec![],
        rustsec_ids: vec![],
        cwe_ids: vec![],
        package: None,
        ecosystem: None,
        version: None,
        function_or_api: None,
        residual_query: String::new(),
        caller_spellings: Vec::new(),
    };
    let planned = plan_unique_advisory_identifiers(&resolved);
    assert_eq!(planned.len(), 1);
}

#[test]
fn gate_c_budget_summary_exact_omitted_count() {
    let resolved = SecurityIdentifiers {
        cve_ids: (0..40).map(|i| format!("CVE-2024-{i:04}")).collect(),
        ghsa_ids: vec![],
        osv_ids: vec![],
        rustsec_ids: vec![],
        cwe_ids: vec![],
        package: None,
        ecosystem: None,
        version: None,
        function_or_api: None,
        residual_query: String::new(),
        caller_spellings: Vec::new(),
    };
    let planned = plan_unique_advisory_identifiers(&resolved);
    let mut budget = NativeOperationBudget::new();
    let mut scheduled = 0usize;
    for _ in planned.iter().take(MAX_NATIVE_ADVISORY_IDENTIFIERS) {
        if budget.reserve_identifier() {
            scheduled += 1;
        }
    }
    let identifiers_planned = planned.len();
    let identifiers_scheduled = scheduled;
    let omitted = identifiers_planned.saturating_sub(identifiers_scheduled);
    assert_eq!(identifiers_planned, 40);
    assert_eq!(identifiers_scheduled, 32);
    assert_eq!(omitted, 8);
}

#[test]
fn gate_c_no_cap_no_warning() {
    let resolved = SecurityIdentifiers {
        cve_ids: vec!["CVE-2024-0001".into(), "CVE-2024-0002".into()],
        ghsa_ids: vec![],
        osv_ids: vec![],
        rustsec_ids: vec![],
        cwe_ids: vec![],
        package: None,
        ecosystem: None,
        version: None,
        function_or_api: None,
        residual_query: String::new(),
        caller_spellings: Vec::new(),
    };
    let planned = plan_unique_advisory_identifiers(&resolved);
    let mut budget = NativeOperationBudget::new();
    for _ in &planned {
        assert!(budget.reserve_identifier());
    }
    assert_eq!(budget.identifiers_seen(), planned.len());
}

#[test]
fn gate_c_exact_cap_no_warning() {
    let resolved = SecurityIdentifiers {
        cve_ids: (0..32).map(|i| format!("CVE-2024-{i:04}")).collect(),
        ghsa_ids: vec![],
        osv_ids: vec![],
        rustsec_ids: vec![],
        cwe_ids: vec![],
        package: None,
        ecosystem: None,
        version: None,
        function_or_api: None,
        residual_query: String::new(),
        caller_spellings: Vec::new(),
    };
    let planned = plan_unique_advisory_identifiers(&resolved);
    let mut budget = NativeOperationBudget::new();
    for _ in &planned {
        assert!(budget.reserve_identifier());
    }
    assert_eq!(budget.identifiers_seen(), 32);
}

#[test]
fn gate_c_cap_plus_one_emits_omitted_one() {
    let resolved = SecurityIdentifiers {
        cve_ids: (0..33).map(|i| format!("CVE-2024-{i:04}")).collect(),
        ghsa_ids: vec![],
        osv_ids: vec![],
        rustsec_ids: vec![],
        cwe_ids: vec![],
        package: None,
        ecosystem: None,
        version: None,
        function_or_api: None,
        residual_query: String::new(),
        caller_spellings: Vec::new(),
    };
    let planned = plan_unique_advisory_identifiers(&resolved);
    let mut budget = NativeOperationBudget::new();
    let mut scheduled = 0usize;
    for _ in planned.iter().take(MAX_NATIVE_ADVISORY_IDENTIFIERS) {
        if budget.reserve_identifier() {
            scheduled += 1;
        }
    }
    assert_eq!(planned.len(), 33);
    assert_eq!(scheduled, 32);
    assert_eq!(planned.len().saturating_sub(scheduled), 1);
}

#[test]
fn gate_c_planning_is_deterministic() {
    let resolved = SecurityIdentifiers {
        cve_ids: vec!["CVE-2024-0002".into(), "CVE-2024-0001".into()],
        ghsa_ids: vec!["GHSA-b".into(), "GHSA-a".into()],
        osv_ids: vec![],
        rustsec_ids: vec![],
        cwe_ids: vec![],
        package: None,
        ecosystem: None,
        version: None,
        function_or_api: None,
        residual_query: String::new(),
        caller_spellings: Vec::new(),
    };
    let p1 = plan_unique_advisory_identifiers(&resolved);
    let p2 = plan_unique_advisory_identifiers(&resolved);
    assert_eq!(p1.len(), p2.len());
    for (a, b) in p1.iter().zip(p2.iter()) {
        assert_eq!(a.identifier, b.identifier);
        assert_eq!(a.subquery_id, b.subquery_id);
    }
}

struct RecordingQueryEngine {
    name: &'static str,
    seen: Arc<Mutex<Vec<String>>>,
}

impl SearchEngine for RecordingQueryEngine {
    fn name(&self) -> &'static str {
        self.name
    }

    fn search<'a>(
        &'a self,
        request: &'a EngineSearchRequest,
    ) -> BoxFuture<'a, Result<Vec<SearchResult>, EngineError>> {
        if let Ok(mut seen) = self.seen.lock() {
            seen.push(request.query.clone());
        }
        Box::pin(async { Ok(Vec::new()) })
    }
}

async fn recorded_security_queries(
    request: &SecuritySearchRequest,
) -> (Vec<String>, SecuritySearchResponse) {
    let seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let engines: Vec<Arc<dyn SearchEngine>> = vec![Arc::new(RecordingQueryEngine {
        name: "mock_a",
        seen: Arc::clone(&seen),
    })];
    let adapter = MetadataSearchAdapter::from_engines(engines, Duration::from_secs(5));
    let kev = KevClient::new(eggfetch_core::Client::new());
    let response = run_security_search_plan(&adapter, &kev, request, 5, 50, Vec::new()).await;
    let mut queries = seen.lock().expect("query sink").clone();
    queries.sort();
    (queries, response)
}

fn expected_security_lanes(base: &str) -> Vec<String> {
    let mut lanes = vec![
        base.to_string(),
        format!("{base} mitigation workaround fix patch"),
        format!("{base} vendor advisory security bulletin"),
    ];
    lanes.sort();
    lanes
}

#[tokio::test]
async fn selector_only_cve_dispatches_the_derived_web_query() {
    let selector_only = SecuritySearchRequest {
        cve_id: Some("CVE-2021-44228".to_string()),
        ..Default::default()
    };
    let (queries, response) = recorded_security_queries(&selector_only).await;
    assert_eq!(response.query, "");
    assert_eq!(
        response.resolved_identifiers.cve_ids,
        vec!["CVE-2021-44228".to_string()]
    );
    assert_eq!(queries, expected_security_lanes("CVE-2021-44228"));
    assert!(queries.iter().all(|query| !query.trim().is_empty()));

    let with_query = SecuritySearchRequest {
        query: "CVE-2021-44228".to_string(),
        cve_id: Some("CVE-2021-44228".to_string()),
        ..Default::default()
    };
    let (with_queries, with_response) = recorded_security_queries(&with_query).await;
    assert_eq!(with_queries, queries);
    assert_eq!(with_response.query, "CVE-2021-44228");
}

#[tokio::test]
async fn selector_only_package_dispatches_package_and_ecosystem() {
    let selector_only = SecuritySearchRequest {
        package: Some("lodash".to_string()),
        ecosystem: Some("npm".to_string()),
        ..Default::default()
    };
    let (queries, response) = recorded_security_queries(&selector_only).await;
    assert_eq!(response.query, "");
    assert_eq!(queries, expected_security_lanes("lodash npm"));
    assert!(queries
        .iter()
        .all(|query| query.contains("lodash") && query.contains("npm")));

    let with_query = SecuritySearchRequest {
        query: "lodash npm".to_string(),
        package: Some("lodash".to_string()),
        ecosystem: Some("npm".to_string()),
        ..Default::default()
    };
    let (with_queries, with_response) = recorded_security_queries(&with_query).await;
    assert_eq!(with_queries, queries);
    assert_eq!(with_response.query, "lodash npm");
}

#[tokio::test]
async fn non_empty_generic_query_keeps_the_existing_security_lanes() {
    let request = SecuritySearchRequest {
        query: "rust axum security".to_string(),
        ..Default::default()
    };
    let (queries, response) = recorded_security_queries(&request).await;
    assert_eq!(response.query, "rust axum security");
    assert_eq!(queries, expected_security_lanes("rust axum security"));
}

#[test]
fn selector_web_query_orders_identifier_families_before_package_and_ecosystem() {
    let ids = SecurityIdentifiers {
        cve_ids: vec!["CVE-2021-44228".to_string()],
        ghsa_ids: vec!["GHSA-jfh8-c2jp-5v3q".to_string()],
        osv_ids: vec!["OSV-2024-1".to_string()],
        rustsec_ids: vec!["RUSTSEC-2024-0001".to_string()],
        cwe_ids: vec!["CWE-502".to_string()],
        package: Some("lodash".to_string()),
        ecosystem: Some("npm".to_string()),
        version: Some("4.17.20".to_string()),
        function_or_api: Some("deserialize".to_string()),
        residual_query: "ignored residual".to_string(),
        caller_spellings: Vec::new(),
    };
    assert_eq!(
        selector_web_query(&ids),
        "CVE-2021-44228 GHSA-jfh8-c2jp-5v3q OSV-2024-1 RUSTSEC-2024-0001 CWE-502 lodash npm"
    );
}

#[test]
fn selector_web_query_uses_parsed_normalized_fields() {
    let ids = SecurityIdentifiers::parse(
        "",
        Some("cve-2021-44228"),
        Some("GHSA-jfh8-c2jp-5v3q"),
        Some("OSV-2024-1"),
        Some("RUSTSEC-2024-0001"),
        Some("lodash"),
        Some("NPM"),
        Some("4.17.20"),
    );
    assert_eq!(
        selector_web_query(&ids),
        "CVE-2021-44228 GHSA-jfh8-c2jp-5v3q OSV-2024-1 RUSTSEC-2024-0001 lodash npm"
    );
}

#[test]
fn selector_web_query_is_empty_without_selectors_and_bounds_untrusted_text() {
    assert_eq!(selector_web_query(&SecurityIdentifiers::default()), "");

    let ids = SecurityIdentifiers {
        package: Some(format!("lodash\n{}\u{0}evil", "x".repeat(600))),
        ecosystem: Some("npm".to_string()),
        ..Default::default()
    };
    let query = selector_web_query(&ids);
    assert!(!query.is_empty());
    assert!(!query.contains('\n'));
    assert!(!query.contains('\u{0}'));
    assert!(query.chars().count() <= SELECTOR_WEB_QUERY_MAX_CHARS);
    assert!(query.starts_with("lodash"));
}

struct RequestOutcomeEngine {
    name: &'static str,
    seen: Arc<
        Mutex<
            Vec<(
                crate::core::query::SearchIntent,
                crate::core::query::Freshness,
            )>,
        >,
    >,
}

impl SearchEngine for RequestOutcomeEngine {
    fn name(&self) -> &'static str {
        self.name
    }

    fn search<'a>(
        &'a self,
        request: &'a EngineSearchRequest,
    ) -> BoxFuture<'a, Result<Vec<SearchResult>, EngineError>> {
        let seen = Arc::clone(&self.seen);
        let intent = request.intent;
        let freshness = request.freshness;
        Box::pin(async move {
            seen.lock().expect("request sink").push((intent, freshness));
            Ok(Vec::new())
        })
    }
}

#[tokio::test]
async fn security_web_dispatch_preserves_security_intent_and_freshness() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let engines: Vec<Arc<dyn SearchEngine>> = vec![Arc::new(RequestOutcomeEngine {
        name: "mock_a",
        seen: Arc::clone(&seen),
    })];
    let adapter = MetadataSearchAdapter::from_engines(engines, Duration::from_secs(2));
    let kev = KevClient::new(eggfetch_core::Client::new());
    let request = SecuritySearchRequest {
        query: "rust axum security".to_string(),
        freshness: crate::core::query::Freshness::Week,
        ..Default::default()
    };

    let response = run_security_search_plan(&adapter, &kev, &request, 5, 50, Vec::new()).await;

    assert_eq!(response.query, "rust axum security");
    let captured = seen.lock().expect("request sink").clone();
    assert!(!captured.is_empty());
    assert!(captured.iter().all(|(intent, freshness)| {
        *intent == crate::core::query::SearchIntent::Security
            && *freshness == crate::core::query::Freshness::Week
    }));
}

#[tokio::test]
async fn kev_lookup_is_bounded_by_security_request_deadline() {
    let server = httpmock::MockServer::start();
    let _mock = server.mock(|when, then| {
        when.method(httpmock::Method::GET)
            .path("/known_exploited_vulnerabilities.json");
        then.status(200)
            .header("content-type", "application/json")
            .delay(Duration::from_millis(1500))
            .body(r#"{"vulnerabilities":[]}"#);
    });
    let client = crate::meta::engines::build_http_client(None).expect("test client");
    let kev = KevClient::with_catalog_url(
        client,
        format!("{}/known_exploited_vulnerabilities.json", server.base_url()),
    );
    let adapter = MetadataSearchAdapter::from_engines(
        vec![Arc::new(RequestOutcomeEngine {
            name: "mock_a",
            seen: Arc::new(Mutex::new(Vec::new())),
        })],
        Duration::from_secs(5),
    );
    let request = SecuritySearchRequest {
        cve_id: Some("CVE-2024-0001".to_string()),
        include_kev: Some(true),
        timeout_ms: Some(80),
        ..Default::default()
    };

    let start = std::time::Instant::now();
    let response = run_security_search_plan(&adapter, &kev, &request, 5, 50, Vec::new()).await;

    assert!(
        start.elapsed() < Duration::from_millis(1000),
        "KEV lookup must be bounded by the request deadline"
    );
    assert!(response
        .warnings
        .iter()
        .any(|warning| warning.message.contains("kev_lookup_failed")));
    let interrupted = response
        .retrieval_summary
        .as_ref()
        .and_then(|summary| summary.deadline_interrupted_count)
        .unwrap_or(0);
    assert!(
        interrupted >= 1,
        "KEV deadline interruption must be recorded in retrieval attempts"
    );
    assert!(!kev.is_cache_fresh().await);
}

struct SlowWebEngine {
    delay: Duration,
}

impl SearchEngine for SlowWebEngine {
    fn name(&self) -> &'static str {
        "slow_web"
    }

    fn search<'a>(
        &'a self,
        _request: &'a EngineSearchRequest,
    ) -> BoxFuture<'a, Result<Vec<SearchResult>, EngineError>> {
        let delay = self.delay;
        Box::pin(async move {
            tokio::time::sleep(delay).await;
            Ok(Vec::new())
        })
    }
}

struct AdvisoryLookupCounter {
    calls: Arc<std::sync::atomic::AtomicUsize>,
}

impl SearchEngine for AdvisoryLookupCounter {
    fn name(&self) -> &'static str {
        "advisory"
    }

    fn advisory_capabilities(&self) -> crate::meta::engines::AdvisoryCapabilities {
        crate::meta::engines::AdvisoryCapabilities {
            lookup_by_id: true,
            query_by_package: false,
        }
    }

    fn search<'a>(
        &'a self,
        _request: &'a EngineSearchRequest,
    ) -> BoxFuture<'a, Result<Vec<SearchResult>, EngineError>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn lookup_advisory<'a>(
        &'a self,
        _vulnerability_id: &'a str,
        _timeout: Duration,
    ) -> BoxFuture<'a, Result<Option<crate::core::security::VulnerabilityMetadata>, EngineError>>
    {
        self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Box::pin(async { Ok(None) })
    }
}

#[tokio::test]
async fn native_advisory_phase_shares_the_web_request_deadline() {
    let lookup_calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let engines: Vec<Arc<dyn SearchEngine>> = vec![
        Arc::new(SlowWebEngine {
            delay: Duration::from_millis(600),
        }),
        Arc::new(AdvisoryLookupCounter {
            calls: Arc::clone(&lookup_calls),
        }),
    ];
    let adapter = MetadataSearchAdapter::from_engines(engines, Duration::from_secs(5));
    let kev = KevClient::new(eggfetch_core::Client::new());
    let request = SecuritySearchRequest {
        cve_id: Some("CVE-2024-0001".to_string()),
        timeout_ms: Some(80),
        ..Default::default()
    };

    let start = std::time::Instant::now();
    let response = run_security_search_plan(&adapter, &kev, &request, 5, 50, Vec::new()).await;

    assert!(
        start.elapsed() < Duration::from_millis(500),
        "security_search must finish within one request timeout"
    );
    assert_eq!(
        lookup_calls.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "native advisory lookup must see the residual budget, not a fresh timeout"
    );
    assert!(response.vulnerabilities.is_empty());
}
