use super::*;

/// The advice a caller that never asked to retain receives.
fn advice_without_retain() -> String {
    empty_state_warning(
        EmptyStateReason::IndexNotSeeded,
        "open",
        "budget",
        false,
        None,
    )
}

/// The advice a caller that asked to retain receives.
///
/// An index refresh selects no live candidates, so the plan it carries
/// holds nothing to write and nothing to skip.
fn advice_with_retain() -> String {
    let plan = retain::RetainPlan::default();
    empty_state_warning(
        EmptyStateReason::IndexNotSeeded,
        "open",
        "budget",
        false,
        Some(&plan),
    )
}

#[test]
fn the_unseeded_advice_names_the_seeding_step_and_the_report_it_carries() {
    let advice = advice_without_retain();
    assert!(
        advice.starts_with("knowledge_brief_index_not_seeded: "),
        "the advice keeps the warning prefix: {advice}"
    );
    assert!(
        advice.contains("a live call with retain: true is the seeding step"),
        "the advice names the seeding step: {advice}"
    );
    assert!(
        advice.contains("reports what it retained and what it skipped"),
        "the advice names the report the seeding call carries: {advice}"
    );
}

#[test]
fn the_retain_requested_advice_names_the_index_mode_cause() {
    let advice = advice_with_retain();
    assert!(
        advice.contains("an index refresh selects no live candidates"),
        "the advice names the cause the call can have: {advice}"
    );
    assert!(
        advice.contains("this call retained nothing"),
        "the advice says what the call did: {advice}"
    );
    assert!(
        advice.contains("that call's own warning names the reason anything was skipped"),
        "the advice points at the call that carries the skip reason: {advice}"
    );
}

#[test]
fn the_index_mode_advice_names_no_skip_reason() {
    for advice in [advice_without_retain(), advice_with_retain()] {
        assert!(
            !advice.contains("every selected delta was skipped"),
            "the index-mode advice carries no skip reason the index cannot know: {advice}"
        );
        assert!(
            !advice.contains("no delta candidate was selected"),
            "the index-mode advice carries no plan-derived reason: {advice}"
        );
    }
}

/// The advice has one arm per reachable state and no arm a reachable state
/// cannot enter.
#[test]
fn the_index_not_seeded_advice_has_no_unreachable_arm() {
    let source = include_str!("../execute.rs");
    let start = source
        .find("fn empty_state_warning(")
        .expect("the empty-state advice is rendered");
    let rest = &source[start..];
    let end = rest[1..]
        .find("\nfn ")
        .map(|index| index + 1)
        .unwrap_or(rest.len());
    let body = &rest[..end];
    assert!(
        !body.contains("skipped_count"),
        "the index-mode advice must not branch on a skip count no reachable state can carry: {body}"
    );
}
