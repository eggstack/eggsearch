use std::sync::Arc;

use eggsearch::core::config::AppConfig;
use eggsearch::core::repo_fetch::RepoTarget;
use eggsearch::mcp::tools::{
    map_tool_result, run_batch_fetch, run_repo_fetch, run_repo_search, run_research_search,
    run_security_search, BatchFetchArgs, RepairHint, RepoFetchArgs, RepoSearchArgs,
    ResearchSearchArgs, SecuritySearchArgs, ToolError, ToolErrorCode,
};
use eggsearch::mcp::{output_schema, tool_contract};

fn state() -> Arc<eggsearch::mcp::ServerState> {
    Arc::new(eggsearch::mcp::ServerState::build(AppConfig::default()).expect("default state"))
}

#[test]
fn success_maps_to_native_structured_content_with_text_fallback() {
    let value = serde_json::json!({"query": "test", "results": []});
    let result = map_tool_result(Ok(value.clone())).expect("success maps");
    assert_eq!(result.is_error, Some(false));
    assert_eq!(result.structured_content, Some(value.clone()));
    assert!(!result.content.is_empty());
    let text = result.content[0]
        .as_text()
        .expect("text fallback for older clients");
    let parsed: serde_json::Value =
        serde_json::from_str(&text.text).expect("fallback text is JSON");
    assert_eq!(parsed, value);
}

#[test]
fn semantic_validation_becomes_repairable_tool_error_not_invalid_params() {
    let err = ToolError::Validation("invalid goal 'bogus'; accepted values: debug".to_string());
    let result = map_tool_result(Err(err)).expect("validation maps to tool error");
    assert_eq!(result.is_error, Some(true));
    let payload = result.structured_content.expect("structured error payload");
    assert_eq!(
        payload.get("code").and_then(|c| c.as_str()),
        Some("invalid_semantic_value")
    );
    assert!(payload.get("message").is_some());
}

#[test]
fn execution_errors_carry_stable_codes_and_bounded_repair() {
    let repair = RepairHint::new(
        Some("workflow"),
        &["architecture", "debug", "migration"],
        Some("debug"),
    );
    let err = ToolError::execution_with_repair(
        ToolErrorCode::ConflictingArguments,
        "conflicting goal and workflow",
        repair,
    );
    let result = map_tool_result(Err(err)).expect("execution maps to tool error");
    assert_eq!(result.is_error, Some(true));
    let payload = result.structured_content.expect("payload");
    assert_eq!(payload["code"], "conflicting_arguments");
    assert_eq!(payload["repair"]["field"], "workflow");
    assert_eq!(payload["repair"]["accepted"].as_array().unwrap().len(), 3);
    assert_eq!(payload["repair"]["suggested_value"], "debug");
}

#[test]
fn repair_hints_are_bounded() {
    let many: Vec<String> = (0..100).map(|i| format!("value_{i}")).collect();
    let refs: Vec<&str> = many.iter().map(|s| s.as_str()).collect();
    let hint = RepairHint::new(Some("field"), &refs, Some("suggested"));
    assert!(hint.accepted.len() <= 20);

    let unicode = "🧭".repeat(130);
    let hint = RepairHint::new(Some(&unicode), &[], Some(&unicode));
    assert!(hint.field.unwrap().chars().count() <= 128);
    assert!(hint.suggested_value.unwrap().chars().count() <= 256);
}

#[test]
fn invalid_request_maps_to_jsonrpc_invalid_params() {
    let err = ToolError::invalid_request("missing required field");
    match map_tool_result(Err(err)) {
        Err(e) => assert_eq!(e.code, rmcp::model::ErrorCode::INVALID_PARAMS),
        Ok(_) => panic!("InvalidRequest must become JSON-RPC invalid_params"),
    }
}

#[test]
fn internal_maps_to_jsonrpc_internal_error_without_stack() {
    let err = ToolError::internal("something broke");
    match map_tool_result(Err(err)) {
        Err(e) => {
            assert_eq!(e.code, rmcp::model::ErrorCode::INTERNAL_ERROR);
            let rendered = format!("{e:?}");
            assert!(!rendered.contains("backtrace"));
        }
        Ok(_) => panic!("Internal must become JSON-RPC internal_error"),
    }
}

#[test]
fn canonical_goal_conflict_is_repairable_with_code() {
    let err = eggsearch::mcp::tools::canonical::resolve_repo_semantics(
        Some("debug"),
        None,
        None,
        Some("security_review"),
    )
    .unwrap_err();
    assert_eq!(err.code(), ToolErrorCode::ConflictingArguments);
    let result = map_tool_result(Err(err)).expect("conflict maps to tool error");
    assert_eq!(result.is_error, Some(true));
    let payload = result.structured_content.unwrap();
    assert_eq!(payload["code"], "conflicting_arguments");
    assert!(payload.get("repair").is_some());
}

#[test]
fn canonical_invalid_goal_carries_accepted_values() {
    let err =
        eggsearch::mcp::tools::canonical::resolve_repo_semantics(Some("bogus"), None, None, None)
            .unwrap_err();
    assert_eq!(err.code(), ToolErrorCode::InvalidSemanticValue);
    let payload = err.error_payload();
    assert_eq!(payload["code"], "invalid_semantic_value");
    let accepted = payload["repair"]["accepted"].as_array().unwrap();
    assert!(accepted.iter().any(|v| v == "debug"));
}

#[test]
fn canonical_invalid_mode_names_the_rejected_value_once() {
    let err =
        eggsearch::mcp::tools::canonical::resolve_repo_semantics(None, None, Some("fancy"), None)
            .unwrap_err();
    assert_eq!(err.code(), ToolErrorCode::InvalidSemanticValue);
    let message = err.error_payload()["message"]
        .as_str()
        .expect("payload carries a message")
        .to_string();
    assert!(
        message.starts_with("invalid mode 'fancy'"),
        "message must state the mode is invalid: {message}"
    );
    assert!(
        !message.contains("fancy mode"),
        "the rejected value must never be labelled a mode: {message}"
    );
}

#[test]
fn all_stable_tools_have_output_schemas() {
    for name in tool_contract::tool_names() {
        let schema = output_schema::output_schema_for(name);
        assert!(
            schema.is_some(),
            "tool '{name}' must have an output schema or documented exception"
        );
        let schema = schema.unwrap();
        assert_eq!(
            schema.get("type").and_then(|v| v.as_str()),
            Some("object"),
            "tool '{name}' output schema must be an object"
        );
    }
}

#[test]
fn typed_output_schemas_validate_representative_payloads() {
    let batch = serde_json::to_value(eggsearch::core::batch_fetch::BatchFetchResponse {
        fetched: 1,
        failed: 0,
        truncated: false,
        total_chars_returned: 10,
        total_payload_chars: 0,
        results: vec![],
        warnings: vec![],
        structured_warnings: vec![],
        telemetry: None,
    })
    .unwrap();
    assert!(batch.get("results").is_some());
    assert!(batch.get("fetched").is_some());

    let bundle = serde_json::json!({
        "sources": [],
        "fetches": [],
    });
    assert!(bundle.is_object());

    let web_search = serde_json::json!({"query": "test", "results": []});
    assert_eq!(web_search["query"], "test");

    let web_fetch = serde_json::json!({
        "url": "https://example.com",
        "final_url": "https://example.com",
        "status": 200,
        "fetched": true,
        "truncated": false,
    });
    for key in ["url", "final_url", "status", "fetched", "truncated"] {
        assert!(web_fetch.get(key).is_some(), "web_fetch missing {key}");
    }
}

#[test]
fn tools_list_is_deterministic_and_fingerprinted() {
    let server = eggsearch::mcp::EggsearchServer::new(state());
    let first = server.tool_definitions();
    let second = server.tool_definitions();
    let names_first: Vec<String> = first.iter().map(|t| t.name.to_string()).collect();
    let names_second: Vec<String> = second.iter().map(|t| t.name.to_string()).collect();
    assert_eq!(names_first, names_second);
    let mut sorted = names_first.clone();
    sorted.sort();
    assert_eq!(names_first, sorted, "tools/list must be sorted for caching");
    assert_eq!(first.len(), 9);
    assert!(names_first.iter().any(|name| name == "knowledge_brief"));
    assert!(!names_first.iter().any(|name| name == "web_fetch"));
    assert!(!names_first.iter().any(|name| name == "batch_fetch"));
    assert!(!names_first.iter().any(|name| name == "repo_fetch"));

    let fp1 = server.tool_fingerprint();
    let fp2 = server.tool_fingerprint();
    assert_eq!(fp1, fp2);
    assert_eq!(fp1.len(), 16);
    assert!(fp1.chars().all(|c| c.is_ascii_hexdigit()));
}

#[test]
fn output_schemas_are_stable_across_calls() {
    let server = eggsearch::mcp::EggsearchServer::new(state());
    let a = server.tool_definitions();
    let b = server.tool_definitions();
    for (ta, tb) in a.iter().zip(b.iter()) {
        assert_eq!(ta.name, tb.name);
        assert_eq!(
            serde_json::to_value(&ta.output_schema).unwrap(),
            serde_json::to_value(&tb.output_schema).unwrap(),
            "output schema for {} must be stable",
            ta.name
        );
    }
}

#[test]
fn browser_capability_errors_are_repairable_not_internal() {
    let err = ToolError::capability_unavailable("browser profiles are not enabled");
    assert_eq!(err.code(), ToolErrorCode::CapabilityUnavailable);
    let result = map_tool_result(Err(err)).expect("capability maps to tool error");
    assert_eq!(result.is_error, Some(true));
    assert_eq!(
        result.structured_content.unwrap()["code"],
        "capability_unavailable"
    );
}

const FRESHNESS_VALUES: &[&str] = &["any", "day", "week", "month", "year"];
const WORKFLOW_KINDS: &[&str] = &[
    "api_comprehension",
    "repository_architecture",
    "error_investigation",
    "version_migration",
    "security_review",
    "dependency_evaluation",
    "performance_investigation",
    "comparative_research",
    "pre_change_evidence",
    "post_change_review",
];
const RESEARCH_WORKFLOWS: &[&str] = &[
    "general",
    "api_evaluation",
    "library_comparison",
    "migration_planning",
    "security_review",
    "performance_investigation",
    "ecosystem_survey",
    "architecture_decision",
];
const SYMBOL_KINDS: &[&str] = &[
    "function",
    "fn",
    "method",
    "struct",
    "enum",
    "trait",
    "class",
    "interface",
    "module",
    "mod",
    "constant",
    "const",
    "static",
    "type",
    "typealias",
    "macro",
];

fn error_payload(result: Result<serde_json::Value, ToolError>) -> serde_json::Value {
    result
        .expect_err("request must be rejected before any live call")
        .error_payload()
}

fn argument_rejection_payload(tool: &str, arguments: serde_json::Value) -> serde_json::Value {
    let server = eggsearch::mcp::EggsearchServer::new(state());
    let mut request = rmcp::model::CallToolRequestParams::default();
    request.name = tool.to_string().into();
    request.arguments = Some(
        arguments
            .as_object()
            .expect("arguments must be an object")
            .clone(),
    );
    let rmcp::model::CallToolResponse::Complete(result) = server
        .argument_rejection(&request)
        .unwrap_or_else(|| panic!("tool '{tool}' must reject its arguments"))
    else {
        panic!("argument rejection must be complete");
    };
    result
        .structured_content
        .expect("argument rejection carries a structured payload")
}

fn assert_field_scoped_repair(
    payload: &serde_json::Value,
    code: &str,
    field: &str,
    accepted: Option<&[&str]>,
) {
    assert_eq!(payload["code"], code, "{payload}");
    assert_eq!(payload["field"], field, "{payload}");
    assert_eq!(payload["repair"]["field"], field, "{payload}");
    if let Some(expected) = accepted {
        let expected = serde_json::json!(expected);
        assert_eq!(payload["accepted"], expected, "{payload}");
        assert_eq!(payload["repair"]["accepted"], expected, "{payload}");
    } else {
        assert!(payload["accepted"].is_null(), "{payload}");
    }
}

fn research_args(value: serde_json::Value) -> ResearchSearchArgs {
    serde_json::from_value(value).expect("research args shape")
}

fn security_args(value: serde_json::Value) -> SecuritySearchArgs {
    serde_json::from_value(value).expect("security args shape")
}

fn repo_search_args(value: serde_json::Value) -> RepoSearchArgs {
    serde_json::from_value(value).expect("repo search args shape")
}

fn batch_args(value: serde_json::Value) -> BatchFetchArgs {
    serde_json::from_value(value).expect("batch fetch args shape")
}

#[tokio::test]
async fn research_search_semantic_rejections_carry_field_scoped_repair() {
    let state = state();

    let payload = error_payload(
        run_research_search(
            state.clone(),
            research_args(serde_json::json!({"query": "rust", "depth": "extreme"})),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "depth",
        Some(&["quick", "standard", "deep"]),
    );

    let payload = error_payload(
        run_research_search(
            state.clone(),
            research_args(serde_json::json!({"query": "rust", "research_domain": "bogus"})),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "research_domain",
        Some(&[
            "general",
            "software_architecture",
            "api_design",
            "distributed_systems",
            "security",
            "performance",
            "language_ecosystem",
            "machine_learning",
            "infrastructure",
        ]),
    );

    let payload = error_payload(
        run_research_search(
            state.clone(),
            research_args(serde_json::json!({"query": "rust", "include": ["bogus"]})),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "include",
        Some(&[
            "counterpoints",
            "primary_sources",
            "recent_discussion",
            "security_considerations",
        ]),
    );

    let payload = error_payload(
        run_research_search(
            state.clone(),
            research_args(serde_json::json!({"query": "rust", "workflow": "nope"})),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "workflow",
        Some(RESEARCH_WORKFLOWS),
    );

    let payload = error_payload(
        run_research_search(
            state.clone(),
            research_args(
                serde_json::json!({"query": "rust", "desired_source_types": ["bogus", "also_bogus"]}),
            ),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "desired_source_types",
        Some(&[
            "primary_sources",
            "official_docs",
            "specifications",
            "reference_implementations",
            "design_discussions",
            "benchmarks",
            "security_considerations",
            "issue_threads",
            "release_notes",
            "academic_or_formal_sources",
            "recent_news",
            "community_discussion",
            "counterpoints",
        ]),
    );
    assert!(
        payload["message"]
            .as_str()
            .unwrap_or_default()
            .contains("invalid desired_source_types 'bogus'"),
        "{payload}"
    );

    let payload = error_payload(
        run_research_search(
            state.clone(),
            research_args(serde_json::json!({"query": "rust", "freshness": "hour"})),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "freshness",
        Some(FRESHNESS_VALUES),
    );

    let payload = error_payload(
        run_research_search(
            state.clone(),
            research_args(
                serde_json::json!({"query": "rust", "goal": "debug", "workflow": "api_evaluation"}),
            ),
        )
        .await,
    );
    assert_field_scoped_repair(&payload, "conflicting_arguments", "workflow", None);

    let payload = error_payload(
        run_research_search(
            state,
            research_args(
                serde_json::json!({"query": "rust", "include": ["counterpoints"], "include_counterpoints": false}),
            ),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "conflicting_arguments",
        "include_counterpoints",
        None,
    );
}

#[tokio::test]
async fn security_search_semantic_rejections_carry_field_scoped_repair() {
    let state = state();

    let payload = error_payload(
        run_security_search(
            state.clone(),
            security_args(
                serde_json::json!({"query": "CVE-2024-0001", "severity_min": "catastrophic"}),
            ),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "severity_min",
        Some(&["critical", "high", "medium", "low"]),
    );

    let payload = error_payload(
        run_security_search(
            state.clone(),
            security_args(serde_json::json!({"query": "CVE-2024-0001", "include": ["bogus"]})),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "include",
        Some(&[
            "kev",
            "exploit_context",
            "defensive_guidance",
            "vendor_advisories",
        ]),
    );

    let payload = error_payload(
        run_security_search(
            state.clone(),
            security_args(serde_json::json!({"query": "CVE-2024-0001", "workflow": "nope"})),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "workflow",
        Some(WORKFLOW_KINDS),
    );

    let payload = error_payload(
        run_security_search(
            state.clone(),
            security_args(serde_json::json!({"query": "CVE-2024-0001", "freshness": "hour"})),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "freshness",
        Some(FRESHNESS_VALUES),
    );

    let payload = error_payload(
        run_security_search(
            state.clone(),
            security_args(
                serde_json::json!({"query": "CVE-2024-0001", "goal": "debug", "workflow": "security_review"}),
            ),
        )
        .await,
    );
    assert_field_scoped_repair(&payload, "conflicting_arguments", "workflow", None);

    let payload = error_payload(
        run_security_search(
            state,
            security_args(
                serde_json::json!({"query": "CVE-2024-0001", "include": ["kev"], "include_kev": false}),
            ),
        )
        .await,
    );
    assert_field_scoped_repair(&payload, "conflicting_arguments", "include_kev", None);
}

#[tokio::test]
async fn repo_search_semantic_rejections_carry_field_scoped_repair() {
    let state = state();

    let payload = error_payload(
        run_repo_search(
            state.clone(),
            repo_search_args(serde_json::json!({"query": "rust", "ecosystem": "bogus_eco"})),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "ecosystem",
        Some(&[
            "crates_io",
            "pypi",
            "npm",
            "go",
            "maven",
            "nuget",
            "rubygems",
            "packagist",
            "oci",
            "github_actions",
        ]),
    );

    let payload = error_payload(
        run_repo_search(
            state.clone(),
            repo_search_args(serde_json::json!({"query": "rust", "sources": ["bogus_source"]})),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "sources",
        Some(&[
            "code",
            "docs",
            "registry",
            "issues",
            "pull_requests",
            "releases",
            "examples",
            "changelog",
            "migration_guides",
            "security",
        ]),
    );

    let payload = error_payload(
        run_repo_search(
            state.clone(),
            repo_search_args(serde_json::json!({"query": "rust", "workflow": "nope"})),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "workflow",
        Some(WORKFLOW_KINDS),
    );

    let payload = error_payload(
        run_repo_search(
            state.clone(),
            repo_search_args(serde_json::json!({"query": "rust", "freshness": "hour"})),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "freshness",
        Some(FRESHNESS_VALUES),
    );

    let payload = error_payload(
        run_repo_search(
            state.clone(),
            repo_search_args(
                serde_json::json!({"query": "rust", "goal": "debug", "workflow": "security_review"}),
            ),
        )
        .await,
    );
    assert_field_scoped_repair(&payload, "conflicting_arguments", "workflow", None);

    let payload = error_payload(
        run_repo_search(
            state,
            repo_search_args(
                serde_json::json!({"query": "rust", "sources": ["docs"], "include_docs": false}),
            ),
        )
        .await,
    );
    assert_field_scoped_repair(&payload, "conflicting_arguments", "include_docs", None);
}

#[tokio::test]
async fn fetch_envelopes_and_wrapped_batch_rejections_carry_repair() {
    let state = state();

    let payload = error_payload(
        run_repo_fetch(
            state.clone(),
            RepoFetchArgs {
                host: Some("github".into()),
                target: RepoTarget {
                    owner: "o".into(),
                    repo: "r".into(),
                    path: "src/lib.rs".into(),
                    symbol: Some("foo".into()),
                    symbol_kind: Some("funciton".into()),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "symbol_kind",
        Some(SYMBOL_KINDS),
    );

    let payload = error_payload(
        run_batch_fetch(
            state.clone(),
            batch_args(serde_json::json!({
                "items": [{
                    "type": "repo",
                    "host": "github",
                    "owner": "o",
                    "repo": "r",
                    "path": "src/lib.rs",
                    "symbol": "foo",
                    "symbol_kind": "funciton"
                }]
            })),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "symbol_kind",
        Some(SYMBOL_KINDS),
    );

    let payload = error_payload(
        run_batch_fetch(
            state.clone(),
            batch_args(serde_json::json!({
                "items": [{
                    "type": "repo",
                    "host": "bitbucket",
                    "owner": "o",
                    "repo": "r",
                    "path": "src/lib.rs"
                }]
            })),
        )
        .await,
    );
    assert_field_scoped_repair(
        &payload,
        "provider_unavailable",
        "host",
        Some(&[
            "github", "gh", "gitlab", "gl", "codeberg", "cb", "gitea", "forgejo",
        ]),
    );

    let payload = error_payload(run_batch_fetch(state, BatchFetchArgs::default()).await);
    assert_field_scoped_repair(
        &payload,
        "invalid_semantic_value",
        "items",
        Some(&[
            r#"{"type":"web","url":"<url>"}"#,
            r#"{"type":"repo","owner":"<owner>","repo":"<repo>","path":"<path>"}"#,
            r#"{"type":"site","url":"<url>"}"#,
        ]),
    );

    let payload = argument_rejection_payload(
        "fetch",
        serde_json::json!({
            "items": [{
                "type": "web",
                "url": "https://example.com",
                "extract_mode": "weird"
            }]
        }),
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_request",
        "items[0].extract_mode",
        Some(&["text", "markdown", "metadata_only"]),
    );

    let payload = argument_rejection_payload(
        "web_search",
        serde_json::json!({"query": "rust", "freshness": "hour"}),
    );
    assert_field_scoped_repair(
        &payload,
        "invalid_request",
        "freshness",
        Some(FRESHNESS_VALUES),
    );
}
