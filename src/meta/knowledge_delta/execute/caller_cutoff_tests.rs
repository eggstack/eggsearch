use super::*;

fn caller_override(date: &str, precision: &str) -> ResolvedCutoff {
    crate::core::knowledge_delta::parse_caller_override(
        &crate::core::knowledge_delta::CutoffOverrideInput {
            date: date.to_string(),
            precision: precision.to_string(),
            source: "trial".to_string(),
            reason: "caller supplied".to_string(),
        },
    )
    .expect("override")
}

#[test]
fn an_undated_caller_override_reports_no_resolved_date() {
    let cutoff = caller_override("", "unknown");
    let resolution = model_resolution(None, Some(&cutoff), CutoffPolicy::UpperBound);
    assert_eq!(resolution["status"], "unknown");
    assert_eq!(resolution["cutoff_disposition"], "caller_declared_unknown");
    assert_eq!(resolution["origin"], "caller_override");
    assert_eq!(resolution["precision"], "unknown");
    assert_eq!(resolution["provider_official"], false);
    assert_eq!(resolution["confidence"], "unknown");
    assert_eq!(resolution["cutoff_basis"], "caller_override");
    assert_eq!(resolution["reason"], "caller supplied");
    assert_eq!(resolution["source"], "trial");
    assert!(resolution.get("cutoff_date").is_none());
}

#[test]
fn an_undated_caller_override_keeps_published_only_suppression() {
    let cutoff = caller_override("", "unknown");
    let resolution = model_resolution(None, Some(&cutoff), CutoffPolicy::PublishedOnly);
    assert_eq!(resolution["status"], "unknown");
    assert_eq!(resolution["cutoff_disposition"], "caller_declared_unknown");
    assert!(resolution.get("cutoff_date").is_none());
    assert!(resolution.get("cutoff_basis").is_none());
    assert!(resolution.get("confidence").is_none());
}

#[test]
fn a_known_caller_override_still_resolves_its_date() {
    let cutoff = caller_override("2025-06-01", "day");
    let resolution = model_resolution(None, Some(&cutoff), CutoffPolicy::UpperBound);
    assert_eq!(resolution["status"], "resolved");
    assert_eq!(resolution["cutoff_date"], "2025-06-01");
    assert_eq!(resolution["precision"], "day");
    assert!(resolution.get("cutoff_disposition").is_none());
}

#[test]
fn an_undated_caller_cutoff_is_no_cutoff_resolved_on_a_live_call() {
    let cutoff = caller_override("", "unknown");
    assert_eq!(
        empty_state_reason(
            Some(&cutoff),
            &DateAccounting::default(),
            0,
            0,
            RefreshMode::Live,
            "open",
            None,
        ),
        EmptyStateReason::NoCutoffResolved
    );
}

#[test]
fn an_undated_caller_cutoff_keeps_index_disabled_on_an_index_call() {
    let cutoff = caller_override("", "unknown");
    assert_eq!(
        empty_state_reason(
            Some(&cutoff),
            &DateAccounting::default(),
            0,
            0,
            RefreshMode::Index,
            "disabled",
            None,
        ),
        EmptyStateReason::IndexDisabled
    );
}

#[test]
fn an_undated_caller_cutoff_warning_does_not_ask_for_the_override_again() {
    let cutoff = caller_override("", "unknown");
    let warning = empty_state_warning(
        EmptyStateReason::NoCutoffResolved,
        Some(&cutoff),
        "open",
        "",
        false,
        None,
    );
    assert_eq!(
        warning,
        concat!(
            "knowledge_brief_no_cutoff_resolved: the caller declared a cutoff with ",
            "precision: unknown, so the declaration carried no date and no date was ",
            "compared; the absence of a delta is not evidence of no developments"
        )
    );
    assert!(!warning.contains("pass cutoff_override"));
}

#[test]
fn a_caller_without_a_cutoff_keeps_the_existing_warning() {
    let warning = empty_state_warning(
        EmptyStateReason::NoCutoffResolved,
        None,
        "open",
        "",
        false,
        None,
    );
    assert!(warning.contains("pass cutoff_override with date, precision, source, and reason"));
}

#[test]
fn coverage_makes_no_temporal_claim_without_a_dated_cutoff() {
    assert!(no_temporal_claim(None));
    assert!(no_temporal_claim(Some(&caller_override("", "unknown"))));
    assert!(!no_temporal_claim(Some(&caller_override(
        "2025-06-01",
        "day"
    ))));
}

#[test]
fn accounting_compares_nothing_against_an_undated_cutoff() {
    let mut card = SourceCard::new(
        "Dated source",
        "https://example.invalid/dated",
        vec!["mock".to_string()],
        None,
        crate::core::TrustLevel::ExternalUntrusted,
    );
    card.metadata.published_at = Some("2025-06-01T00:00:00Z".to_string());
    let undated = account_dates(
        &[card.clone()],
        Some(&caller_override("", "unknown")),
        &Default::default(),
    );
    assert_eq!(undated.dated, 1);
    assert_eq!(undated.at_or_before_cutoff, 0);
    assert_eq!(undated.not_after_cutoff, 0);
    let compared = account_dates(
        &[card],
        Some(&caller_override("2025-06-01", "day")),
        &Default::default(),
    );
    assert_eq!(compared.at_or_before_cutoff, 1);
    assert_eq!(compared.not_after_cutoff, 1);
}
