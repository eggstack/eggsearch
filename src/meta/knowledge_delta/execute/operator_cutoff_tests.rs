use super::*;

fn operator_unknown(
) -> std::collections::BTreeMap<String, crate::core::knowledge_delta::OperatorCutoff> {
    let mut operator = std::collections::BTreeMap::new();
    operator.insert(
        "unknown-precision-model".to_string(),
        crate::core::knowledge_delta::OperatorCutoff {
            date: String::new(),
            precision: "unknown".to_string(),
            source: "trial operator unknown".to_string(),
            verified_at: Some("2026-12-16".to_string()),
        },
    );
    operator
}

fn resolved_operator_unknown() -> ResolvedCutoff {
    resolve_cutoff_with_facts(
        Some("unknown-precision-model"),
        None,
        &operator_unknown(),
        bundled_cutoff_snapshot(),
        CutoffPolicy::UpperBound,
        |_candidate, _folded| None,
    )
    .expect("operator unknown-precision cutoff resolves")
}

#[test]
fn an_operator_unknown_precision_cutoff_resolves_with_operator_provenance() {
    let resolved = resolved_operator_unknown();
    assert_eq!(
        resolved.origin,
        crate::core::knowledge_delta::CutoffOrigin::Operator
    );
    assert_eq!(resolved.date.precision, DatePrecision::Unknown);
    assert_eq!(resolved.date.year, 0);
    assert_eq!(resolved.date.month, None);
    assert_eq!(resolved.date.day, None);
    assert_eq!(resolved.date.normalized(), None);
    assert_eq!(resolved.source, "trial operator unknown");
    assert_eq!(resolved.source_url, None);
    assert_eq!(resolved.verified_at.as_deref(), Some("2026-12-16"));
    assert_eq!(resolved.reason, None);
    assert_eq!(
        resolved.basis,
        crate::core::knowledge_delta::CutoffBasis::Published
    );
    assert_eq!(
        resolved.confidence,
        crate::core::knowledge_delta::CutoffConfidence::Unknown
    );
    assert!(resolved.derivation.is_none());
}

#[test]
fn an_operator_unknown_cutoff_reports_operator_disposition_and_provenance() {
    let resolved = resolved_operator_unknown();
    let resolution = model_resolution(
        Some("unknown-precision-model"),
        Some(&resolved),
        CutoffPolicy::UpperBound,
    );
    assert_eq!(resolution["status"], "unknown");
    assert_eq!(resolution["model_id"], serde_json::Value::Null);
    assert_eq!(resolution["supplied_model_id"], "unknown-precision-model");
    assert_eq!(
        resolution["cutoff_disposition"],
        "operator_declared_unknown"
    );
    assert_eq!(resolution["origin"], "operator");
    assert_eq!(resolution["source"], "trial operator unknown");
    assert_eq!(resolution["verified_at"], "2026-12-16");
    assert_eq!(resolution["precision"], "unknown");
    assert_eq!(resolution["provider_official"], false);
    assert_eq!(resolution["reason"], serde_json::Value::Null);
    assert!(resolution.get("cutoff_date").is_none());
    assert_eq!(resolution["cutoff_basis"], "published");
    assert_eq!(resolution["confidence"], "unknown");
}

#[test]
fn an_operator_unknown_cutoff_keeps_published_only_suppression() {
    let resolved = resolved_operator_unknown();
    let resolution = model_resolution(
        Some("unknown-precision-model"),
        Some(&resolved),
        CutoffPolicy::PublishedOnly,
    );
    assert_eq!(resolution["status"], "unknown");
    assert_eq!(
        resolution["cutoff_disposition"],
        "operator_declared_unknown"
    );
    assert_eq!(resolution["origin"], "operator");
    assert_eq!(resolution["source"], "trial operator unknown");
    assert_eq!(resolution["verified_at"], "2026-12-16");
    assert!(resolution.get("cutoff_date").is_none());
    assert!(resolution.get("cutoff_basis").is_none());
    assert!(resolution.get("confidence").is_none());
}

#[test]
fn operator_unknown_cutoff_warning_says_the_operator_declared_it() {
    let resolved = resolved_operator_unknown();
    let warning =
        cutoff_unverifiable_warning(Some(&resolved), &[], true).expect("operator warning");
    assert_eq!(
        warning,
        "knowledge_brief_cutoff_unverifiable_no_timestamp_providers: the operator declared an unknown cutoff (origin: operator) and no selected provider advertises result_timestamps, so no date was compared"
    );
    assert!(!warning.contains("caller declared"));
    let empty = empty_state_warning(
        EmptyStateReason::NoCutoffResolved,
        Some(&resolved),
        "open",
        "",
        false,
        None,
    );
    assert_eq!(
        empty,
        concat!(
            "knowledge_brief_no_cutoff_resolved: the operator declared a cutoff with ",
            "precision: unknown, so the declaration carried no date and no date was ",
            "compared; the absence of a delta is not evidence of no developments"
        )
    );
    assert!(!empty.contains("caller declared"));
    assert!(!empty.contains("pass cutoff_override"));
}

#[test]
fn caller_unknown_cutoff_warning_keeps_caller_wording() {
    let caller = crate::core::knowledge_delta::parse_caller_override(
        &crate::core::knowledge_delta::CutoffOverrideInput {
            date: String::new(),
            precision: "unknown".to_string(),
            source: "trial".to_string(),
            reason: "caller supplied".to_string(),
        },
    )
    .expect("caller override");
    let warning = cutoff_unverifiable_warning(Some(&caller), &[], true).expect("caller warning");
    assert!(warning.contains("the caller declared an unknown cutoff (origin: caller_override)"));
    assert!(!warning.contains("the operator declared"));
    let empty = empty_state_warning(
        EmptyStateReason::NoCutoffResolved,
        Some(&caller),
        "open",
        "",
        false,
        None,
    );
    assert!(empty.contains("the caller declared a cutoff with precision: unknown"));
    assert!(!empty.contains("the operator declared"));
}
