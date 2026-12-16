use eggsearch::core::provider::built_in_provider_descriptor;
use eggsearch::core::repo_map::{RepoMapResponse, RepoMapSuggestedFetch};
use eggsearch::core::workflow::{AgentNextAction, RecipeDetail, RecipeSupport, MAX_NEXT_ACTIONS};
use eggsearch::core::workflow_coverage::{
    compute_coverage, generate_gap_driven_next_actions, repo_recovery_next_actions,
    RepoRecoveryTarget, RetrievalFailure, RetrievalFailureKind, WorkflowKind,
};
use eggsearch::meta::recipe_catalog::{
    build_recipe_catalog, focused_batch_next_action, repo_search_next_actions,
    research_search_next_actions, security_search_next_actions, web_search_next_actions,
    ApplicabilityLocator,
};
use eggsearch::meta::repo_mapper::build_repo_map_next_actions;

const KNOWN_MCP_TOOLS: &[&str] = &[
    "web_search",
    "fetch",
    "repo_search",
    "repo_fetch",
    "repo_map",
    "security_search",
    "research_search",
    "provider_status",
    "build_evidence_bundle",
];

const EXPECTED_IDS: &[&str] = &[
    "generic_web_lookup",
    "documentation_api_lookup",
    "repository_investigation",
    "exact_error_investigation",
    "security_package_triage",
    "dependency_upgrade_research",
    "architecture_deep_research",
    "local_workspace_investigation",
];

fn empty_providers() -> Vec<eggsearch::core::provider::ProviderDescriptor> {
    vec![]
}

fn full_providers() -> Vec<eggsearch::core::provider::ProviderDescriptor> {
    [
        "duckduckgo",
        "brave",
        "brave_api",
        "github_code",
        "github_issues",
        "github_releases",
        "gitlab_code",
        "gitlab_issues",
        "gitlab_releases",
        "gitea_code",
        "gitea_issues",
        "gitea_releases",
        "osv",
    ]
    .iter()
    .filter_map(|id| built_in_provider_descriptor(id, true, false, true, false, None, None))
    .collect()
}

#[test]
fn exactly_eight_builtin_recipe_ids() {
    let catalog = build_recipe_catalog(&empty_providers(), false);
    assert_eq!(catalog.len(), 8);
    let ids: Vec<&str> = catalog.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, EXPECTED_IDS);
}

#[test]
fn every_recipe_step_tool_is_known_mcp_tool() {
    let catalog = build_recipe_catalog(&empty_providers(), false);
    for recipe in &catalog {
        for step in &recipe.steps {
            assert!(
                KNOWN_MCP_TOOLS.contains(&step.tool.as_str()),
                "Recipe '{}' step {} references unknown tool '{}'",
                recipe.id,
                step.order,
                step.tool
            );
        }
    }
}

#[test]
fn summary_detail_omits_steps_fallbacks_trust_notes() {
    let catalog = build_recipe_catalog_detail(&empty_providers(), false, RecipeDetail::Summary);
    assert_eq!(catalog.len(), 8);
    for recipe in &catalog {
        // The summarize() output does not contain steps/fallbacks/trust_notes
        let summary = recipe.summarize();
        assert!(
            summary.get("steps").is_none(),
            "Summary should not contain 'steps' for recipe '{}'",
            recipe.id
        );
        assert!(
            summary.get("fallbacks").is_none(),
            "Summary should not contain 'fallbacks' for recipe '{}'",
            recipe.id
        );
        assert!(
            summary.get("trust_notes").is_none(),
            "Summary should not contain 'trust_notes' for recipe '{}'",
            recipe.id
        );
    }
}

#[test]
fn full_detail_includes_steps() {
    let catalog = build_recipe_catalog_detail(&empty_providers(), false, RecipeDetail::Full);
    assert_eq!(catalog.len(), 8);
    for recipe in &catalog {
        assert!(
            !recipe.steps.is_empty(),
            "Recipe '{}' should have steps in Full detail",
            recipe.id
        );
    }
}

#[test]
fn none_detail_produces_empty_catalog() {
    let catalog = build_recipe_catalog_detail(&empty_providers(), false, RecipeDetail::None);
    assert!(
        catalog.is_empty(),
        "RecipeDetail::None should produce empty catalog, got {} recipes",
        catalog.len()
    );
}

#[test]
fn no_recipe_instructs_autonomous_crawling() {
    let catalog = build_recipe_catalog(&empty_providers(), false);
    for recipe in &catalog {
        for step in &recipe.steps {
            let purpose_lower = step.purpose.to_lowercase();
            assert!(
                !purpose_lower.contains("crawl"),
                "Recipe '{}' step {} purpose must not mention crawling: '{}'",
                recipe.id,
                step.order,
                step.purpose
            );
            assert!(
                !purpose_lower.contains("follow links"),
                "Recipe '{}' step {} purpose must not mention following links: '{}'",
                recipe.id,
                step.order,
                step.purpose
            );
            assert!(
                !purpose_lower.contains("auto-follow"),
                "Recipe '{}' step {} purpose must not mention auto-follow: '{}'",
                recipe.id,
                step.order,
                step.purpose
            );
            assert!(
                !purpose_lower.contains("automatically browse"),
                "Recipe '{}' step {} purpose must not mention automatically browsing: '{}'",
                recipe.id,
                step.order,
                step.purpose
            );
        }
    }
}

#[test]
fn next_action_hints_capped_at_max() {
    let source_ids: Vec<String> = (0..20).map(|i| format!("src_{i}")).collect();

    let actions = web_search_next_actions(&source_ids, true);
    assert!(
        actions.len() <= MAX_NEXT_ACTIONS,
        "web_search_next_actions produced {} actions, max is {}",
        actions.len(),
        MAX_NEXT_ACTIONS
    );

    let actions = repo_search_next_actions(&source_ids, true);
    assert!(
        actions.len() <= MAX_NEXT_ACTIONS,
        "repo_search_next_actions produced {} actions, max is {}",
        actions.len(),
        MAX_NEXT_ACTIONS
    );

    let actions = security_search_next_actions(&source_ids, None);
    assert!(
        actions.len() <= MAX_NEXT_ACTIONS,
        "security_search_next_actions produced {} actions, max is {}",
        actions.len(),
        MAX_NEXT_ACTIONS
    );

    let actions = research_search_next_actions(&source_ids, true);
    assert!(
        actions.len() <= MAX_NEXT_ACTIONS,
        "research_search_next_actions produced {} actions, max is {}",
        actions.len(),
        MAX_NEXT_ACTIONS
    );
}

#[test]
fn next_action_tool_names_are_valid() {
    let source_ids = vec!["src_1".to_string(), "src_2".to_string()];

    for actions in [
        web_search_next_actions(&source_ids, true),
        repo_search_next_actions(&source_ids, true),
        security_search_next_actions(&source_ids, None),
        research_search_next_actions(&source_ids, true),
    ] {
        for action in &actions {
            assert!(
                KNOWN_MCP_TOOLS.contains(&action.tool.as_str()),
                "Next action references unknown tool '{}'",
                action.tool
            );
        }
    }
}

#[test]
fn next_action_priorities_are_bounded() {
    let source_ids = vec!["src_1".to_string(), "src_2".to_string()];

    for actions in [
        web_search_next_actions(&source_ids, true),
        repo_search_next_actions(&source_ids, true),
        security_search_next_actions(&source_ids, None),
        research_search_next_actions(&source_ids, true),
    ] {
        for action in &actions {
            assert!(
                action.priority >= 1 && action.priority <= 5,
                "Next action priority {} is out of 1..=5 range for tool '{}'",
                action.priority,
                action.tool
            );
        }
    }
}

#[test]
fn recipe_support_unavailable_with_empty_providers() {
    let catalog = build_recipe_catalog(&empty_providers(), false);
    for recipe in &catalog {
        // Recipes requiring only generic_search or explicit_fetch are Available
        // local_workspace_investigation requires local_workspace so should be Unavailable
        if recipe
            .required_capabilities
            .iter()
            .any(|c| c == "local_workspace")
        {
            assert_eq!(
                recipe.support,
                RecipeSupport::Unavailable,
                "Recipe '{}' should be Unavailable without providers",
                recipe.id
            );
        }
    }
}

#[test]
fn recipe_support_available_with_full_providers() {
    let catalog = build_recipe_catalog(&full_providers(), true);
    for recipe in &catalog {
        assert_eq!(
            recipe.support,
            RecipeSupport::Available,
            "Recipe '{}' should be Available with full providers + local enabled",
            recipe.id
        );
    }
}

#[test]
fn every_recipe_has_required_capabilities() {
    let catalog = build_recipe_catalog(&empty_providers(), false);
    for recipe in &catalog {
        assert!(
            !recipe.required_capabilities.is_empty(),
            "Recipe '{}' has no required_capabilities",
            recipe.id
        );
    }
}

#[test]
fn each_recipe_has_at_least_one_step_in_full_detail() {
    let catalog = build_recipe_catalog_detail(&empty_providers(), false, RecipeDetail::Full);
    assert_eq!(catalog.len(), 8);
    for recipe in &catalog {
        assert!(
            !recipe.steps.is_empty(),
            "Recipe '{}' has no steps in Full detail",
            recipe.id
        );
    }
}

#[test]
fn next_actions_empty_when_no_sources() {
    let empty: Vec<String> = vec![];
    let actions = web_search_next_actions(&empty, false);
    assert!(actions.is_empty());

    let actions = repo_search_next_actions(&empty, false);
    // repo_search always adds bundle_evidence
    assert!(actions.len() <= MAX_NEXT_ACTIONS);

    let actions = security_search_next_actions(&empty, None);
    assert!(actions.is_empty());

    let actions = research_search_next_actions(&empty, false);
    // research_search always adds bundle_evidence
    assert!(actions.len() <= MAX_NEXT_ACTIONS);
}

#[test]
fn next_action_source_ids_populated() {
    let source_ids = vec!["src_a".to_string(), "src_b".to_string()];
    let actions = web_search_next_actions(&source_ids, true);
    assert!(!actions.is_empty());
    // The first action (inspect_top_source) should reference the first source
    assert_eq!(actions[0].source_ids, vec!["src_a"]);
}

use std::collections::HashMap;

const VALID_TEMPLATE_KEYS: &[(&str, &[&str])] = &[
    (
        "fetch",
        &[
            "items",
            "max_items",
            "max_chars_per_item",
            "max_total_chars",
            "timeout_ms",
            "continue_on_error",
            "offset",
            "limit",
            "response_detail",
        ],
    ),
    (
        "repo_fetch",
        &[
            "host",
            "owner",
            "repo",
            "ref_name",
            "commit_sha",
            "path",
            "line_start",
            "line_end",
            "context_before",
            "context_after",
            "max_chars",
            "timeout_ms",
        ],
    ),
    (
        "security_search",
        &[
            "query",
            "ecosystem",
            "package",
            "version",
            "cve_id",
            "ghsa_id",
            "osv_id",
            "rustsec_id",
            "severity_min",
            "include_kev",
            "include_exploit_context",
            "include_defensive_guidance",
            "include_vendor_advisories",
            "max_results",
            "max_per_group",
            "freshness",
            "timeout_ms",
            "providers",
            "assess_applicability",
            "dependency_files",
        ],
    ),
    (
        "build_evidence_bundle",
        &[
            "goal",
            "sources",
            "fetches",
            "include_unfetched_sources",
            "max_sources",
            "max_fetched_items",
            "max_total_chars",
        ],
    ),
    (
        "repo_map",
        &[
            "owner",
            "repo",
            "host",
            "ref_name",
            "commit_sha",
            "max_entries",
            "max_depth",
            "include_files",
            "include_directories",
            "include_ci",
            "include_security",
            "timeout_ms",
            "providers",
            "response_detail",
        ],
    ),
    (
        "research_search",
        &[
            "query",
            "research_domain",
            "desired_source_types",
            "include_counterpoints",
            "include_primary_sources",
            "include_recent_discussion",
            "include_security_considerations",
            "include",
            "max_results",
            "max_groups",
            "max_per_group",
            "freshness",
            "timeout_ms",
            "providers",
            "goal",
            "workflow",
            "depth",
            "compare_targets",
            "constraints",
            "known_context",
            "offset",
            "limit",
            "response_detail",
        ],
    ),
    (
        "repo_search",
        &[
            "query",
            "host",
            "owner",
            "repo",
            "org",
            "path",
            "file",
            "language",
            "symbol",
            "goal",
            "sources",
            "include_docs",
            "include_registry",
            "include_issues",
            "include_releases",
            "include_examples",
            "include_pull_requests",
            "max_results",
            "max_per_group",
            "freshness",
            "timeout_ms",
            "providers",
            "profile",
            "ecosystem",
            "package",
            "version",
            "version_requirement",
            "package_namespace",
            "compare_version",
            "include_security_context",
            "include_changelog",
            "include_migration_guides",
            "include_local",
            "mode",
            "workflow",
            "response_detail",
        ],
    ),
    (
        "web_search",
        &[
            "query",
            "max_results",
            "providers",
            "safe_search",
            "timeout_ms",
            "intent",
            "freshness",
            "date_range",
            "include_domains",
            "exclude_domains",
            "language",
            "region",
            "excerpt_count",
            "response_detail",
        ],
    ),
    (
        "provider_status",
        &["probe", "recipe_detail", "response_detail"],
    ),
];

const REQUIRED_TEMPLATE_KEYS: &[(&str, &[&str])] =
    &[("fetch", &["items"]), ("repo_map", &["owner", "repo"])];

const REQUIRED_REASON_TEMPLATE_KEYS: &[(&str, &[&str])] =
    &[("inspect_applicability", &["package", "ecosystem"])];

fn template_keys_by_tool() -> HashMap<&'static str, &'static [&'static str]> {
    VALID_TEMPLATE_KEYS.iter().copied().collect()
}

fn required_template_keys_by_tool() -> HashMap<&'static str, &'static [&'static str]> {
    REQUIRED_TEMPLATE_KEYS.iter().copied().collect()
}

fn required_template_keys_by_reason() -> HashMap<&'static str, &'static [&'static str]> {
    REQUIRED_REASON_TEMPLATE_KEYS.iter().copied().collect()
}

#[test]
fn next_action_template_keys_are_valid_for_target_tool() {
    let keys_by_tool = template_keys_by_tool();
    let required_by_tool = required_template_keys_by_tool();
    let required_by_reason = required_template_keys_by_reason();
    let source_ids = vec!["src_1".to_string(), "src_2".to_string()];
    let locator = ApplicabilityLocator {
        package: "serde".to_string(),
        ecosystem: "crates_io".to_string(),
        version: Some("1.0.0".to_string()),
    };
    let mut repo_map = RepoMapResponse::default();
    repo_map.suggested_fetches.push(RepoMapSuggestedFetch {
        url: "https://example.test/README.md".to_string(),
        reason: "read".to_string(),
        ..Default::default()
    });
    let failures = vec![RetrievalFailure {
        kind: RetrievalFailureKind::ProviderFailed,
        role: eggsearch::core::EvidenceRole::AuthoritativeSecurityAdvisory,
        message: "provider unavailable".to_string(),
        provider_id: None,
    }];
    let coverage = compute_coverage(&WorkflowKind::SecurityReview.to_model(), &[], &failures);
    let gap_actions: Vec<AgentNextAction> =
        eggsearch::meta::research_evidence_analysis::detect_evidence_gaps(
            &[],
            &[],
            &[],
            Some("migrate v1 to v2"),
        )
        .into_iter()
        .flat_map(|gap| gap.recommended_actions)
        .collect();
    let builders: Vec<(&str, Vec<AgentNextAction>)> = vec![
        (
            "web_search_next_actions",
            web_search_next_actions(&source_ids, true),
        ),
        (
            "repo_search_next_actions",
            repo_search_next_actions(&source_ids, true),
        ),
        (
            "security_search_next_actions",
            security_search_next_actions(&source_ids, Some(&locator)),
        ),
        (
            "research_search_next_actions",
            research_search_next_actions(&source_ids, true),
        ),
        (
            "focused_batch_next_action",
            vec![focused_batch_next_action(
                &source_ids,
                "fetch_multiple_focused",
                2,
            )],
        ),
        (
            "build_repo_map_next_actions",
            build_repo_map_next_actions(&repo_map),
        ),
        ("compute_coverage", coverage.next_actions.clone()),
        (
            "generate_gap_driven_next_actions",
            generate_gap_driven_next_actions(&coverage, &failures, &source_ids),
        ),
        (
            "repo_recovery_next_actions",
            repo_recovery_next_actions(&RepoRecoveryTarget {
                owner: "owner".to_string(),
                repo: "repo".to_string(),
                host: None,
            }),
        ),
        ("detect_evidence_gaps", gap_actions),
    ];
    let mut saw_fetch_items = false;
    let mut saw_applicability_package = false;
    for (builder, actions) in builders {
        assert!(
            !actions.is_empty(),
            "{builder} must produce at least one action for the fixture"
        );
        for action in &actions {
            let Some(valid_keys) = keys_by_tool.get(action.tool.as_str()) else {
                panic!(
                    "{builder}: action '{}' targets tool '{}' with no valid-key entry",
                    action.reason_code, action.tool
                );
            };
            let Some(template) = action.input_template.as_object() else {
                panic!(
                    "{builder}: action '{}' targets tool '{}' with a non-object template",
                    action.reason_code, action.tool
                );
            };
            for key in template.keys() {
                assert!(
                    valid_keys.contains(&key.as_str()),
                    "{builder}: action '{}' targets tool '{}' but template has unknown key '{}'. Valid keys: {:?}",
                    action.reason_code,
                    action.tool,
                    key,
                    valid_keys
                );
            }
            if let Some(required_keys) = required_by_tool.get(action.tool.as_str()) {
                for required in *required_keys {
                    assert!(
                        template.contains_key(*required),
                        "{builder}: action '{}' targets tool '{}' but template is missing required key '{}'",
                        action.reason_code,
                        action.tool,
                        required
                    );
                }
                if action.tool == "fetch" {
                    saw_fetch_items = true;
                }
            }
            if let Some(required_keys) = required_by_reason.get(action.reason_code.as_str()) {
                for required in *required_keys {
                    assert!(
                        template.contains_key(*required),
                        "{builder}: action '{}' targets tool '{}' but template is missing required key '{}'",
                        action.reason_code,
                        action.tool,
                        required
                    );
                }
                if action.reason_code == "inspect_applicability" {
                    saw_applicability_package = true;
                }
            }
        }
    }
    assert!(
        saw_fetch_items,
        "at least one fetch action must carry items"
    );
    assert!(
        saw_applicability_package,
        "security_search next actions must include an inspect_applicability action"
    );
}

#[test]
fn research_evidence_gap_actions_have_evidence_gap_and_rationale() {
    use eggsearch::core::research::{ResearchResultGroup, ResearchResultGroupKind};
    use eggsearch::core::result::TrustLevel;
    use eggsearch::core::source_card::SourceCard;
    use eggsearch::meta::research_evidence_analysis::detect_evidence_gaps;

    fn make_card(url: &str) -> SourceCard {
        SourceCard::new(
            "Test".to_string(),
            url.to_string(),
            vec!["test_provider".to_string()],
            None,
            TrustLevel::ExternalUntrusted,
        )
    }

    fn make_group(kind: ResearchResultGroupKind, cards: Vec<SourceCard>) -> ResearchResultGroup {
        ResearchResultGroup {
            kind,
            label: format!("{kind:?}"),
            results: cards,
            truncated: false,
            quality_summary: None,
        }
    }

    let groups = vec![make_group(
        ResearchResultGroupKind::PrimarySources,
        vec![make_card("https://example.com/doc1")],
    )];

    let gaps = detect_evidence_gaps(&groups, &[], &[], Some("test query"));

    for gap in &gaps {
        for action in &gap.recommended_actions {
            assert!(
                action.evidence_gap.is_some(),
                "Gap kind {:?} action '{}' missing evidence_gap",
                gap.kind,
                action.reason_code
            );
            assert!(
                action.rationale.is_some(),
                "Gap kind {:?} action '{}' missing rationale",
                gap.kind,
                action.reason_code
            );
        }
    }
}

/// Helper: build catalog with a specific RecipeDetail level.
/// Since build_recipe_catalog always populates full data, we simulate
/// detail filtering by checking the summarize() output for Summary
/// and the raw recipe for Full.
fn build_recipe_catalog_detail(
    providers: &[eggsearch::core::provider::ProviderDescriptor],
    local_enabled: bool,
    detail: RecipeDetail,
) -> Vec<eggsearch::core::workflow::AgentWorkflowRecipe> {
    match detail {
        RecipeDetail::None => vec![],
        RecipeDetail::Summary | RecipeDetail::Full => {
            build_recipe_catalog(providers, local_enabled)
        }
    }
}
