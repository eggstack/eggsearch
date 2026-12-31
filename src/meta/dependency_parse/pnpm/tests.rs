use super::*;
use crate::core::security_applicability::ParseStatus;

const V6: &str = "lockfileVersion: '6.0'\n\npackages:\n\n  /lodash@4.17.21:\n    resolution: {integrity: sha512-x}\n    dev: false\n\n  /@babel/core@7.20.12:\n    resolution: {integrity: sha512-y}\n    dev: true\n\nimporters:\n\n  .:\n    dependencies:\n      lodash:\n        specifier: ^4.17.21\n        version: 4.17.21\n";

#[test]
fn v6_direct_matching_requires_exact_version_and_extracts_integrity() {
    let content = "lockfileVersion: '6.0'\n\npackages:\n\n  /lodash@4.17.21:\n    resolution: {integrity: sha512-x, tarball: https://example.com/lodash.tgz}\n    dev: false\n\n  /lodash@3.0.0:\n    resolution: {tarball: https://example.com/old.tgz, integrity: sha512-y}\n\nimporters:\n\n  .:\n    dependencies:\n      lodash:\n        specifier: ^4.17.21\n        version: 4.17.21\n";
    let report = parse_pnpm_lock(content, "pnpm-lock.yaml");
    assert_eq!(report.status, ParseStatus::Complete);
    let direct = report
        .findings
        .iter()
        .find(|f| f.package == "lodash" && f.exact_version() == Some("4.17.21"))
        .unwrap();
    assert_eq!(direct.relation, Some(DependencyRelation::Direct));
    assert_eq!(direct.version_requirement.as_deref(), Some("^4.17.21"));
    assert_eq!(direct.integrity_hash.as_deref(), Some("sha512-x"));
    let other = report
        .findings
        .iter()
        .find(|f| f.package == "lodash" && f.exact_version() == Some("3.0.0"))
        .unwrap();
    assert_eq!(other.relation, Some(DependencyRelation::Transitive));
    assert_eq!(other.version_requirement, None);
    assert_eq!(other.integrity_hash.as_deref(), Some("sha512-y"));
}

#[test]
fn v6_scoped_and_direct_marking() {
    let report = parse_pnpm_lock(V6, "pnpm-lock.yaml");
    assert_eq!(report.status, ParseStatus::Complete);
    assert_eq!(report.findings.len(), 2);
    let lodash = report
        .findings
        .iter()
        .find(|f| f.package == "lodash")
        .unwrap();
    assert_eq!(lodash.exact_version(), Some("4.17.21"));
    assert_eq!(lodash.relation, Some(DependencyRelation::Direct));
    assert_eq!(lodash.version_requirement.as_deref(), Some("^4.17.21"));
    let core = report
        .findings
        .iter()
        .find(|f| f.package == "@babel/core")
        .unwrap();
    assert_eq!(core.target_context.as_deref(), Some("dev"));
    assert!(report.findings.iter().all(|f| !f.package.contains('(')
        && !f.package.contains('\'')
        && !f.package.contains('"')));
}
