use super::*;
use crate::core::TrustLevel;

fn selected_delta(source_ids: Vec<&str>, url: &str) -> SelectedDelta {
    SelectedDelta {
        id: "kdelta_fixture".into(),
        excerpt: "excerpt".into(),
        trust: "external_untrusted".into(),
        source_ids: source_ids.into_iter().map(str::to_string).collect(),
        urls: vec![url.to_string()],
        date_basis: "publication".into(),
        date_source: "provider_index".into(),
        precision: "day".into(),
        temporal_relationship: "after_cutoff".into(),
        cutoff_confidence: None,
        conflicted: false,
        payload_chars: 0,
        provenance: "live_checked".into(),
        edge_source_ids: Vec::new(),
        expanded: false,
        normalized_date: Some("2024-06-02".into()),
        excerpt_clipped: false,
        source_truncated: false,
        source_title: "title".into(),
        spans: Vec::new(),
        indexable: false,
    }
}

fn card(url: &str, stable_id: Option<&str>, id: &str) -> SourceCard {
    let mut card = SourceCard::new(
        "title",
        url,
        vec!["mock".to_string()],
        Some(1.0),
        TrustLevel::ExternalUntrusted,
    );
    card.id = id.to_string();
    card.stable_id = stable_id.map(str::to_string);
    card
}

#[test]
fn primary_source_id_returns_the_single_source_id() {
    let delta = selected_delta(vec!["src_single"], "https://example.com/a");
    let cards = vec![card(
        "https://example.com/a",
        Some("src_card"),
        "src_fallback",
    )];
    assert_eq!(
        primary_source_id(&delta, "https://example.com/a", &cards).as_deref(),
        Some("src_single")
    );
}

#[test]
fn primary_source_id_returns_the_first_of_multiple_source_ids() {
    let delta = selected_delta(vec!["src_first", "src_second"], "https://example.com/a");
    let cards = vec![card(
        "https://example.com/a",
        Some("src_card"),
        "src_fallback",
    )];
    assert_eq!(
        primary_source_id(&delta, "https://example.com/a", &cards).as_deref(),
        Some("src_first")
    );
    assert_eq!(delta.source_ids.len(), 2);
}

#[test]
fn primary_source_id_resolves_an_empty_list_from_the_matching_selected_card() {
    let delta = selected_delta(Vec::new(), "https://example.com/a");
    let cards = vec![
        card(
            "https://example.com/other",
            Some("src_other"),
            "src_other_id",
        ),
        card("https://example.com/a", Some("src_card"), "src_fallback"),
    ];
    assert_eq!(
        primary_source_id(&delta, "https://example.com/a", &cards).as_deref(),
        Some("src_card")
    );
    let cards_without_stable = vec![card("https://example.com/a", None, "src_fallback")];
    assert_eq!(
        primary_source_id(&delta, "https://example.com/a", &cards_without_stable).as_deref(),
        Some("src_fallback")
    );
    assert_eq!(
        primary_source_id(&delta, "https://example.com/missing", &cards_without_stable),
        None
    );
}

#[test]
fn primary_source_id_never_returns_a_delta_id() {
    let delta = selected_delta(vec!["kdelta_bad"], "https://example.com/a");
    let cards = vec![card(
        "https://example.com/a",
        Some("src_card"),
        "src_fallback",
    )];
    assert_eq!(
        primary_source_id(&delta, "https://example.com/a", &cards).as_deref(),
        Some("src_card")
    );
    let no_source_card = vec![card(
        "https://example.com/a",
        Some("kdelta_bad"),
        "kdelta_bad",
    )];
    assert_eq!(
        primary_source_id(&delta, "https://example.com/a", &no_source_card),
        None
    );
}

#[test]
fn primary_source_id_scans_past_unusable_entries_in_order() {
    let delta = selected_delta(
        vec!["", "kdelta_bad", "src_ok", "src_later"],
        "https://example.com/a",
    );
    let cards = vec![card(
        "https://example.com/a",
        Some("src_card"),
        "src_fallback",
    )];
    assert_eq!(
        primary_source_id(&delta, "https://example.com/a", &cards).as_deref(),
        Some("src_ok")
    );
    assert_eq!(
        delta.source_ids,
        vec!["", "kdelta_bad", "src_ok", "src_later"]
    );
    let empty_then_valid = selected_delta(vec!["", "src_valid"], "https://example.com/a");
    assert_eq!(
        primary_source_id(&empty_then_valid, "https://example.com/a", &cards).as_deref(),
        Some("src_valid")
    );
    let delta_then_valid = selected_delta(vec!["kdelta_bad", "src_valid"], "https://example.com/a");
    assert_eq!(
        primary_source_id(&delta_then_valid, "https://example.com/a", &cards).as_deref(),
        Some("src_valid")
    );
}

#[test]
fn primary_source_id_falls_back_only_after_every_delta_entry_is_unusable() {
    let delta = selected_delta(vec!["", "kdelta_bad"], "https://example.com/a");
    let cards = vec![card(
        "https://www.example.com/a/#section",
        Some("src_canonical"),
        "src_fallback",
    )];
    assert_eq!(
        primary_source_id(&delta, "https://example.com/a", &cards).as_deref(),
        Some("src_canonical")
    );
    let unmatched = vec![card(
        "https://example.com/other",
        Some("src_other"),
        "src_other_id",
    )];
    assert_eq!(
        primary_source_id(&delta, "https://example.com/a", &unmatched),
        None
    );
}

#[test]
fn primary_source_id_card_fallback_does_not_mask_a_valid_card_id() {
    let delta = selected_delta(Vec::new(), "https://example.com/a");
    for stable_id in [Some(""), Some("kdelta_bad"), None] {
        let cards = vec![card("https://example.com/a", stable_id, "src_fallback")];
        assert_eq!(
            primary_source_id(&delta, "https://example.com/a", &cards).as_deref(),
            Some("src_fallback")
        );
    }
    let cards = vec![card(
        "https://example.com/a",
        Some("src_stable"),
        "src_fallback",
    )];
    assert_eq!(
        primary_source_id(&delta, "https://example.com/a", &cards).as_deref(),
        Some("src_stable")
    );
    let unusable = vec![card(
        "https://example.com/a",
        Some("kdelta_bad"),
        "kdelta_also_bad",
    )];
    assert_eq!(
        primary_source_id(&delta, "https://example.com/a", &unusable),
        None
    );
}
