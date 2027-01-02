use super::*;
use crate::core::knowledge_delta::resolve_cutoff;

#[test]
fn deadline_exhaustion_is_never_reported_as_a_provider_failure() {
    let deadline = retrieval_failure_message(true);
    let providers = retrieval_failure_message(false);
    assert!(deadline.contains("aggregate deadline expired"));
    assert!(!deadline.contains("every selected provider failed"));
    assert!(providers.contains("every selected provider failed"));
}

#[test]
fn a_derived_cutoff_reaches_the_failure_payload() {
    let model = "muse-spark-1.3-contributor";
    let facts = Catalog::embedded().facts(model);
    let empty: std::collections::BTreeMap<String, crate::core::knowledge_delta::OperatorCutoff> =
        std::collections::BTreeMap::new();
    let cutoff = resolve_cutoff(
        Some(model),
        None,
        &empty,
        bundled_cutoff_snapshot(),
        facts.as_ref(),
        CutoffPolicy::UpperBound,
    );
    let resolution = model_resolution(Some(model), cutoff.as_ref(), CutoffPolicy::UpperBound);
    assert_eq!(resolution["status"], "resolved");
    assert_eq!(resolution["cutoff_basis"], "derived");
    assert_eq!(resolution["cutoff_date"], "2026-09-02");
}

fn cutoff() -> ResolvedCutoff {
    ResolvedCutoff {
        date: parse_calendar_date("2024-06-01", DatePrecision::Day).expect("date"),
        source: "test".into(),
        source_url: None,
        verified_at: None,
        origin: crate::core::knowledge_delta::CutoffOrigin::CallerOverride,
        reason: Some("unit test".into()),
        basis: crate::core::knowledge_delta::CutoffBasis::Published,
        confidence: crate::core::knowledge_delta::CutoffConfidence::Unknown,
        derivation: None,
    }
}

#[test]
fn warns_only_for_a_resolved_cutoff_without_timestamp_capable_providers() {
    let cutoff = cutoff();
    let warning = cutoff_unverifiable_warning(Some(&cutoff), &[], true).expect("warning");
    assert_eq!(
        warning,
        "knowledge_brief_cutoff_unverifiable_no_timestamp_providers: cutoff resolved to 2024-06-01 (precision: day, origin: caller_override) but no selected provider advertises result_timestamps, so the dated comparison is unverified"
    );
    assert!(cutoff_unverifiable_warning(None, &[], true).is_none());
    assert!(cutoff_unverifiable_warning(Some(&cutoff), &["hn_algolia".into()], true).is_none());
    assert!(cutoff_unverifiable_warning(Some(&cutoff), &[], false).is_none());
}

fn unknown_cutoff() -> ResolvedCutoff {
    let mut cutoff = cutoff();
    cutoff.date = CalendarDate {
        year: 0,
        month: None,
        day: None,
        precision: DatePrecision::Unknown,
    };
    cutoff
}

#[test]
fn an_unknown_precision_cutoff_warns_without_a_year() {
    let warning = cutoff_unverifiable_warning(Some(&unknown_cutoff()), &[], true).expect("warning");
    assert_eq!(
        warning,
        "knowledge_brief_cutoff_unverifiable_no_timestamp_providers: the caller declared an unknown cutoff (origin: caller_override) and no selected provider advertises result_timestamps, so no date was compared"
    );
    assert!(!warning.contains("resolved to 0"));
    assert!(!warning.contains("resolved"));
    assert!(cutoff_unverifiable_warning(Some(&unknown_cutoff()), &[], false).is_none());
}

#[test]
fn a_cutoff_without_a_date_renders_no_derived_warning() {
    assert!(cutoff_derived_warning(Some(&unknown_cutoff()), CutoffPolicy::UpperBound).is_none());
}
