use std::collections::{HashMap, HashSet};

use crate::core::package::PackageEcosystem;
use crate::core::security_applicability::{
    ApplicabilityConfidence, DependencyFinding, DependencyParseReport, DependencyReferenceKind,
    DependencyRelation, DependencySource,
};

pub(crate) fn parse_package_lock(content: &str, path: &str) -> DependencyParseReport {
    let Ok(json) = serde_json::from_str::<serde_json::Value>(content) else {
        return DependencyParseReport::malformed("package-lock.json is not valid JSON");
    };
    let version = json.get("lockfileVersion");
    match version {
        Some(version) if version.as_u64() == Some(1) => {
            report_v1_dependencies(&json, path, Vec::new())
        }
        Some(version) if matches!(version.as_u64(), Some(2) | Some(3)) => {
            report_packages(&json, path)
        }
        Some(version) => {
            DependencyParseReport::unsupported(format!("unsupported npm lockfileVersion {version}"))
        }
        None => {
            if json.get("packages").and_then(|p| p.as_object()).is_some() {
                report_packages(&json, path)
            } else if json
                .get("dependencies")
                .and_then(|d| d.as_object())
                .is_some()
            {
                report_v1_dependencies(&json, path, Vec::new())
            } else {
                DependencyParseReport::unsupported("unrecognized npm lock shape")
            }
        }
    }
}

fn report_packages(json: &serde_json::Value, path: &str) -> DependencyParseReport {
    let Some(packages) = json.get("packages").and_then(|p| p.as_object()) else {
        return DependencyParseReport::partial(
            Vec::new(),
            vec![crate::core::security_applicability::ParseDiagnostic {
                code: "dependency_parse_partial".to_string(),
                message: "npm lockfileVersion 2/3 without a packages map".to_string(),
                line: None,
            }],
        );
    };
    let direct = root_direct_names(packages.get(""));
    let mut findings = Vec::new();
    for (key, entry) in packages {
        if key.is_empty() {
            continue;
        }
        if let Some(finding) = packages_entry(key, entry, &direct, path) {
            findings.push(finding);
        }
    }
    DependencyParseReport::complete(findings)
}

fn root_direct_names(root: Option<&serde_json::Value>) -> HashSet<String> {
    let mut names = HashSet::new();
    let Some(root) = root else {
        return names;
    };
    for section in ["dependencies", "devDependencies", "optionalDependencies"] {
        if let Some(deps) = root.get(section).and_then(|d| d.as_object()) {
            names.extend(deps.keys().cloned());
        }
    }
    names
}

fn packages_entry(
    key: &str,
    entry: &serde_json::Value,
    direct: &HashSet<String>,
    path: &str,
) -> Option<DependencyFinding> {
    let is_node_modules_key = key.contains("node_modules/");
    let name = if let Some((_, node_name)) = key.rsplit_once("node_modules/") {
        node_name.to_string()
    } else {
        entry
            .get("name")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or(key)
            .to_string()
    };
    if name.is_empty() || name.contains(char::is_whitespace) {
        return None;
    }
    let version = entry
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let linked = entry.get("link").and_then(|l| l.as_bool()).unwrap_or(false);
    let resolved_url = entry.get("resolved").and_then(|r| r.as_str()).unwrap_or("");
    let mut context: Vec<String> = Vec::new();
    for flag in ["dev", "optional", "peer"] {
        if entry.get(flag).and_then(|f| f.as_bool()).unwrap_or(false) {
            context.push(flag.to_string());
        }
    }
    let target_context = if context.is_empty() {
        None
    } else {
        Some(context.join(", "))
    };
    let top_level = if is_node_modules_key {
        key.strip_prefix("node_modules/")
            .is_some_and(|rest| !rest.contains("node_modules/"))
    } else {
        true
    };
    let relation = if top_level && direct.contains(&name) {
        DependencyRelation::Direct
    } else {
        DependencyRelation::Transitive
    };
    if linked || !is_node_modules_key {
        let target = if resolved_url.is_empty() {
            None
        } else {
            Some(resolved_url.to_string())
        };
        return Some(DependencyFinding {
            ecosystem: PackageEcosystem::Npm,
            package: name.to_string(),
            version: if version.is_empty() {
                None
            } else {
                Some(version.clone())
            },
            resolved_version: None,
            version_requirement: if version.is_empty() {
                None
            } else {
                Some(version)
            },
            reference_kind: Some(DependencyReferenceKind::Workspace),
            reference_value: target,
            provenance: Some("workspace".to_string()),
            target_context,
            integrity_hash: None,
            source_file: Some(path.to_string()),
            source_line: None,
            source_kind: DependencySource::LockFile,
            confidence: Some(ApplicabilityConfidence::Medium),
            relation: Some(relation),
        });
    }
    if version.is_empty() {
        return None;
    }
    let (reference_kind, reference_value, provenance) = non_registry_provenance(resolved_url);
    Some(DependencyFinding {
        ecosystem: PackageEcosystem::Npm,
        package: name.to_string(),
        version: Some(version.clone()),
        resolved_version: Some(version),
        version_requirement: None,
        reference_kind,
        reference_value,
        provenance,
        target_context,
        integrity_hash: None,
        source_file: Some(path.to_string()),
        source_line: None,
        source_kind: DependencySource::LockFile,
        confidence: Some(ApplicabilityConfidence::High),
        relation: Some(relation),
    })
}

fn non_registry_provenance(
    url: &str,
) -> (
    Option<DependencyReferenceKind>,
    Option<String>,
    Option<String>,
) {
    use DependencyReferenceKind as Kind;
    if url.is_empty() {
        return (None, None, None);
    }
    if url.starts_with("git+") || url.starts_with("git:") || url.starts_with("github:") {
        return (
            Some(Kind::Git),
            Some(url.to_string()),
            Some(format!("git: {url}")),
        );
    }
    if url.starts_with("file:") {
        return (
            Some(Kind::Path),
            Some(url.to_string()),
            Some(format!("file: {url}")),
        );
    }
    if url.starts_with("https://") || url.starts_with("http://") {
        if url::Url::parse(url)
            .ok()
            .is_some_and(|parsed| parsed.host_str() == Some("registry.npmjs.org"))
        {
            return (None, None, None);
        }
        return (
            Some(Kind::Url),
            Some(url.to_string()),
            Some(format!("registry url: {url}")),
        );
    }
    if url.starts_with("http:") && !url.contains("registry") {
        return (
            Some(Kind::Url),
            Some(url.to_string()),
            Some(format!("tarball: {url}")),
        );
    }
    (None, None, None)
}

#[cfg(test)]
mod provenance_tests;

/// Keep npm v1 nesting below serde_json's 128-container limit: each level uses two.
const V1_MAX_NESTING_DEPTH: usize = 60;

fn report_v1_dependencies(
    json: &serde_json::Value,
    path: &str,
    mut diagnostics: Vec<crate::core::security_applicability::ParseDiagnostic>,
) -> DependencyParseReport {
    let Some(top) = json.get("dependencies").and_then(|d| d.as_object()) else {
        return DependencyParseReport::partial(
            Vec::new(),
            vec![crate::core::security_applicability::ParseDiagnostic {
                code: "dependency_parse_partial".to_string(),
                message: "npm lockfileVersion 1 without a dependencies map".to_string(),
                line: None,
            }],
        );
    };
    let mut findings = Vec::new();
    let mut stack: Vec<(&serde_json::Map<String, serde_json::Value>, usize)> = vec![(top, 0)];
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut depth_truncated = false;
    while let Some((deps, depth)) = stack.pop() {
        let mut names: Vec<&String> = deps.keys().collect();
        names.sort();
        for name in names {
            let Some(entry) = deps.get(name) else {
                continue;
            };
            let version = entry.get("version").and_then(|v| v.as_str()).unwrap_or("");
            if !version.is_empty() {
                let key = format!("{name}@{version}");
                if seen.insert(key, findings.len()).is_none() {
                    let dev = entry.get("dev").and_then(|d| d.as_bool()).unwrap_or(false);
                    let resolved_url = entry.get("resolved").and_then(|r| r.as_str()).unwrap_or("");
                    let (reference_kind, reference_value, provenance) =
                        non_registry_provenance(resolved_url);
                    findings.push(DependencyFinding {
                        ecosystem: PackageEcosystem::Npm,
                        package: name.clone(),
                        version: Some(version.to_string()),
                        resolved_version: Some(version.to_string()),
                        version_requirement: None,
                        reference_kind,
                        reference_value,
                        provenance,
                        target_context: if dev { Some("dev".to_string()) } else { None },
                        integrity_hash: None,
                        source_file: Some(path.to_string()),
                        source_line: None,
                        source_kind: DependencySource::LockFile,
                        confidence: Some(ApplicabilityConfidence::High),
                        relation: Some(if depth == 0 {
                            DependencyRelation::Direct
                        } else {
                            DependencyRelation::Transitive
                        }),
                    });
                }
            }
            if let Some(nested) = entry.get("dependencies").and_then(|d| d.as_object()) {
                if !nested.is_empty() {
                    let max_depth =
                        crate::core::security_applicability::DependencyParserBudget::standard()
                            .max_nesting_depth
                            .min(V1_MAX_NESTING_DEPTH);
                    if depth < max_depth {
                        stack.push((nested, depth + 1));
                    } else {
                        depth_truncated = true;
                    }
                }
            }
        }
    }
    if depth_truncated {
        diagnostics.push(crate::core::security_applicability::ParseDiagnostic {
            code: "dependency_parse_partial".to_string(),
            message:
                "npm v1 dependency nesting exceeded maximum depth; deeper dependencies omitted"
                    .to_string(),
            line: None,
        });
    }
    if diagnostics.is_empty() {
        DependencyParseReport::complete(findings)
    } else {
        DependencyParseReport::partial(findings, diagnostics)
    }
}

#[cfg(test)]
mod tests;
