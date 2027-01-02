//! Security identifier parsing, normalization, and query classification.
//! See `architecture/security.md`.

use super::{
    SecurityIdentifier, SecurityIdentifierKind, SecurityIdentifiers, SecurityQueryKind, CVE_RE,
    CWE_RE, GHSA_RE, OSV_RE, RUSTSEC_RE,
};

pub(super) fn normalize_cve(raw: &str) -> String {
    let upper = raw.to_uppercase();
    CVE_RE
        .captures(&upper)
        .map(|c| c[1].to_string())
        .unwrap_or_default()
}

pub(super) fn normalize_ghsa(raw: &str) -> String {
    let upper = raw.to_uppercase();
    GHSA_RE
        .captures(&upper)
        .map(|c| canonical_advisory_id(&c[1]))
        .unwrap_or_default()
}

/// The upstream-served spelling of an advisory identifier.
///
/// OSV serves a GHSA record under the `GHSA-` prefix with a lowercase body,
/// and every other scheme is served uppercase.
pub fn canonical_advisory_id(raw: &str) -> String {
    let trimmed = raw.trim();
    let upper = trimmed.to_uppercase();
    match upper.strip_prefix("GHSA-") {
        Some(body) => format!("GHSA-{}", body.to_lowercase()),
        None => upper,
    }
}

pub(super) fn normalize_rustsec(raw: &str) -> String {
    let upper = raw.to_uppercase();
    RUSTSEC_RE
        .captures(&upper)
        .map(|c| c[1].to_string())
        .unwrap_or_default()
}

pub(super) fn normalize_ecosystem(raw: &str) -> String {
    match raw.to_ascii_lowercase().as_str() {
        "crates.io" | "crates_io" | "cratesio" | "crate" | "crates" | "cargo" | "rust" => {
            "crates.io".to_string()
        }
        "npm" | "npmjs" | "npmjs.com" | "javascript" | "node" => "npm".to_string(),
        "pypi" | "pip" | "python" => "pypi".to_string(),
        "go" | "golang" | "pkg.go.dev" | "go_modules" => "go".to_string(),
        "rubygems" | "ruby" | "gem" => "rubygems".to_string(),
        "maven" | "java" | "gradle" | "jvm" => "maven".to_string(),
        "nuget" | "dotnet" | ".net" => "nuget".to_string(),
        "packagist" | "composer" | "php" => "packagist".to_string(),
        "oci" | "docker" | "container" => "oci".to_string(),
        "github_actions" | "gh_actions" | "actions" => "github_actions".to_string(),
        other => other.to_string(),
    }
}

pub(super) fn normalize_cwe(raw: &str) -> String {
    let upper = raw.to_uppercase();
    CWE_RE
        .captures(&upper)
        .map(|c| c[1].to_string())
        .unwrap_or_default()
}

pub(super) fn normalize_osv(raw: &str) -> String {
    let trimmed = raw.trim();
    let upper = trimmed.to_uppercase();
    if OSV_RE.is_match(&upper) {
        canonical_advisory_id(trimmed)
    } else {
        String::new()
    }
}

/// Classify the query intent based on parsed identifiers.
pub fn classify_query_kind(ids: &SecurityIdentifiers) -> SecurityQueryKind {
    if !ids.cve_ids.is_empty() {
        return SecurityQueryKind::Cve;
    }
    if !ids.cwe_ids.is_empty() {
        return SecurityQueryKind::Cwe;
    }
    if ids.package.is_some() && ids.ecosystem.is_some() {
        return SecurityQueryKind::Package;
    }
    if ids.function_or_api.is_some() {
        return SecurityQueryKind::Api;
    }
    if !ids.ghsa_ids.is_empty() {
        return SecurityQueryKind::Ghsa;
    }
    if !ids.osv_ids.is_empty() {
        return SecurityQueryKind::Osv;
    }
    if !ids.rustsec_ids.is_empty() {
        return SecurityQueryKind::Rustsec;
    }
    let residual = ids.residual_query.to_lowercase();
    if residual.contains("vulnerability")
        || residual.contains("exploit")
        || residual.contains("attack")
        || residual.contains("security")
    {
        return SecurityQueryKind::Concept;
    }
    SecurityQueryKind::Unknown
}

/// Convert parsed `SecurityIdentifiers` into the normalized
/// `SecurityIdentifier` list format.
pub fn build_identifier_list(ids: &SecurityIdentifiers) -> Vec<SecurityIdentifier> {
    let mut result = Vec::new();
    for id in &ids.cve_ids {
        result.push(SecurityIdentifier {
            kind: SecurityIdentifierKind::CVE,
            value: id.clone(),
            confidence: crate::core::code_evidence::EvidenceConfidence::Exact,
            caller_spelling: distinct_caller_spelling(ids, id),
        });
    }
    for id in &ids.ghsa_ids {
        result.push(SecurityIdentifier {
            kind: SecurityIdentifierKind::GHSA,
            value: id.clone(),
            confidence: crate::core::code_evidence::EvidenceConfidence::Exact,
            caller_spelling: distinct_caller_spelling(ids, id),
        });
    }
    for id in &ids.osv_ids {
        result.push(SecurityIdentifier {
            kind: SecurityIdentifierKind::OSV,
            value: id.clone(),
            confidence: crate::core::code_evidence::EvidenceConfidence::Exact,
            caller_spelling: distinct_caller_spelling(ids, id),
        });
    }
    for id in &ids.rustsec_ids {
        result.push(SecurityIdentifier {
            kind: SecurityIdentifierKind::RustSec,
            value: id.clone(),
            confidence: crate::core::code_evidence::EvidenceConfidence::Exact,
            caller_spelling: distinct_caller_spelling(ids, id),
        });
    }
    for id in &ids.cwe_ids {
        result.push(SecurityIdentifier {
            kind: SecurityIdentifierKind::CWE,
            value: id.clone(),
            confidence: crate::core::code_evidence::EvidenceConfidence::Exact,
            caller_spelling: distinct_caller_spelling(ids, id),
        });
    }
    if let Some(ref pkg) = ids.package {
        result.push(SecurityIdentifier {
            kind: SecurityIdentifierKind::Package,
            value: pkg.clone(),
            confidence: crate::core::code_evidence::EvidenceConfidence::Strong,
            caller_spelling: None,
        });
    }
    if let Some(ref eco) = ids.ecosystem {
        result.push(SecurityIdentifier {
            kind: SecurityIdentifierKind::Ecosystem,
            value: eco.clone(),
            confidence: crate::core::code_evidence::EvidenceConfidence::Strong,
            caller_spelling: None,
        });
    }
    if let Some(ref ver) = ids.version {
        result.push(SecurityIdentifier {
            kind: SecurityIdentifierKind::Version,
            value: ver.clone(),
            confidence: crate::core::code_evidence::EvidenceConfidence::Strong,
            caller_spelling: None,
        });
    }
    if let Some(ref api) = ids.function_or_api {
        result.push(SecurityIdentifier {
            kind: SecurityIdentifierKind::FunctionOrApi,
            value: api.clone(),
            confidence: crate::core::code_evidence::EvidenceConfidence::Weak,
            caller_spelling: None,
        });
    }
    result
}

/// The caller's spelling, stripped of control characters and bounded.
pub(super) fn caller_spelling(raw: &str) -> String {
    let (cleaned, _) = crate::core::sanitize::strip_control_chars(raw.trim());
    crate::core::sanitize::bound_text(&cleaned, 128).0
}

/// The caller's spelling for a canonical identifier, when it differs from it.
pub(super) fn distinct_caller_spelling(
    ids: &SecurityIdentifiers,
    canonical: &str,
) -> Option<String> {
    ids.caller_spelling_for(canonical)
        .filter(|spelling| *spelling != canonical)
        .map(|spelling| spelling.to_string())
}
