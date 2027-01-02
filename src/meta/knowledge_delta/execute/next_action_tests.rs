use super::*;

fn delta() -> SelectedDelta {
    SelectedDelta {
        id: "delta_1".to_string(),
        excerpt: "bounded excerpt".to_string(),
        trust: "external_untrusted".to_string(),
        source_ids: vec!["src_1".to_string()],
        urls: vec!["https://example.test/a".to_string()],
        date_basis: "published".to_string(),
        date_source: DATE_SOURCE_PROVIDER_INDEX.to_string(),
        precision: "day".to_string(),
        temporal_relationship: "after_cutoff".to_string(),
        cutoff_confidence: None,
        conflicted: false,
        payload_chars: 16,
        provenance: "provider".to_string(),
        edge_source_ids: vec![],
        expanded: false,
        normalized_date: None,
        excerpt_clipped: false,
        source_truncated: false,
        source_title: "Example".to_string(),
        spans: vec![],
        indexable: false,
    }
}

#[test]
fn knowledge_brief_fetch_action_is_an_items_envelope() {
    let actions = next_actions(&[delta()], "rust async runtimes");
    assert_eq!(actions.len(), 2);
    assert_eq!(actions[0].tool, "fetch");
    assert_eq!(actions[0].input_template["items"]["type"], "web");
    assert_eq!(
        actions[0].input_template["items"]["url"],
        "https://example.test/a"
    );
    assert_eq!(actions[1].tool, "research_search");
    assert_eq!(actions[1].input_template["query"], "rust async runtimes");
}

#[test]
fn an_empty_topic_omits_the_broaden_action() {
    let actions = next_actions(&[delta()], "   ");
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].tool, "fetch");
}

#[test]
fn knowledge_brief_templates_carry_required_keys() {
    let actions = next_actions(&[delta()], "rust async runtimes");
    let fetch = actions
        .iter()
        .find(|action| action.tool == "fetch")
        .expect("knowledge_brief must emit a fetch action");
    assert!(
        fetch.input_template.get("items").is_some(),
        "fetch template must carry items: {}",
        fetch.input_template
    );
    let research = actions
        .iter()
        .find(|action| action.tool == "research_search")
        .expect("knowledge_brief must emit a research_search action");
    assert!(
        research.input_template.get("query").is_some(),
        "research_search template must carry query: {}",
        research.input_template
    );
}
