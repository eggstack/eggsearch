use super::non_registry_provenance;
use crate::core::security_applicability::DependencyReferenceKind;

#[test]
fn npm_registry_identity_requires_the_exact_registry_host() {
    assert_eq!(
        non_registry_provenance("https://registry.npmjs.org/pkg/-/pkg-1.0.0.tgz"),
        (None, None, None)
    );

    let (kind, _, provenance) =
        non_registry_provenance("https://registry.internal.example/pkg.tgz");
    assert_eq!(kind, Some(DependencyReferenceKind::Url));
    assert!(provenance.is_some());

    let (kind, _, provenance) =
        non_registry_provenance("https://registry.npmjs.org.attacker.example/pkg.tgz");
    assert_eq!(kind, Some(DependencyReferenceKind::Url));
    assert!(provenance.is_some());
}
