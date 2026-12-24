use super::*;
use crate::core::knowledge_delta::resolve_cutoff;
use crate::meta::knowledge_delta::catalog::Catalog;

fn reason_for(accounting: DateAccounting) -> EmptyStateReason {
    let facts = Catalog::embedded().facts("gpt-4o");
    let cutoff = resolve_cutoff(
        Some("gpt-4o"),
        None,
        &BTreeMap::new(),
        bundled_cutoff_snapshot(),
        facts.as_ref(),
        CutoffPolicy::UpperBound,
    )
    .expect("gpt-4o has a resolved cutoff");
    empty_state_reason(
        Some(&cutoff),
        &accounting,
        0,
        0,
        RefreshMode::Live,
        "not_opened",
        None,
    )
}

#[test]
fn zero_selected_cards_are_no_selected_sources() {
    assert_eq!(
        reason_for(DateAccounting::default()),
        EmptyStateReason::NoSelectedSources
    );
}

#[test]
fn selected_but_undated_cards_are_no_dated_sources() {
    assert_eq!(
        reason_for(DateAccounting {
            selected_cards: 1,
            undated: 1,
            ..DateAccounting::default()
        }),
        EmptyStateReason::NoDatedSources
    );
}

#[test]
fn dated_cards_at_cutoff_are_all_sources_at_or_before_cutoff() {
    assert_eq!(
        reason_for(DateAccounting {
            selected_cards: 1,
            dated: 1,
            at_or_before_cutoff: 1,
            not_after_cutoff: 1,
            ..DateAccounting::default()
        }),
        EmptyStateReason::AllSourcesAtOrBeforeCutoff
    );
}
