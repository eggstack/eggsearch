//! Agent workflow recipes and next-action hints.
//!
//! Recipes are compact, machine-readable retrieval playbooks that teach
//! agent harnesses when to use which eggsearch tools. They are guidance
//! only — hosts remain in control of tool sequencing.
//!
//! Next-action hints are lightweight suggestions appended to tool
//! responses so agents can chain tools without prompt-level reasoning.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::core::evidence_role::EvidenceRole;

/// Verbosity level for workflow recipes in `provider_status` responses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RecipeDetail {
    /// Omit workflow_recipes from the response entirely.
    None,
    /// Return compact recipe summaries (id, title, goal, support, step_tools).
    #[default]
    Summary,
    /// Return full recipe objects with steps, fallbacks, trust_notes.
    Full,
}

/// Whether a recipe is fully supported, partially supported, or
/// unsupported given the current provider configuration.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RecipeSupport {
    /// All required capabilities are available.
    Available,
    /// Some required capabilities are available but the recipe will
    /// operate with degraded coverage.
    Partial,
    /// Required capabilities are not available.
    Unavailable,
}

/// A single step in a workflow recipe.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct AgentWorkflowStep {
    /// Step order (1-indexed).
    pub order: u8,
    /// Tool name (must match a registered MCP tool).
    pub tool: String,
    /// Why this step exists.
    pub purpose: String,
    /// Hints for constructing tool inputs.
    pub input_hints: Vec<String>,
    /// Response fields to inspect before proceeding.
    pub inspect_fields: Vec<String>,
    /// Optional rule describing when to advance or branch.
    pub next_action_rule: Option<String>,
    /// Evidence roles this step is expected to produce or consume.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence_roles: Vec<EvidenceRole>,
}

/// A fallback strategy when a recipe's preferred path is unavailable.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct AgentWorkflowFallback {
    /// Short description of the fallback.
    pub description: String,
    /// Tool to use in the fallback path.
    pub tool: String,
    /// When this fallback applies.
    pub when: String,
}

/// Machine-readable workflow recipe for a common agent task.
///
/// Recipes are deterministic guidance derived from provider capabilities.
/// They never instruct autonomous crawling or automatic link following.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct AgentWorkflowRecipe {
    /// Stable recipe id (snake_case).
    pub id: String,
    /// Human-readable title.
    pub title: String,
    /// What this recipe accomplishes.
    pub goal: String,
    /// When this recipe is the right choice.
    pub suitable_when: Vec<String>,
    /// When this recipe should NOT be used.
    pub avoid_when: Vec<String>,
    /// Capability strings that must be present for full support.
    pub required_capabilities: Vec<String>,
    /// Capability strings that improve coverage but are not required.
    pub optional_capabilities: Vec<String>,
    /// Ordered steps to execute.
    pub steps: Vec<AgentWorkflowStep>,
    /// Fallback strategies.
    pub fallbacks: Vec<AgentWorkflowFallback>,
    /// What the recipe produces when followed.
    pub expected_outputs: Vec<String>,
    /// Trust and safety notes for the agent.
    pub trust_notes: Vec<String>,
    /// Current support level given provider configuration.
    pub support: RecipeSupport,
}

/// A lightweight next-action hint appended to tool responses.
///
/// Hints are compact, explicit, and bounded. They suggest the most
/// productive follow-up tool call based on the response content.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct AgentNextAction {
    /// Target tool name.
    pub tool: String,
    /// Machine-readable reason code.
    pub reason_code: String,
    /// Priority (1 = highest). Bounded to 1..=5.
    pub priority: u8,
    /// Suggested input template for the target tool.
    pub input_template: serde_json::Value,
    /// Source card IDs this action relates to.
    pub source_ids: Vec<String>,
    /// The evidence role this action aims to fill, if applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_role: Option<EvidenceRole>,
    /// The evidence gap this action addresses, if applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_gap: Option<String>,
    /// Human-readable explanation of why this action is productive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rationale: Option<String>,
}

/// Maximum number of next-action hints per response.
pub const MAX_NEXT_ACTIONS: usize = 5;

/// Canonical stable MCP tool names.
///
/// Single owner for harness-side `next_actions` filtering. Unknown or
/// malicious target names must be ignored and never widen authority.
pub const STABLE_TOOL_NAMES: &[&str] = &[
    "build_evidence_bundle",
    "fetch",
    "knowledge_brief",
    "provider_status",
    "repo_map",
    "repo_search",
    "research_search",
    "security_search",
    "web_search",
];

/// Whether a `next_actions` target names a stable callable tool.
pub fn is_stable_tool(name: &str) -> bool {
    STABLE_TOOL_NAMES.contains(&name)
}

/// Sanitize a candidate `next_actions` list for progressive disclosure.
///
/// Drops entries with unknown tool names, empty reason codes, or invalid
/// priorities, clamps priority to 1..=5, stable-sorts by ascending priority,
/// and truncates to [`MAX_NEXT_ACTIONS`]; ties keep producer order.
/// Harnesses must apply the same filter before hydrating follow-up tools.
pub fn sanitize_next_actions(actions: Vec<AgentNextAction>) -> Vec<AgentNextAction> {
    let mut out: Vec<AgentNextAction> = actions
        .into_iter()
        .filter(|action| {
            is_stable_tool(action.tool.as_str()) && !action.reason_code.trim().is_empty()
        })
        .map(|mut action| {
            action.priority = action.priority.clamp(1, 5);
            action
        })
        .collect();
    out.sort_by_key(|action| action.priority);
    out.truncate(MAX_NEXT_ACTIONS);
    out
}

/// Known request and response values a follow-up template may bind.
///
/// A template field is bound only when the response has exactly one value
/// for it; a multi-candidate choice keeps its placeholder.
#[derive(Clone, Debug, Default)]
pub struct NextActionBindings {
    /// The caller's query, bound verbatim.
    pub query: Option<String>,
    /// Repository owner, when the request named one.
    pub owner: Option<String>,
    /// Repository name, when the request named one.
    pub repo: Option<String>,
    /// Code host, when the request named one.
    pub host: Option<String>,
    /// Resolved ref name, when the response reported one.
    pub ref_name: Option<String>,
    /// Fetchable URL per source card id.
    pub url_by_source_id: std::collections::BTreeMap<String, String>,
    /// Code path per source card id, taken from that card's structured
    /// code metadata.
    pub path_by_source_id: std::collections::BTreeMap<String, String>,
}

impl NextActionBindings {
    fn value_for_key(&self, key: &str) -> Option<&str> {
        match key {
            "owner" => self.owner.as_deref(),
            "repo" => self.repo.as_deref(),
            "host" => self.host.as_deref(),
            "ref_name" => self.ref_name.as_deref(),
            "query" | "research_question" | "vulnerability_or_package" | "focus" => {
                self.query.as_deref()
            }
            _ => None,
        }
    }

    /// Bind every executable field of one template in place.
    ///
    /// `single_url` and `single_path` are the values of the one source card
    /// the action names. A multi-candidate action names none of them, because
    /// the choice belongs to the caller.
    pub fn bind_template(
        &self,
        template: &mut serde_json::Value,
        single_url: Option<&str>,
        single_path: Option<&str>,
    ) {
        match template {
            serde_json::Value::Object(map) => {
                for (key, value) in map.iter_mut() {
                    if let serde_json::Value::String(text) = value {
                        if is_template_placeholder(text) {
                            let bound = self.value_for_key(key).or(match key.as_str() {
                                "url" => single_url,
                                "path" => single_path,
                                _ => None,
                            });
                            if let Some(resolved) = bound {
                                *text = resolved.to_string();
                            }
                        }
                    } else {
                        self.bind_template(value, single_url, single_path);
                    }
                }
            }
            serde_json::Value::Array(items) => {
                for item in items.iter_mut() {
                    self.bind_template(item, single_url, single_path);
                }
            }
            _ => {}
        }
    }
}

fn is_template_placeholder(value: &str) -> bool {
    value.len() > 2
        && value.starts_with('<')
        && value.ends_with('>')
        && value[1..value.len() - 1]
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '_')
}

/// Collects the fetchable URL and the structured code path of every card.
///
/// The path comes from the card's structured code metadata only. A card
/// without it contributes no path, so a pointer never guesses one.
pub fn bind_source_cards(
    bindings: &mut NextActionBindings,
    cards: &[crate::core::source_card::SourceCard],
) {
    for card in cards {
        let Some(source_id) = card.stable_id.as_deref() else {
            continue;
        };
        bindings
            .url_by_source_id
            .insert(source_id.to_string(), card.url.clone());
        if let Some(path) = card
            .metadata
            .code
            .as_ref()
            .and_then(|code| code.path.as_deref())
        {
            bindings
                .path_by_source_id
                .insert(source_id.to_string(), path.to_string());
        }
    }
}

/// Bind every executable field of a follow-up list in place.
///
/// A `url` placeholder is bound only when the action names exactly one
/// source card, because a multi-candidate action leaves the choice to the
/// caller.
pub fn bind_next_actions(actions: &mut [AgentNextAction], bindings: &NextActionBindings) {
    for action in actions.iter_mut() {
        let (single_url, single_path) = if action.source_ids.len() == 1 {
            let source_id = &action.source_ids[0];
            (
                bindings.url_by_source_id.get(source_id).map(String::as_str),
                bindings
                    .path_by_source_id
                    .get(source_id)
                    .map(String::as_str),
            )
        } else {
            (None, None)
        };
        bindings.bind_template(&mut action.input_template, single_url, single_path);
    }
}

impl AgentWorkflowRecipe {
    /// Return a compact summary suitable for `recipe_detail = "summary"`.
    pub fn summarize(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "title": self.title,
            "goal": self.goal,
            "support": self.support,
            "required_capabilities": self.required_capabilities,
            "optional_capabilities": self.optional_capabilities,
            "step_tools": self.steps.iter().map(|s| s.tool.as_str()).collect::<Vec<_>>(),
        })
    }
}

impl AgentNextAction {
    /// Create a new next-action hint, clamping priority to 1..=5.
    pub fn new(
        tool: impl Into<String>,
        reason_code: impl Into<String>,
        priority: u8,
        input_template: serde_json::Value,
        source_ids: Vec<String>,
        evidence_role: Option<EvidenceRole>,
    ) -> Self {
        Self {
            tool: tool.into(),
            reason_code: reason_code.into(),
            priority: priority.clamp(1, 5),
            input_template,
            source_ids,
            evidence_role,
            evidence_gap: None,
            rationale: None,
        }
    }

    /// Set the evidence gap this action addresses.
    pub fn with_evidence_gap(mut self, gap: impl Into<String>) -> Self {
        self.evidence_gap = Some(gap.into());
        self
    }

    /// Set the human-readable rationale for this action.
    pub fn with_rationale(mut self, rationale: impl Into<String>) -> Self {
        self.rationale = Some(rationale.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recipe_serde_roundtrip() {
        let recipe = AgentWorkflowRecipe {
            id: "generic_lookup".into(),
            title: "Generic Web Lookup".into(),
            goal: "Discover and fetch evidence for ordinary web questions".into(),
            suitable_when: vec!["General information needed".into()],
            avoid_when: vec!["Repo-specific code search".into()],
            required_capabilities: vec!["generic_search".into()],
            optional_capabilities: vec![],
            steps: vec![AgentWorkflowStep {
                order: 1,
                tool: "provider_status".into(),
                purpose: "Check available providers".into(),
                input_hints: vec!["No arguments needed".into()],
                inspect_fields: vec!["providers".into()],
                next_action_rule: None,
                evidence_roles: vec![],
            }],
            fallbacks: vec![AgentWorkflowFallback {
                description: "No providers available".into(),
                tool: "provider_status".into(),
                when: "All providers disabled".into(),
            }],
            expected_outputs: vec!["SourceCards with web evidence".into()],
            trust_notes: vec!["All results are external_untrusted".into()],
            support: RecipeSupport::Available,
        };
        let json = serde_json::to_string(&recipe).unwrap();
        let parsed: AgentWorkflowRecipe = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.id, "generic_lookup");
        assert_eq!(parsed.steps.len(), 1);
        assert_eq!(parsed.support, RecipeSupport::Available);
    }

    #[test]
    fn next_action_serde_roundtrip() {
        let action = AgentNextAction::new(
            "fetch",
            "inspect_source",
            1,
            serde_json::json!({"url": "https://example.com"}),
            vec!["src_abc".into()],
            None,
        )
        .with_evidence_gap("missing_primary_source")
        .with_rationale("Fetch the top source to verify the claim");
        let json = serde_json::to_string(&action).unwrap();
        let parsed: AgentNextAction = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.tool, "fetch");
        assert_eq!(parsed.priority, 1);
        assert_eq!(
            parsed.evidence_gap.as_deref(),
            Some("missing_primary_source")
        );
        assert_eq!(
            parsed.rationale.as_deref(),
            Some("Fetch the top source to verify the claim")
        );
    }

    #[test]
    fn next_action_priority_clamped() {
        let action =
            AgentNextAction::new("fetch", "test", 99, serde_json::json!(null), vec![], None);
        assert_eq!(action.priority, 5);
        let action =
            AgentNextAction::new("fetch", "test", 0, serde_json::json!(null), vec![], None);
        assert_eq!(action.priority, 1);
    }

    #[test]
    fn next_action_cap_keeps_higher_priorities_and_orders_by_priority() {
        let actions = vec![
            AgentNextAction::new(
                "fetch",
                "required_a",
                1,
                serde_json::json!(null),
                vec![],
                None,
            ),
            AgentNextAction::new(
                "fetch",
                "required_b",
                1,
                serde_json::json!(null),
                vec![],
                None,
            ),
            AgentNextAction::new(
                "fetch",
                "recommended_a",
                3,
                serde_json::json!(null),
                vec![],
                None,
            ),
            AgentNextAction::new(
                "fetch",
                "recommended_b",
                3,
                serde_json::json!(null),
                vec![],
                None,
            ),
            AgentNextAction::new(
                "fetch",
                "recommended_c",
                3,
                serde_json::json!(null),
                vec![],
                None,
            ),
            AgentNextAction::new(
                "fetch",
                "retry_provider",
                2,
                serde_json::json!(null),
                vec![],
                None,
            ),
        ];
        let sanitized = sanitize_next_actions(actions);
        let priorities: Vec<u8> = sanitized.iter().map(|action| action.priority).collect();
        assert_eq!(priorities, vec![1, 1, 2, 3, 3]);
        let reasons: Vec<&str> = sanitized
            .iter()
            .map(|action| action.reason_code.as_str())
            .collect();
        assert_eq!(
            reasons,
            vec![
                "required_a",
                "required_b",
                "retry_provider",
                "recommended_a",
                "recommended_b"
            ]
        );
        assert!(
            reasons.contains(&"retry_provider"),
            "priority-2 retry must survive the cap"
        );
        assert!(
            !reasons.contains(&"recommended_c"),
            "lowest-priority action must be dropped"
        );
    }

    #[test]
    fn support_serde_variants() {
        for (json, expected) in [
            (r#""available""#, RecipeSupport::Available),
            (r#""partial""#, RecipeSupport::Partial),
            (r#""unavailable""#, RecipeSupport::Unavailable),
        ] {
            let parsed: RecipeSupport = serde_json::from_str(json).unwrap();
            assert_eq!(parsed, expected);
        }
    }

    #[test]
    fn recipe_ids_are_snake_case() {
        let recipe = AgentWorkflowRecipe {
            id: "repo_investigation".into(),
            title: "Repository Investigation".into(),
            goal: "Understand a repo".into(),
            suitable_when: vec![],
            avoid_when: vec![],
            required_capabilities: vec![],
            optional_capabilities: vec![],
            steps: vec![],
            fallbacks: vec![],
            expected_outputs: vec![],
            trust_notes: vec![],
            support: RecipeSupport::Available,
        };
        assert!(recipe.id.chars().all(|c| c.is_alphanumeric() || c == '_'));
    }

    #[test]
    fn recipe_detail_default_is_summary() {
        assert_eq!(RecipeDetail::default(), RecipeDetail::Summary);
    }

    #[test]
    fn recipe_detail_serde_variants() {
        for (json, expected) in [
            (r#""none""#, RecipeDetail::None),
            (r#""summary""#, RecipeDetail::Summary),
            (r#""full""#, RecipeDetail::Full),
        ] {
            let parsed: RecipeDetail = serde_json::from_str(json).unwrap();
            assert_eq!(parsed, expected);
        }
    }

    #[test]
    fn summarize_produces_expected_compact_output() {
        let recipe = AgentWorkflowRecipe {
            id: "generic_lookup".into(),
            title: "Generic Web Lookup".into(),
            goal: "Discover and fetch evidence".into(),
            suitable_when: vec![],
            avoid_when: vec![],
            required_capabilities: vec!["generic_search".into()],
            optional_capabilities: vec![],
            steps: vec![
                AgentWorkflowStep {
                    order: 1,
                    tool: "web_search".into(),
                    purpose: "Search".into(),
                    input_hints: vec![],
                    inspect_fields: vec![],
                    next_action_rule: None,
                    evidence_roles: vec![],
                },
                AgentWorkflowStep {
                    order: 2,
                    tool: "fetch".into(),
                    purpose: "Fetch".into(),
                    input_hints: vec![],
                    inspect_fields: vec![],
                    next_action_rule: None,
                    evidence_roles: vec![],
                },
            ],
            fallbacks: vec![],
            expected_outputs: vec![],
            trust_notes: vec![],
            support: RecipeSupport::Available,
        };
        let summary = recipe.summarize();
        assert_eq!(summary["id"], "generic_lookup");
        assert_eq!(summary["title"], "Generic Web Lookup");
        assert_eq!(summary["support"], "available");
        assert_eq!(
            summary["step_tools"],
            serde_json::json!(["web_search", "fetch"])
        );
        // Should NOT contain steps, fallbacks, trust_notes
        assert!(summary.get("steps").is_none());
        assert!(summary.get("fallbacks").is_none());
        assert!(summary.get("trust_notes").is_none());
    }
}

#[cfg(test)]
mod binding_tests {
    use super::*;

    fn action(template: serde_json::Value, source_ids: Vec<String>) -> AgentNextAction {
        AgentNextAction::new("fetch", "test_action", 1, template, source_ids, None)
    }

    #[test]
    fn repo_placeholders_bind_from_the_request() {
        let mut actions = vec![action(
            serde_json::json!({"query": "<search_query>", "owner": "<owner>", "repo": "<repo>", "focus": "<query>"}),
            vec![],
        )];
        let bindings = NextActionBindings {
            query: Some("search parallel walker".into()),
            owner: Some("BurntSushi".into()),
            repo: Some("ripgrep".into()),
            ..Default::default()
        };
        bind_next_actions(&mut actions, &bindings);
        assert_eq!(actions[0].input_template["query"], "search parallel walker");
        assert_eq!(actions[0].input_template["owner"], "BurntSushi");
        assert_eq!(actions[0].input_template["repo"], "ripgrep");
        assert_eq!(actions[0].input_template["focus"], "search parallel walker");
    }

    #[test]
    fn a_single_candidate_url_binds() {
        let mut actions = vec![action(
            serde_json::json!({"items": {"type": "web", "url": "<selected_url>"}}),
            vec!["src_a".into()],
        )];
        let mut bindings = NextActionBindings::default();
        bindings
            .url_by_source_id
            .insert("src_a".into(), "https://example.test/a".into());
        bind_next_actions(&mut actions, &bindings);
        assert_eq!(
            actions[0].input_template["items"]["url"],
            "https://example.test/a"
        );
    }

    #[test]
    fn a_multi_candidate_url_keeps_its_placeholder() {
        let mut actions = vec![action(
            serde_json::json!({"items": [{"type": "web", "url": "<selected_url>"}]}),
            vec!["src_a".into(), "src_b".into()],
        )];
        let mut bindings = NextActionBindings::default();
        bindings
            .url_by_source_id
            .insert("src_a".into(), "https://example.test/a".into());
        bind_next_actions(&mut actions, &bindings);
        assert_eq!(
            actions[0].input_template["items"][0]["url"],
            "<selected_url>"
        );
    }

    #[test]
    fn a_single_candidate_path_binds_from_its_own_card() {
        let mut actions = vec![action(
            serde_json::json!({"items": [{"type": "repo", "owner": "<owner>", "repo": "<repo>", "path": "<path>"}]}),
            vec!["src_a".into()],
        )];
        let mut bindings = NextActionBindings::default();
        bindings
            .path_by_source_id
            .insert("src_a".into(), "src/lib.rs".into());
        bind_next_actions(&mut actions, &bindings);
        assert_eq!(actions[0].input_template["items"][0]["path"], "src/lib.rs");
    }

    #[test]
    fn a_path_is_never_taken_from_another_card() {
        let mut actions = vec![action(
            serde_json::json!({"items": [{"type": "repo", "path": "<path>"}]}),
            vec!["src_b".into()],
        )];
        let mut bindings = NextActionBindings::default();
        bindings
            .path_by_source_id
            .insert("src_a".into(), "src/other.rs".into());
        bind_next_actions(&mut actions, &bindings);
        assert_eq!(actions[0].input_template["items"][0]["path"], "<path>");
    }

    #[test]
    fn a_multi_candidate_action_keeps_its_path_placeholder() {
        let mut actions = vec![action(
            serde_json::json!({"items": [{"type": "repo", "path": "<path>"}]}),
            vec!["src_a".into(), "src_b".into()],
        )];
        let mut bindings = NextActionBindings::default();
        bindings
            .path_by_source_id
            .insert("src_a".into(), "src/lib.rs".into());
        bind_next_actions(&mut actions, &bindings);
        assert_eq!(actions[0].input_template["items"][0]["path"], "<path>");
    }

    #[test]
    fn a_card_without_a_path_leaves_the_placeholder() {
        let mut actions = vec![action(
            serde_json::json!({"items": [{"type": "repo", "path": "<path>"}]}),
            vec!["src_a".into()],
        )];
        let mut bindings = NextActionBindings::default();
        bindings
            .url_by_source_id
            .insert("src_a".into(), "https://example.test/a".into());
        bind_next_actions(&mut actions, &bindings);
        assert_eq!(actions[0].input_template["items"][0]["path"], "<path>");
    }

    #[test]
    fn unknown_placeholders_and_absent_values_stay() {
        let mut actions = vec![action(
            serde_json::json!({"items": {"type": "repo", "path": "<path>"}, "query": "<search_query>"}),
            vec![],
        )];
        bind_next_actions(&mut actions, &NextActionBindings::default());
        assert_eq!(actions[0].input_template["items"]["path"], "<path>");
        assert_eq!(actions[0].input_template["query"], "<search_query>");
    }
}
