use super::*;

/// The advice a caller that never asked to retain receives.
fn advice_without_retain() -> String {
    empty_state_warning(
        EmptyStateReason::IndexNotSeeded,
        None,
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
        None,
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
        advice.contains("the seeding call's own warning names the reason anything was skipped"),
        "the advice points at the seeding call that carries the skip reason: {advice}"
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

/// The arms of a `match` body, each with its pattern and its body.
///
/// An arm body is either a block or an expression that ends at the next
/// top-level comma; the pattern is the text between the previous body and
/// the arm's `=>`.
fn match_arms(block: &str) -> Vec<(&str, &str)> {
    let bytes = block.as_bytes();
    let mut arms = Vec::new();
    let mut position = 0usize;
    while let Some(relative) = block[position..].find("=>") {
        let arrow = position + relative;
        let pattern = block[position..arrow].trim().trim_end_matches(',').trim();
        let mut cursor = arrow + 2;
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        let body_end = if cursor < bytes.len() && bytes[cursor] == b'{' {
            match matching_brace(bytes, cursor) {
                Some(close) => close + 1,
                None => break,
            }
        } else {
            block[cursor..]
                .find(',')
                .map(|index| cursor + index)
                .unwrap_or(bytes.len())
        };
        arms.push((pattern, &block[arrow + 2..body_end]));
        position = body_end;
    }
    arms
}

fn matching_brace(bytes: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut index = open;
    while index < bytes.len() {
        if bytes[index] == b'{' {
            depth += 1;
        } else if bytes[index] == b'}' {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(index);
            }
        }
        index += 1;
    }
    None
}

/// The advice has one arm per reachable state and no arm a reachable state
/// cannot enter: the `IndexNotSeeded` arm is a `match` on the retain plan
/// with exactly two arms, one `None` and one `Some(_)`, neither carrying an
/// `if` guard and neither branching on a count the call cannot carry.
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
    let open = body
        .find("match retain_plan {")
        .expect("the index-mode advice branches on the retain plan");
    let brace = open
        + body[open..]
            .find('{')
            .expect("the retain-plan match opens a block");
    let close = matching_brace(body.as_bytes(), brace).expect("the retain-plan match closes");
    let arms = match_arms(&body[brace + 1..close]);
    assert_eq!(
        arms.len(),
        2,
        "the index-mode advice has one arm per reachable state: {body}"
    );
    let patterns: Vec<&str> = arms.iter().map(|(pattern, _)| *pattern).collect();
    assert!(
        patterns.contains(&"None"),
        "the advice has the arm for a caller who did not ask to retain: {body}"
    );
    assert!(
        patterns.contains(&"Some(_)"),
        "the advice has one unguarded arm for a caller who asked to retain: {body}"
    );
    for (pattern, arm) in &arms {
        assert!(
            !pattern.contains(" if "),
            "the index-mode advice has no guarded arm: {pattern}"
        );
        assert!(
            !arm.contains("retained()") && !arm.contains("skipped_count()"),
            "the index-mode advice branches on no count the call cannot carry: {arm}"
        );
    }
}
