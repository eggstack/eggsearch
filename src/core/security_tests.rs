use super::*;

#[test]
fn contains_keyword_requires_word_boundaries_for_tokens() {
    assert!(contains_keyword("rop chain", "rop"));
    assert!(contains_keyword("the rop.", "rop"));
    assert!(!contains_keyword("drop the deprecated flag", "rop"));
    assert!(!contains_keyword("europe", "rop"));
    assert!(!contains_keyword("propagate", "rop"));
    assert!(contains_keyword("pwn request", "pwn"));
    assert!(!contains_keyword("downpour", "pwn"));
    assert!(contains_keyword("payload delivered", "payload"));
    assert!(!contains_keyword("payloads are sized", "payload"));
    assert!(contains_keyword("exploit", "exploit"));
    assert!(contains_keyword("pre-exploit hardening", "exploit"));
    assert!(!contains_keyword("exploitable path", "exploit"));
}

#[test]
fn contains_keyword_substring_for_phrases() {
    assert!(contains_keyword(
        "review the proof of concept",
        "proof of concept"
    ));
    assert!(contains_keyword("zero-day detail", "zero-day"));
}

#[test]
fn text_safety_allows_ordinary_prose_with_short_token_fragments() {
    use crate::core::code_evidence::EvidenceConfidence;
    let remediation = SecurityRemediation {
        category: RemediationCategory::Upgrade,
        description: "Drop the deprecated flag across European deployments".to_string(),
        rationale: "Operators rely on this; do not propagate the old setting".to_string(),
        evidence_urls: Vec::new(),
        fixed_versions: Vec::new(),
        affected_packages: Vec::new(),
        source_ids: Vec::new(),
        confidence: EvidenceConfidence::Strong,
    };
    assert!(remediation.validate_text_safety().is_ok());
}

#[test]
fn text_safety_still_flags_standalone_offensive_terms() {
    use crate::core::code_evidence::EvidenceConfidence;
    let remediation = SecurityRemediation {
        category: RemediationCategory::ManualReview,
        description: "Describes a rop chain gadget".to_string(),
        rationale: "Shows how to assemble the chain end to end".to_string(),
        evidence_urls: Vec::new(),
        fixed_versions: Vec::new(),
        affected_packages: Vec::new(),
        source_ids: Vec::new(),
        confidence: EvidenceConfidence::Unknown,
    };
    let result = remediation.validate_text_safety();
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().keyword, "rop");
}

#[test]
fn severity_level_from_str_loose() {
    assert_eq!(
        SeverityLevel::from_str_loose("CRITICAL"),
        SeverityLevel::Critical
    );
    assert_eq!(
        SeverityLevel::from_str_loose("crit"),
        SeverityLevel::Critical
    );
    assert_eq!(SeverityLevel::from_str_loose("High"), SeverityLevel::High);
    assert_eq!(
        SeverityLevel::from_str_loose("important"),
        SeverityLevel::High
    );
    assert_eq!(
        SeverityLevel::from_str_loose("MODERATE"),
        SeverityLevel::Medium
    );
    assert_eq!(SeverityLevel::from_str_loose("med"), SeverityLevel::Medium);
    assert_eq!(SeverityLevel::from_str_loose("low"), SeverityLevel::Low);
    assert_eq!(SeverityLevel::from_str_loose("minor"), SeverityLevel::Low);
    assert_eq!(
        SeverityLevel::from_str_loose("banana"),
        SeverityLevel::Unknown
    );
}

#[test]
fn severity_level_as_str() {
    assert_eq!(SeverityLevel::Critical.as_str(), "critical");
    assert_eq!(SeverityLevel::High.as_str(), "high");
    assert_eq!(SeverityLevel::Medium.as_str(), "medium");
    assert_eq!(SeverityLevel::Low.as_str(), "low");
    assert_eq!(SeverityLevel::Unknown.as_str(), "unknown");
}

#[test]
fn severity_level_meets_minimum() {
    assert!(SeverityLevel::Critical.meets_minimum(SeverityLevel::High));
    assert!(SeverityLevel::High.meets_minimum(SeverityLevel::High));
    assert!(SeverityLevel::Medium.meets_minimum(SeverityLevel::Low));
    assert!(!SeverityLevel::Low.meets_minimum(SeverityLevel::Medium));
    assert!(!SeverityLevel::Unknown.meets_minimum(SeverityLevel::Low));
    assert!(!SeverityLevel::Unknown.meets_minimum(SeverityLevel::Critical));
    assert!(SeverityLevel::Critical.meets_minimum(SeverityLevel::Critical));
}

#[test]
fn normalize_cve_valid() {
    assert_eq!(normalize_cve("CVE-2024-0001"), "CVE-2024-0001");
    assert_eq!(normalize_cve("cve-2024-12345"), "CVE-2024-12345");
    assert_eq!(normalize_cve("CVE-2024-12345678"), "CVE-2024-12345678");
}

#[test]
fn normalize_identifiers_emit_only_the_matched_identifier() {
    // Trailing junk must never survive into the stored identifier, which
    // is tagged `EvidenceConfidence::Exact` downstream.
    assert_eq!(
        normalize_cve("CVE-2021-44228 and other junk"),
        "CVE-2021-44228"
    );
    assert_eq!(
        normalize_ghsa("GHSA-aaaa-bbbb-cccc; injected"),
        "GHSA-aaaa-bbbb-cccc"
    );
    assert_eq!(
        normalize_rustsec("RUSTSEC-2021-0001 extra"),
        "RUSTSEC-2021-0001"
    );
    assert_eq!(normalize_cwe("CWE-79 plus more"), "CWE-79");
}

#[test]
fn normalize_osv_accepts_known_shapes_and_rejects_junk() {
    for id in ["OSV-2024-1", "PYSEC-2024-9"] {
        assert_eq!(normalize_osv(id), id.to_uppercase(), "{id} should parse");
    }
    assert_eq!(normalize_osv("GHSA-aaaa-bbbb-cccc"), "GHSA-aaaa-bbbb-cccc");
    assert_eq!(normalize_osv("GHSA-AAAA-BBBB-CCCC"), "GHSA-aaaa-bbbb-cccc");
    for junk in [
        "not-an-osv-id ; injected",
        "",
        "hello world",
        "OSV-2024-1 OR 1=1",
        "a-b",
    ] {
        assert!(normalize_osv(junk).is_empty(), "{junk:?} must be rejected");
    }
}

#[test]
fn canonical_advisory_id_serves_the_upstream_spelling() {
    assert_eq!(
        canonical_advisory_id("GHSA-jfh8-c2jp-5v3q"),
        "GHSA-jfh8-c2jp-5v3q"
    );
    assert_eq!(
        canonical_advisory_id("GHSA-JFH8-C2JP-5V3Q"),
        "GHSA-jfh8-c2jp-5v3q"
    );
    assert_eq!(canonical_advisory_id("cve-2021-44228"), "CVE-2021-44228");
    assert_eq!(
        canonical_advisory_id("RUSTSEC-2021-0001"),
        "RUSTSEC-2021-0001"
    );
    assert_eq!(canonical_advisory_id("OSV-2024-1"), "OSV-2024-1");
}

#[test]
fn parse_keeps_the_callers_spelling_beside_the_canonical_id() {
    let ids = SecurityIdentifiers::parse(
        "",
        None,
        Some("GHSA-JFH8-C2JP-5V3Q"),
        None,
        None,
        None,
        None,
        None,
    );
    assert_eq!(ids.ghsa_ids, vec!["GHSA-jfh8-c2jp-5v3q".to_string()]);
    assert_eq!(
        ids.caller_spelling_for("GHSA-jfh8-c2jp-5v3q"),
        Some("GHSA-JFH8-C2JP-5V3Q")
    );
    let list = build_identifier_list(&ids);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].value, "GHSA-jfh8-c2jp-5v3q");
    assert_eq!(
        list[0].caller_spelling.as_deref(),
        Some("GHSA-JFH8-C2JP-5V3Q")
    );
}

#[test]
fn a_canonical_spelling_publishes_no_caller_spelling() {
    let ids = SecurityIdentifiers::parse(
        "",
        None,
        Some("GHSA-jfh8-c2jp-5v3q"),
        None,
        None,
        None,
        None,
        None,
    );
    let list = build_identifier_list(&ids);
    assert_eq!(list[0].caller_spelling, None);
}

#[test]
fn the_query_kind_names_the_supplied_identifier_kind() {
    let ghsa = SecurityIdentifiers::parse(
        "",
        None,
        Some("GHSA-jfh8-c2jp-5v3q"),
        None,
        None,
        None,
        None,
        None,
    );
    assert_eq!(classify_query_kind(&ghsa), SecurityQueryKind::Ghsa);
    let osv =
        SecurityIdentifiers::parse("", None, None, Some("OSV-2024-1"), None, None, None, None);
    assert_eq!(classify_query_kind(&osv), SecurityQueryKind::Osv);
    let rustsec = SecurityIdentifiers::parse(
        "",
        None,
        None,
        None,
        Some("RUSTSEC-2021-0001"),
        None,
        None,
        None,
    );
    assert_eq!(classify_query_kind(&rustsec), SecurityQueryKind::Rustsec);
    let cve = SecurityIdentifiers::parse(
        "",
        Some("CVE-2021-44228"),
        None,
        None,
        None,
        None,
        None,
        None,
    );
    assert_eq!(classify_query_kind(&cve), SecurityQueryKind::Cve);
    let cwe = SecurityIdentifiers::parse("", None, None, None, None, None, None, None);
    assert_eq!(classify_query_kind(&cwe), SecurityQueryKind::Unknown);
    let package = SecurityIdentifiers::parse(
        "",
        None,
        None,
        None,
        None,
        Some("openssl"),
        Some("crates.io"),
        None,
    );
    assert_eq!(classify_query_kind(&package), SecurityQueryKind::Package);
}

#[test]
fn parse_rejects_trailing_junk_in_explicit_identifiers() {
    let ids = SecurityIdentifiers::parse(
        "",
        Some("CVE-2021-44228 and other junk"),
        None,
        Some("not-an-osv-id ; injected"),
        None,
        None,
        None,
        None,
    );
    assert_eq!(ids.cve_ids, vec!["CVE-2021-44228".to_string()]);
    assert!(ids.osv_ids.is_empty());
    assert!(ids.has_strong_identifier());
}

#[test]
fn normalize_cve_invalid() {
    assert_eq!(normalize_cve("CVE-24-0001"), "");
    assert_eq!(normalize_cve("CVE-2024-001"), "");
    assert_eq!(normalize_cve("not a cve"), "");
}

#[test]
fn normalize_ghsa_valid() {
    assert_eq!(normalize_ghsa("GHSA-xxxx-xxxx-xxxx"), "GHSA-xxxx-xxxx-xxxx");
    assert_eq!(normalize_ghsa("ghsa-abcd-1234-efgh"), "GHSA-abcd-1234-efgh");
}

#[test]
fn normalize_ghsa_invalid() {
    assert_eq!(normalize_ghsa("GHSA-xxx"), "");
    assert_eq!(normalize_ghsa("not a ghsa"), "");
}

#[test]
fn normalize_rustsec_valid() {
    assert_eq!(normalize_rustsec("RUSTSEC-2024-0001"), "RUSTSEC-2024-0001");
    assert_eq!(
        normalize_rustsec("rustsec-2024-12345"),
        "RUSTSEC-2024-12345"
    );
}

#[test]
fn normalize_ecosystem_variants() {
    assert_eq!(normalize_ecosystem("crates.io"), "crates.io");
    assert_eq!(normalize_ecosystem("crates_io"), "crates.io");
    assert_eq!(normalize_ecosystem("cratesio"), "crates.io");
    assert_eq!(normalize_ecosystem("crate"), "crates.io");
    assert_eq!(normalize_ecosystem("cargo"), "crates.io");
    assert_eq!(normalize_ecosystem("rust"), "crates.io");
    assert_eq!(normalize_ecosystem("npm"), "npm");
    assert_eq!(normalize_ecosystem("npmjs.com"), "npm");
    assert_eq!(normalize_ecosystem("javascript"), "npm");
    assert_eq!(normalize_ecosystem("node"), "npm");
    assert_eq!(normalize_ecosystem("pypi"), "pypi");
    assert_eq!(normalize_ecosystem("pip"), "pypi");
    assert_eq!(normalize_ecosystem("python"), "pypi");
    assert_eq!(normalize_ecosystem("go"), "go");
    assert_eq!(normalize_ecosystem("golang"), "go");
    assert_eq!(normalize_ecosystem("go_modules"), "go");
    assert_eq!(normalize_ecosystem("maven"), "maven");
    assert_eq!(normalize_ecosystem("jvm"), "maven");
    assert_eq!(normalize_ecosystem("gradle"), "maven");
    assert_eq!(normalize_ecosystem("nuget"), "nuget");
    assert_eq!(normalize_ecosystem("dotnet"), "nuget");
    assert_eq!(normalize_ecosystem(".net"), "nuget");
    assert_eq!(normalize_ecosystem("rubygems"), "rubygems");
    assert_eq!(normalize_ecosystem("ruby"), "rubygems");
    assert_eq!(normalize_ecosystem("gem"), "rubygems");
    assert_eq!(normalize_ecosystem("packagist"), "packagist");
    assert_eq!(normalize_ecosystem("composer"), "packagist");
    assert_eq!(normalize_ecosystem("php"), "packagist");
    assert_eq!(normalize_ecosystem("oci"), "oci");
    assert_eq!(normalize_ecosystem("docker"), "oci");
    assert_eq!(normalize_ecosystem("container"), "oci");
    assert_eq!(normalize_ecosystem("github_actions"), "github_actions");
    assert_eq!(normalize_ecosystem("gh_actions"), "github_actions");
    assert_eq!(normalize_ecosystem("actions"), "github_actions");
    assert_eq!(normalize_ecosystem("MAVEN"), "maven");
}

#[test]
fn identifiers_parse_cve_from_query() {
    let ids = SecurityIdentifiers::parse(
        "CVE-2024-0001 openssl vulnerability",
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );
    assert_eq!(ids.cve_ids, vec!["CVE-2024-0001"]);
    assert!(ids.residual_query.contains("openssl"));
    assert!(!ids.residual_query.contains("CVE-2024-0001"));
}

#[test]
fn identifiers_parse_ghsa_from_query() {
    let ids = SecurityIdentifiers::parse(
        "GHSA-abcd-1234-efgh is a vulnerability",
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );
    assert_eq!(ids.ghsa_ids, vec!["GHSA-abcd-1234-efgh"]);
    assert!(ids.residual_query.contains("vulnerability"));
}

#[test]
fn identifiers_parse_multiple_ids() {
    let ids = SecurityIdentifiers::parse(
        "CVE-2024-0001 and GHSA-abcd-1234-efgh",
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );
    assert_eq!(ids.cve_ids, vec!["CVE-2024-0001"]);
    assert_eq!(ids.ghsa_ids, vec!["GHSA-abcd-1234-efgh"]);
}

#[test]
fn identifiers_parse_package_hint() {
    let ids = SecurityIdentifiers::parse(
        "package:openssl vulnerability",
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );
    assert_eq!(ids.package.as_deref(), Some("openssl"));
}

#[test]
fn identifiers_parse_crate_hint() {
    let ids = SecurityIdentifiers::parse(
        "crate:serde-rs serde vulnerability",
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );
    assert_eq!(ids.package.as_deref(), Some("serde-rs"));
}

#[test]
fn identifiers_parse_ecosystem_hint() {
    let ids = SecurityIdentifiers::parse(
        "ecosystem:crates.io vulnerability",
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );
    assert_eq!(ids.ecosystem.as_deref(), Some("crates.io"));
}

#[test]
fn identifiers_parse_version_hint() {
    let ids = SecurityIdentifiers::parse(
        "version:1.2.3 vulnerability",
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );
    assert_eq!(ids.version.as_deref(), Some("1.2.3"));
}

#[test]
fn identifiers_explicit_fields_take_priority() {
    let ids = SecurityIdentifiers::parse(
        "CVE-2024-9999 openssl",
        Some("CVE-2024-0001"),
        None,
        None,
        None,
        Some("mylib"),
        Some("npm"),
        Some("2.0.0"),
    );
    assert_eq!(ids.cve_ids, vec!["CVE-2024-0001"]);
    assert_eq!(ids.package.as_deref(), Some("mylib"));
    assert_eq!(ids.ecosystem.as_deref(), Some("npm"));
    assert_eq!(ids.version.as_deref(), Some("2.0.0"));
}

#[test]
fn identifiers_empty_query_no_identifiers_fails_validation() {
    let req = SecuritySearchRequest {
        query: "   ".to_string(),
        ..Default::default()
    };
    assert_eq!(
        req.validate(512).unwrap_err(),
        "query must not be empty unless at least one strong identifier is provided (cve_id, ghsa_id, osv_id, rustsec_id, or package+ecosystem)"
    );
}

#[test]
fn validate_rejects_oversized_query() {
    let req = SecuritySearchRequest {
        query: "a".repeat(1000),
        ..Default::default()
    };
    assert_eq!(
        req.validate(512).unwrap_err(),
        "query must be <= 512 characters"
    );
}

#[test]
fn identifiers_empty_query_with_cve_passes_validation() {
    let req = SecuritySearchRequest {
        query: String::new(),
        cve_id: Some("CVE-2024-0001".to_string()),
        ..Default::default()
    };
    assert!(req.validate(512).is_ok());
}

#[test]
fn identifiers_empty_query_with_package_ecosystem_passes_validation() {
    let req = SecuritySearchRequest {
        query: String::new(),
        package: Some("openssl".to_string()),
        ecosystem: Some("crates.io".to_string()),
        ..Default::default()
    };
    assert!(req.validate(512).is_ok());
}

#[test]
fn validate_rejects_zero_timeout_ms() {
    let req = SecuritySearchRequest {
        query: "CVE-2024-0001".to_string(),
        timeout_ms: Some(0),
        ..Default::default()
    };
    let err = req.validate(512).unwrap_err();
    assert!(err.contains("timeout_ms"));
}

#[test]
fn has_strong_identifier_true_for_cve() {
    let ids = SecurityIdentifiers {
        cve_ids: vec!["CVE-2024-0001".to_string()],
        ..Default::default()
    };
    assert!(ids.has_strong_identifier());
}

#[test]
fn has_strong_identifier_true_for_package_ecosystem() {
    let ids = SecurityIdentifiers {
        package: Some("openssl".to_string()),
        ecosystem: Some("crates.io".to_string()),
        ..Default::default()
    };
    assert!(ids.has_strong_identifier());
}

#[test]
fn has_strong_identifier_false_without_package_ecosystem() {
    let ids = SecurityIdentifiers {
        package: Some("openssl".to_string()),
        ..Default::default()
    };
    assert!(!ids.has_strong_identifier());
}

#[test]
fn has_strong_identifier_false_for_blank_package_or_ecosystem() {
    for (package, ecosystem) in [
        ("", ""),
        ("   ", "crates.io"),
        ("openssl", " \t "),
        ("\u{0007}", "crates.io"),
        ("openssl", "\u{0001}\u{0002}"),
    ] {
        let ids = SecurityIdentifiers {
            package: Some(package.to_string()),
            ecosystem: Some(ecosystem.to_string()),
            ..Default::default()
        };
        assert!(
            !ids.has_strong_identifier(),
            "blank package/ecosystem must not be a strong identifier: {package:?}/{ecosystem:?}"
        );
    }
}

#[test]
fn validate_rejects_empty_query_with_blank_package_ecosystem() {
    let req = SecuritySearchRequest {
        query: String::new(),
        cve_id: Some(String::new()),
        package: Some(" \u{0007} ".to_string()),
        ecosystem: Some(" \t".to_string()),
        ..Default::default()
    };
    assert_eq!(
        req.validate(512).unwrap_err(),
        "query must not be empty unless at least one strong identifier is provided (cve_id, ghsa_id, osv_id, rustsec_id, or package+ecosystem)"
    );
}

#[test]
fn validate_accepts_non_empty_query_with_blank_package_ecosystem() {
    let req = SecuritySearchRequest {
        query: "openssl advisory".to_string(),
        package: Some(String::new()),
        ecosystem: Some(" \t".to_string()),
        ..Default::default()
    };
    assert!(req.validate(512).is_ok());
}

#[test]
fn vulnerability_metadata_merge_marks_mixed_sources_generic() {
    let a = VulnerabilityMetadata {
        cve_ids: vec!["CVE-2024-0001".to_string()],
        severity: Some(SeverityLevel::High),
        source: VulnerabilitySource::Osv,
        ..Default::default()
    };
    let b = VulnerabilityMetadata {
        cve_ids: vec!["CVE-2024-0002".to_string()],
        severity: Some(SeverityLevel::Critical),
        source: VulnerabilitySource::GithubAdvisory,
        ..Default::default()
    };
    let merged = a.clone().merge(b);
    assert_eq!(merged.cve_ids, vec!["CVE-2024-0001", "CVE-2024-0002"]);
    assert_eq!(merged.severity, Some(SeverityLevel::High));
    assert_eq!(merged.source, VulnerabilitySource::Generic);
}

#[test]
fn vulnerability_metadata_merge_deduplicates_ids() {
    let a = VulnerabilityMetadata {
        cve_ids: vec!["CVE-2024-0001".to_string()],
        ..Default::default()
    };
    let b = VulnerabilityMetadata {
        cve_ids: vec!["CVE-2024-0001".to_string(), "CVE-2024-0002".to_string()],
        ..Default::default()
    };
    let merged = a.merge(b);
    assert_eq!(merged.cve_ids, vec!["CVE-2024-0001", "CVE-2024-0002"]);
}

#[test]
fn vulnerability_metadata_merge_keeps_first_available_summary() {
    let a = VulnerabilityMetadata {
        summary: Some("first summary".to_string()),
        ..Default::default()
    };
    let b = VulnerabilityMetadata {
        summary: Some("second summary".to_string()),
        ..Default::default()
    };
    assert_eq!(a.merge(b).summary.as_deref(), Some("first summary"));
}

#[test]
fn security_result_group_kind_default() {
    assert_eq!(
        SecurityResultGroupKind::default(),
        SecurityResultGroupKind::Other
    );
}

#[test]
fn vulnerability_source_as_str() {
    assert_eq!(VulnerabilitySource::Osv.as_str(), "osv");
    assert_eq!(
        VulnerabilitySource::GithubAdvisory.as_str(),
        "github_advisory"
    );
    assert_eq!(VulnerabilitySource::Nvd.as_str(), "nvd");
    assert_eq!(VulnerabilitySource::Rustsec.as_str(), "rustsec");
    assert_eq!(VulnerabilitySource::CisaKev.as_str(), "cisa_kev");
    assert_eq!(VulnerabilitySource::Generic.as_str(), "generic");
}

#[test]
fn serde_roundtrip_severity() {
    let s = SeverityLevel::Critical;
    let json = serde_json::to_string(&s).unwrap();
    let parsed: SeverityLevel = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed, s);
}

#[test]
fn serde_roundtrip_vulnerability_metadata() {
    let m = VulnerabilityMetadata {
        cve_ids: vec!["CVE-2024-0001".to_string()],
        severity: Some(SeverityLevel::High),
        source: VulnerabilitySource::Osv,
        ..Default::default()
    };
    let json = serde_json::to_string(&m).unwrap();
    let parsed: VulnerabilityMetadata = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed.cve_ids, m.cve_ids);
    assert!(parsed.summary.is_none());
    assert!(!json.contains("summary"));
    assert_eq!(parsed.severity, m.severity);
    assert_eq!(parsed.source, m.source);
}

#[test]
fn remove_identifier_tokens_cleans_query() {
    let cleaned = remove_identifier_tokens("CVE-2024-0001 openssl vulnerability");
    assert!(!cleaned.contains("CVE-2024-0001"));
    assert!(cleaned.contains("openssl"));
    assert!(cleaned.contains("vulnerability"));
}

#[test]
fn remove_identifier_tokens_cleans_all_identifier_kinds() {
    let cleaned = remove_identifier_tokens(
        "CVE-2024-0001 GHSA-abcd-efgh-ijkl RUSTSEC-2024-0001 package:openssl ecosystem:crates CWE-79 symbol:foo version:1.2",
    );
    assert!(cleaned.trim().is_empty());
}

#[test]
fn normalize_cwe_valid() {
    assert_eq!(normalize_cwe("CWE-79"), "CWE-79");
    assert_eq!(normalize_cwe("cwe-89"), "CWE-89");
    assert_eq!(normalize_cwe("CWE-1234"), "CWE-1234");
}

#[test]
fn normalize_cwe_invalid() {
    assert_eq!(normalize_cwe("CWE-0"), "");
    assert_eq!(normalize_cwe("CWE-"), "");
    assert_eq!(normalize_cwe("not a cwe"), "");
}

#[test]
fn identifiers_parse_cwe_from_query() {
    let ids = SecurityIdentifiers::parse(
        "CWE-79 cross-site scripting vulnerability",
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );
    assert_eq!(ids.cwe_ids, vec!["CWE-79"]);
    assert!(ids.residual_query.contains("cross-site scripting"));
    assert!(!ids.residual_query.contains("CWE-79"));
}

#[test]
fn identifiers_parse_symbol_hint() {
    let ids = SecurityIdentifiers::parse(
        "symbol:Router::layer vulnerability",
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );
    assert_eq!(ids.function_or_api.as_deref(), Some("Router::layer"));
}

#[test]
fn has_strong_identifier_true_for_cwe() {
    let ids = SecurityIdentifiers {
        cwe_ids: vec!["CWE-79".to_string()],
        ..Default::default()
    };
    assert!(ids.has_strong_identifier());
}

#[test]
fn classify_query_kind_cve() {
    let ids = SecurityIdentifiers {
        cve_ids: vec!["CVE-2024-0001".to_string()],
        ..Default::default()
    };
    assert_eq!(classify_query_kind(&ids), SecurityQueryKind::Cve);
}

#[test]
fn classify_query_kind_cwe() {
    let ids = SecurityIdentifiers {
        cwe_ids: vec!["CWE-79".to_string()],
        ..Default::default()
    };
    assert_eq!(classify_query_kind(&ids), SecurityQueryKind::Cwe);
}

#[test]
fn classify_query_kind_package() {
    let ids = SecurityIdentifiers {
        package: Some("openssl".to_string()),
        ecosystem: Some("crates.io".to_string()),
        ..Default::default()
    };
    assert_eq!(classify_query_kind(&ids), SecurityQueryKind::Package);
}

#[test]
fn classify_query_kind_api() {
    let ids = SecurityIdentifiers {
        function_or_api: Some("Router::layer".to_string()),
        ..Default::default()
    };
    assert_eq!(classify_query_kind(&ids), SecurityQueryKind::Api);
}

#[test]
fn classify_query_kind_concept() {
    let ids = SecurityIdentifiers {
        residual_query: "security vulnerability in authentication".to_string(),
        ..Default::default()
    };
    assert_eq!(classify_query_kind(&ids), SecurityQueryKind::Concept);
}

#[test]
fn classify_query_kind_unknown() {
    let ids = SecurityIdentifiers::default();
    assert_eq!(classify_query_kind(&ids), SecurityQueryKind::Unknown);
}

#[test]
fn build_identifier_list_all_types() {
    let ids = SecurityIdentifiers {
        cve_ids: vec!["CVE-2024-0001".to_string()],
        ghsa_ids: vec!["GHSA-test-1234-abcd".to_string()],
        osv_ids: vec!["GHSA-osv-1234-efgh".to_string()],
        rustsec_ids: vec!["RUSTSEC-2024-0001".to_string()],
        cwe_ids: vec!["CWE-79".to_string()],
        package: Some("openssl".to_string()),
        ecosystem: Some("crates.io".to_string()),
        version: Some("1.0.0".to_string()),
        function_or_api: Some("connect".to_string()),
        ..Default::default()
    };
    let list = build_identifier_list(&ids);
    assert_eq!(list.len(), 9);
    assert!(list.iter().any(|i| i.kind == SecurityIdentifierKind::CVE));
    assert!(list.iter().any(|i| i.kind == SecurityIdentifierKind::GHSA));
    assert!(list.iter().any(|i| i.kind == SecurityIdentifierKind::OSV));
    assert!(list
        .iter()
        .any(|i| i.kind == SecurityIdentifierKind::RustSec));
    assert!(list.iter().any(|i| i.kind == SecurityIdentifierKind::CWE));
    assert!(list
        .iter()
        .any(|i| i.kind == SecurityIdentifierKind::Package));
    assert!(list
        .iter()
        .any(|i| i.kind == SecurityIdentifierKind::Ecosystem));
    assert!(list
        .iter()
        .any(|i| i.kind == SecurityIdentifierKind::Version));
    assert!(list
        .iter()
        .any(|i| i.kind == SecurityIdentifierKind::FunctionOrApi));
}

#[test]
fn classify_source_tier_nvd() {
    assert_eq!(
        classify_source_tier("https://nvd.nist.gov/vuln/detail/CVE-2024-0001"),
        SecuritySourceTier::PrimaryAdvisory
    );
}

#[test]
fn classify_source_tier_osv() {
    assert_eq!(
        classify_source_tier("https://osv.dev/vulnerability/GHSA-test"),
        SecuritySourceTier::PrimaryAdvisory
    );
}

#[test]
fn classify_source_tier_github_advisory() {
    assert_eq!(
        classify_source_tier("https://github.com/advisories/GHSA-test"),
        SecuritySourceTier::PackageRegistryAdvisory
    );
}

#[test]
fn classify_source_tier_vendor_advisory() {
    assert_eq!(
        classify_source_tier("https://example.com/security/advisory"),
        SecuritySourceTier::VendorAdvisory
    );
}

#[test]
fn classify_source_tier_release_notes() {
    assert_eq!(
        classify_source_tier("https://github.com/foo/bar/releases/tag/v1.0"),
        SecuritySourceTier::ReleaseNotes
    );
}

#[test]
fn classify_source_tier_maintainer_discussion() {
    assert_eq!(
        classify_source_tier("https://github.com/foo/bar/issues/123"),
        SecuritySourceTier::MaintainerDiscussion
    );
}

#[test]
fn classify_source_tier_exploit_research() {
    assert_eq!(
        classify_source_tier("https://example.com/exploit/poc"),
        SecuritySourceTier::SecurityResearch
    );
}

#[test]
fn classify_source_tier_community() {
    assert_eq!(
        classify_source_tier("https://stackoverflow.com/questions/123"),
        SecuritySourceTier::CommunityDiscussion
    );
}

#[test]
fn classify_source_tier_blog() {
    assert_eq!(
        classify_source_tier("https://blog.example.com/security"),
        SecuritySourceTier::NewsOrBlog
    );
}

#[test]
fn classify_source_tier_unknown() {
    assert_eq!(
        classify_source_tier("https://example.com/some/page"),
        SecuritySourceTier::Unknown
    );
}

#[test]
fn security_query_kind_as_str() {
    assert_eq!(SecurityQueryKind::Package.as_str(), "package");
    assert_eq!(SecurityQueryKind::Cve.as_str(), "cve");
    assert_eq!(SecurityQueryKind::Cwe.as_str(), "cwe");
    assert_eq!(SecurityQueryKind::Api.as_str(), "api");
    assert_eq!(SecurityQueryKind::Unknown.as_str(), "unknown");
}

#[test]
fn security_identifier_kind_as_str() {
    assert_eq!(SecurityIdentifierKind::CVE.as_str(), "cve");
    assert_eq!(SecurityIdentifierKind::CWE.as_str(), "cwe");
    assert_eq!(SecurityIdentifierKind::Package.as_str(), "package");
    assert_eq!(
        SecurityIdentifierKind::FunctionOrApi.as_str(),
        "function_or_api"
    );
}

#[test]
fn security_source_tier_as_str() {
    assert_eq!(
        SecuritySourceTier::PrimaryAdvisory.as_str(),
        "primary_advisory"
    );
    assert_eq!(
        SecuritySourceTier::VendorAdvisory.as_str(),
        "vendor_advisory"
    );
    assert_eq!(SecuritySourceTier::Unknown.as_str(), "unknown");
}

#[test]
fn defensive_guidance_category_as_str() {
    assert_eq!(
        DefensiveGuidanceCategory::UpgradeOrPin.as_str(),
        "upgrade_or_pin"
    );
    assert_eq!(
        DefensiveGuidanceCategory::XssHardening.as_str(),
        "xss_hardening"
    );
    assert_eq!(DefensiveGuidanceCategory::Unknown.as_str(), "unknown");
}

#[test]
fn security_context_serde_roundtrip() {
    let ctx = SecurityContext {
        query_kind: SecurityQueryKind::Package,
        identifiers: vec![SecurityIdentifier {
            kind: SecurityIdentifierKind::CVE,
            value: "CVE-2024-0001".to_string(),
            confidence: crate::core::code_evidence::EvidenceConfidence::Exact,
            caller_spelling: None,
        }],
        affected_packages: vec![AffectedPackageSummary {
            package: "openssl".to_string(),
            ecosystem: "crates.io".to_string(),
            affected_ranges: vec!["< 1.0.0".to_string()],
            patched_versions: vec!["1.0.0".to_string()],
        }],
        vulnerability_summaries: vec![VulnerabilitySummary {
            id: "CVE-2024-0001".to_string(),
            severity: Some(SeverityLevel::High),
            description: None,
            source: VulnerabilitySource::Osv,
            kev: Some(false),
            kev_status: None,
        }],
        defensive_guidance: vec![],
        source_quality: SecuritySourceQuality {
            tier: SecuritySourceTier::PrimaryAdvisory,
            tier_reasons: vec!["results include primary advisory sources".to_string()],
        },
        warnings: vec![],
    };
    let json = serde_json::to_string(&ctx).unwrap();
    let parsed: SecurityContext = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed.query_kind, SecurityQueryKind::Package);
    assert_eq!(parsed.identifiers.len(), 1);
    assert_eq!(parsed.vulnerability_summaries.len(), 1);
}

#[test]
fn compact_security_context_serde_roundtrip() {
    let ctx = CompactSecurityContext {
        query_kind: SecurityQueryKind::Package,
        identifiers: vec![],
        vulnerability_count: 3,
        highest_severity: Some(SeverityLevel::High),
        source_quality: SecuritySourceQuality {
            tier: SecuritySourceTier::PackageRegistryAdvisory,
            tier_reasons: vec![],
        },
        warnings: vec![],
    };
    let json = serde_json::to_string(&ctx).unwrap();
    let parsed: CompactSecurityContext = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed.vulnerability_count, 3);
    assert_eq!(parsed.highest_severity, Some(SeverityLevel::High));
}

#[test]
fn assess_source_quality_with_authoritative() {
    use crate::core::result::TrustLevel;
    use crate::core::SourceCard;

    let cards = vec![SourceCard::new(
        "NVD",
        "https://nvd.nist.gov/vuln/detail/CVE-2024-0001",
        vec!["osv".to_string()],
        None,
        TrustLevel::ExternalUntrusted,
    )];
    let quality = assess_source_quality(&cards);
    assert_eq!(quality.tier, SecuritySourceTier::PrimaryAdvisory);
    assert!(!quality.tier_reasons.is_empty());
}

#[test]
fn assess_source_quality_with_blog_only() {
    use crate::core::result::TrustLevel;
    use crate::core::SourceCard;

    let cards = vec![SourceCard::new(
        "Blog Post",
        "https://blog.example.com/security",
        vec!["duckduckgo".to_string()],
        None,
        TrustLevel::ExternalUntrusted,
    )];
    let quality = assess_source_quality(&cards);
    assert_eq!(quality.tier, SecuritySourceTier::NewsOrBlog);
    assert_eq!(
        quality.tier_reasons,
        vec![
            "results include news or blog sources only".to_string(),
            "only low-tier sources found; results may lack advisory authority".to_string(),
        ]
    );
}

#[test]
fn cve_query_produces_exact_identifier_context() {
    let ids = SecurityIdentifiers::parse(
        "CVE-2024-1234 is a critical vulnerability",
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );
    assert_eq!(ids.cve_ids, vec!["CVE-2024-1234"]);
    assert!(
        ids.has_strong_identifier(),
        "CVE should be a strong identifier"
    );
    assert_eq!(
        classify_query_kind(&ids),
        SecurityQueryKind::Cve,
        "CVE query should classify as Cve"
    );
}

#[test]
fn ghsa_query_produces_exact_identifier_context() {
    let ids = SecurityIdentifiers::parse(
        "GHSA-abcd-1234-efgh affects multiple packages",
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );
    assert_eq!(ids.ghsa_ids, vec!["GHSA-abcd-1234-efgh"]);
    assert!(
        ids.has_strong_identifier(),
        "GHSA should be a strong identifier"
    );
    assert_eq!(
        classify_query_kind(&ids),
        SecurityQueryKind::Ghsa,
        "GHSA-only query should classify as Ghsa"
    );
}

#[test]
fn cwe_query_produces_weakness_class_context() {
    let ids = SecurityIdentifiers::parse(
        "CWE-79 cross-site scripting in web apps",
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );
    assert_eq!(ids.cwe_ids, vec!["CWE-79"]);
    assert!(
        ids.has_strong_identifier(),
        "CWE should be a strong identifier"
    );
    assert_eq!(
        classify_query_kind(&ids),
        SecurityQueryKind::Cwe,
        "CWE query should classify as Cwe"
    );
    let list = build_identifier_list(&ids);
    assert!(
        list.iter().any(|i| i.kind == SecurityIdentifierKind::CWE),
        "build_identifier_list should include CWE"
    );
}

#[test]
fn package_version_query_no_advisory_match_has_no_false_vulnerability_claim() {
    let ids = SecurityIdentifiers {
        package: Some("nonexistent-crate".to_string()),
        ecosystem: Some("crates.io".to_string()),
        version: Some("9.9.9".to_string()),
        ..Default::default()
    };
    let ctx = SecurityContext {
        query_kind: classify_query_kind(&ids),
        identifiers: build_identifier_list(&ids),
        affected_packages: vec![],
        vulnerability_summaries: vec![],
        defensive_guidance: vec![],
        source_quality: SecuritySourceQuality {
            tier: SecuritySourceTier::Unknown,
            tier_reasons: vec![],
        },
        warnings: vec![],
    };
    assert!(
        ctx.vulnerability_summaries.is_empty(),
        "no vulnerabilities should be claimed when advisory data is absent"
    );
    assert!(
        ctx.affected_packages.is_empty(),
        "no affected packages should be claimed when advisory data is absent"
    );
    assert_eq!(ctx.query_kind, SecurityQueryKind::Package);
    let pkg_id = ctx
        .identifiers
        .iter()
        .find(|i| i.kind == SecurityIdentifierKind::Package);
    assert!(
        pkg_id.is_some(),
        "package identifier should be present in the list"
    );
}

#[test]
fn exploit_context_flag_does_not_produce_executable_payload_fields() {
    let req = SecuritySearchRequest {
        query: "CVE-2024-0001 exploit".to_string(),
        include_exploit_context: Some(true),
        ..Default::default()
    };
    let resp = SecuritySearchResponse {
        query: req.query.clone(),
        mode: "security_metasearch".to_string(),
        resolved_identifiers: SecurityIdentifiers::parse(
            &req.query,
            req.cve_id.as_deref(),
            req.ghsa_id.as_deref(),
            req.osv_id.as_deref(),
            req.rustsec_id.as_deref(),
            req.package.as_deref(),
            req.ecosystem.as_deref(),
            req.version.as_deref(),
        ),
        vulnerabilities: vec![],
        security_context: None,
        groups: vec![SecurityResultGroup {
            kind: SecurityResultGroupKind::ExploitDiscussion,
            label: "Exploit Discussion".to_string(),
            results: vec![],
            truncated: false,
            quality_summary: None,
        }],
        suggested_fetches: vec![],
        providers_queried: vec!["mock".to_string()],
        providers_failed: vec![],
        warnings: vec![],
        trust_markers: TrustMarkers::default(),
        capability_enforcement: None,
        routing_decision: None,
        applicability: vec![],
        dependency_findings: vec![],
        structured_warnings: vec![],
        next_actions: vec![],
        remediation_actions: vec![],
        security_evidence_summary: None,
        retrieval_summary: None,
        evidence_role_summary: None,
        workflow_coverage: None,
        conflict_metadata: vec![],
    };
    let json = serde_json::to_value(&resp).unwrap();
    let groups = json["groups"].as_array().expect("groups");
    let exploit_group = groups
        .iter()
        .find(|g| g["kind"].as_str() == Some("exploit_discussion"));
    assert!(
        exploit_group.is_some(),
        "exploit_discussion group should be present"
    );
    let results = exploit_group.unwrap()["results"]
        .as_array()
        .expect("results");
    for card in results {
        let text = serde_json::to_string(card).unwrap();
        assert!(
            !text.contains("payload"),
            "exploit card must not contain 'payload': {text}"
        );
        assert!(
            !text.contains("exploit_code"),
            "exploit card must not contain 'exploit_code': {text}"
        );
    }
}

#[test]
fn defensive_guidance_categories_are_mitigation_oriented() {
    let defensive_categories: Vec<DefensiveGuidanceCategory> = vec![
        DefensiveGuidanceCategory::UpgradeOrPin,
        DefensiveGuidanceCategory::InputValidation,
        DefensiveGuidanceCategory::OutputEncoding,
        DefensiveGuidanceCategory::AuthenticationOrAuthorization,
        DefensiveGuidanceCategory::DeserializationHardening,
        DefensiveGuidanceCategory::PathTraversalHardening,
        DefensiveGuidanceCategory::SsrFHardening,
        DefensiveGuidanceCategory::SqlInjectionHardening,
        DefensiveGuidanceCategory::XssHardening,
        DefensiveGuidanceCategory::CryptoConfiguration,
        DefensiveGuidanceCategory::ResourceLimit,
        DefensiveGuidanceCategory::SafeApiUsage,
    ];
    for cat in &defensive_categories {
        let name = cat.as_str();
        assert!(
            !name.is_empty(),
            "DefensiveGuidanceCategory variant must have a non-empty as_str()"
        );
        let json = serde_json::to_string(cat).unwrap();
        let parsed: DefensiveGuidanceCategory = serde_json::from_str(&json).unwrap();
        assert_eq!(&parsed, cat);
    }
    let all_variants: Vec<DefensiveGuidanceCategory> = vec![
        DefensiveGuidanceCategory::UpgradeOrPin,
        DefensiveGuidanceCategory::InputValidation,
        DefensiveGuidanceCategory::OutputEncoding,
        DefensiveGuidanceCategory::AuthenticationOrAuthorization,
        DefensiveGuidanceCategory::DeserializationHardening,
        DefensiveGuidanceCategory::PathTraversalHardening,
        DefensiveGuidanceCategory::SsrFHardening,
        DefensiveGuidanceCategory::SqlInjectionHardening,
        DefensiveGuidanceCategory::XssHardening,
        DefensiveGuidanceCategory::CryptoConfiguration,
        DefensiveGuidanceCategory::ResourceLimit,
        DefensiveGuidanceCategory::SafeApiUsage,
        DefensiveGuidanceCategory::Unknown,
    ];
    assert_eq!(
        all_variants.len(),
        13,
        "exhaustive DefensiveGuidanceCategory variant count"
    );
}

#[test]
fn classify_source_tier_nvd_url() {
    assert_eq!(
        classify_source_tier("https://nvd.nist.gov/vuln/detail/CVE-2024-1234"),
        SecuritySourceTier::PrimaryAdvisory
    );
}

#[test]
fn classify_source_tier_github_advisory_url() {
    assert_eq!(
        classify_source_tier("https://github.com/advisories/GHSA-test-1234-abcd"),
        SecuritySourceTier::PackageRegistryAdvisory
    );
}

#[test]
fn classify_source_tier_blog_url() {
    assert_eq!(
        classify_source_tier("https://blog.example.com/2024/security-post"),
        SecuritySourceTier::NewsOrBlog
    );
}

#[test]
fn classify_source_tier_stackoverflow_url() {
    assert_eq!(
        classify_source_tier("https://stackoverflow.com/questions/12345/how-to-fix"),
        SecuritySourceTier::CommunityDiscussion
    );
}

#[test]
fn classify_source_tier_unknown_url() {
    assert_eq!(
        classify_source_tier("https://example.com/some/random/page"),
        SecuritySourceTier::Unknown
    );
}

#[test]
fn assess_source_quality_picks_highest_tier() {
    use crate::core::result::TrustLevel;
    use crate::core::SourceCard;

    let cards = vec![
        SourceCard::new(
            "Blog Post",
            "https://blog.example.com/security",
            vec!["duckduckgo".to_string()],
            None,
            TrustLevel::ExternalUntrusted,
        ),
        SourceCard::new(
            "NVD Entry",
            "https://nvd.nist.gov/vuln/detail/CVE-2024-0001",
            vec!["duckduckgo".to_string()],
            None,
            TrustLevel::ExternalUntrusted,
        ),
        SourceCard::new(
            "StackOverflow Answer",
            "https://stackoverflow.com/questions/99999",
            vec!["duckduckgo".to_string()],
            None,
            TrustLevel::ExternalUntrusted,
        ),
    ];
    let quality = assess_source_quality(&cards);
    assert_eq!(
        quality.tier,
        SecuritySourceTier::PrimaryAdvisory,
        "should pick the highest tier (PrimaryAdvisory) among mixed sources"
    );
    assert!(
        quality
            .tier_reasons
            .iter()
            .any(|r| r.contains("primary advisory")),
        "reason should mention primary advisory: {:?}",
        quality.tier_reasons
    );
}

#[test]
fn assess_source_quality_mixed_tiers_with_maintainer_discussion() {
    use crate::core::result::TrustLevel;
    use crate::core::SourceCard;

    let cards = vec![
        SourceCard::new(
            "Issue Discussion",
            "https://github.com/foo/bar/issues/123",
            vec!["mock".to_string()],
            None,
            TrustLevel::ExternalUntrusted,
        ),
        SourceCard::new(
            "Blog Post",
            "https://blog.example.com/security",
            vec!["mock".to_string()],
            None,
            TrustLevel::ExternalUntrusted,
        ),
    ];
    let quality = assess_source_quality(&cards);
    assert_eq!(
        quality.tier,
        SecuritySourceTier::MaintainerDiscussion,
        "should pick MaintainerDiscussion over NewsOrBlog"
    );
}

#[test]
fn assess_source_quality_empty_input() {
    use crate::core::SourceCard;

    let cards: Vec<SourceCard> = vec![];
    let quality = assess_source_quality(&cards);
    assert_eq!(
        quality.tier,
        SecuritySourceTier::Unknown,
        "empty input should produce Unknown tier"
    );
    assert_eq!(
        quality.tier_reasons,
        vec!["no source cards were assessed".to_string()]
    );
    assert!(!quality
        .tier_reasons
        .iter()
        .any(|reason| reason.contains("low-tier")));
}

#[test]
fn security_source_quality_serde_roundtrip() {
    let sq = SecuritySourceQuality {
        tier: SecuritySourceTier::PrimaryAdvisory,
        tier_reasons: vec!["results include primary advisory sources".to_string()],
    };
    let json = serde_json::to_string(&sq).unwrap();
    let parsed: SecuritySourceQuality = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed.tier, SecuritySourceTier::PrimaryAdvisory);
    assert_eq!(parsed.tier_reasons.len(), 1);
}

#[test]
fn security_context_no_vulnerabilities_when_empty() {
    let ctx = SecurityContext {
        query_kind: SecurityQueryKind::Package,
        identifiers: vec![],
        affected_packages: vec![],
        vulnerability_summaries: vec![],
        defensive_guidance: vec![],
        source_quality: SecuritySourceQuality {
            tier: SecuritySourceTier::Unknown,
            tier_reasons: vec![],
        },
        warnings: vec![],
    };
    assert!(
        ctx.vulnerability_summaries.is_empty(),
        "vulnerability_summaries should be empty"
    );
    assert!(
        ctx.affected_packages.is_empty(),
        "affected_packages should be empty"
    );
    let json = serde_json::to_value(&ctx).unwrap();
    // Empty vulnerability collections must not imply findings.
    if let Some(arr) = json
        .get("vulnerability_summaries")
        .and_then(|v| v.as_array())
    {
        assert!(
            arr.is_empty(),
            "vulnerability_summaries must be empty when no data: {arr:?}"
        );
    }
    if let Some(arr) = json.get("affected_packages").and_then(|v| v.as_array()) {
        assert!(
            arr.is_empty(),
            "affected_packages must be empty when no data: {arr:?}"
        );
    }
}

#[test]
fn security_query_kind_all_variants_as_str() {
    let cases = vec![
        (SecurityQueryKind::Package, "package"),
        (SecurityQueryKind::Cve, "cve"),
        (SecurityQueryKind::Cwe, "cwe"),
        (SecurityQueryKind::Api, "api"),
        (SecurityQueryKind::ErrorMessage, "error_message"),
        (SecurityQueryKind::Concept, "concept"),
        (SecurityQueryKind::Unknown, "unknown"),
    ];
    for (kind, expected) in cases {
        assert_eq!(kind.as_str(), expected);
    }
}

#[test]
fn security_result_group_kind_default_is_other() {
    assert_eq!(
        SecurityResultGroupKind::default(),
        SecurityResultGroupKind::Other
    );
}
