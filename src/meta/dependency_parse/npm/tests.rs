use super::*;
use crate::core::security_applicability::ParseStatus;

#[test]
fn v1_nested_dependencies_walk_recursively() {
    let content = r#"{"lockfileVersion": 1, "dependencies": {"a": {"version": "1.0.0", "dependencies": {"b": {"version": "2.0.0"}}}}}"#;
    let report = parse_package_lock(content, "package-lock.json");
    assert_eq!(report.status, ParseStatus::Complete);
    assert_eq!(report.findings.len(), 2);
    assert!(report.findings.iter().all(|f| f.has_resolved_evidence()));
}

#[test]
fn v1_relations_mark_only_root_direct() {
    let content = r#"{"lockfileVersion": 1, "dependencies": {"a": {"version": "1.0.0", "dependencies": {"b": {"version": "2.0.0"}}}}}"#;
    let report = parse_package_lock(content, "package-lock.json");
    assert_eq!(report.status, ParseStatus::Complete);
    let a = report.findings.iter().find(|f| f.package == "a").unwrap();
    assert_eq!(a.relation, Some(DependencyRelation::Direct));
    let b = report.findings.iter().find(|f| f.package == "b").unwrap();
    assert_eq!(b.relation, Some(DependencyRelation::Transitive));
}

#[test]
fn v1_depth_truncation_emits_partial_diagnostic() {
    let mut nested = serde_json::json!({"version": "1.0.64"});
    for level in (0..61).rev() {
        nested = serde_json::json!({
            "version": format!("1.0.{level}"),
            "dependencies": {"pkg": nested}
        });
    }
    let doc = serde_json::json!({"lockfileVersion": 1, "dependencies": {"root": nested}});
    let report = parse_package_lock(&doc.to_string(), "package-lock.json");
    assert_eq!(report.status, ParseStatus::Partial);
    assert!(report
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "dependency_parse_partial"));
}

#[test]
fn nested_duplicate_copy_is_transitive() {
    let content = r#"{"lockfileVersion": 3, "packages": {"": {"dependencies": {"b": "^1.0.0"}}, "node_modules/a": {"version": "1.0.0"}, "node_modules/a/node_modules/b": {"version": "1.0.0"}}}"#;
    let report = parse_package_lock(content, "package-lock.json");
    let top = report
        .findings
        .iter()
        .find(|f| f.package == "b" && f.relation == Some(DependencyRelation::Direct));
    assert!(top.is_none());
    assert!(report
        .findings
        .iter()
        .any(|f| f.package == "b" && f.relation == Some(DependencyRelation::Transitive)));
}

#[test]
fn workspace_path_entry_uses_declared_name() {
    let content = r#"{"lockfileVersion": 3, "packages": {"": {"dependencies": {"a": "workspace:*"}}, "node_modules/a": {"link": true, "resolved": "packages/a"}, "packages/a": {"name": "a", "version": "1.0.0"}}}"#;
    let report = parse_package_lock(content, "package-lock.json");
    assert!(report.findings.iter().all(|f| f.package != "packages/a"));
    let workspace = report
        .findings
        .iter()
        .find(|f| f.package == "a" && f.version.as_deref() == Some("1.0.0"))
        .unwrap();
    assert_eq!(workspace.provenance.as_deref(), Some("workspace"));
    assert_eq!(workspace.relation, Some(DependencyRelation::Direct));
}

#[test]
fn v2_root_entry_excluded_and_direct_marked() {
    let content = r#"{"name": "app", "lockfileVersion": 3, "packages": {"": {"name": "app", "version": "1.0.0", "dependencies": {"a": "^1.0.0"}}, "node_modules/a": {"version": "1.2.3"}, "node_modules/@s/b": {"version": "2.0.0", "dev": true}}}"#;
    let report = parse_package_lock(content, "package-lock.json");
    assert_eq!(report.status, ParseStatus::Complete);
    assert_eq!(report.findings.len(), 2);
    assert!(report.findings.iter().all(|f| f.package != "app"));
    let direct = report.findings.iter().find(|f| f.package == "a").unwrap();
    assert_eq!(direct.relation, Some(DependencyRelation::Direct));
    let scoped = report
        .findings
        .iter()
        .find(|f| f.package == "@s/b")
        .unwrap();
    assert_eq!(scoped.target_context.as_deref(), Some("dev"));
}

#[test]
fn workspace_and_git_sources_keep_provenance() {
    let content = r#"{"lockfileVersion": 3, "packages": {"": {}, "node_modules/w": {"version": "1.0.0", "link": true, "resolved": "packages/w"}, "node_modules/g": {"version": "1.0.0", "resolved": "git+https://example.com/g.git#abc"}}}"#;
    let report = parse_package_lock(content, "package-lock.json");
    let workspace = report.findings.iter().find(|f| f.package == "w").unwrap();
    assert_eq!(workspace.exact_version(), None);
    assert_eq!(workspace.provenance.as_deref(), Some("workspace"));
    let git = report.findings.iter().find(|f| f.package == "g").unwrap();
    assert_eq!(git.exact_version(), Some("1.0.0"));
    assert!(git
        .provenance
        .as_deref()
        .unwrap_or("")
        .contains("example.com"));
}

#[test]
fn unsupported_future_lock_version_is_explicit() {
    let report = parse_package_lock(
        r#"{"lockfileVersion": 99, "packages": {}}"#,
        "package-lock.json",
    );
    assert_eq!(report.status, ParseStatus::Unsupported);
    let malformed = parse_package_lock("{invalid", "package-lock.json");
    assert_eq!(malformed.status, ParseStatus::Malformed);
}
