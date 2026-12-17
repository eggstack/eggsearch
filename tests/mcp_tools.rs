#![allow(unused_imports, dead_code)]
//! MCP tool surface registration.
//!
//! Behavior-oriented suite partitioned from the historical `integration.rs` mega-suite.

mod support;

use support::*;

use std::sync::Arc;

use eggsearch::core::config::{AppConfig, Mode};
use eggsearch::core::fetch::ExtractMode;
use eggsearch::core::workflow::RecipeDetail;
use eggsearch::mcp::state::ServerState;
use eggsearch::mcp::tools::{
    run_batch_fetch, run_provider_status, run_repo_fetch, run_repo_map, run_web_fetch,
    run_web_search, BatchFetchArgs, ProviderStatusArgs, RepoFetchArgs, RepoMapArgs, WebFetchArgs,
    WebSearchArgs,
};
#[cfg(feature = "mock")]
use eggsearch::mcp::tools::{
    run_repo_search, run_security_search, RepoSearchArgs, SecuritySearchArgs,
};
use rmcp::ServerHandler;

#[cfg(feature = "mock")]
use eggsearch::meta::mock::{
    mock_engines, MockEngine, MockFailure, MockResult, RecordingMockEngine,
};
#[cfg(feature = "mock")]
use eggsearch::meta::MetadataSearchAdapter;
use std::fs;
use std::time::Duration;

fn state_with_default() -> Arc<ServerState> {
    Arc::new(ServerState::build(AppConfig::default()).expect("default state"))
}

fn state_with_localhost() -> Arc<ServerState> {
    let mut cfg = AppConfig::default();
    cfg.fetch.allow_localhost = true;
    cfg.fetch.allow_private_network = true;
    Arc::new(ServerState::build(cfg).expect("state builds"))
}

fn state_with_mode_off() -> Arc<ServerState> {
    let mut cfg = AppConfig::default();
    cfg.search.mode = Mode::Off;
    Arc::new(ServerState::build(cfg).expect("off state"))
}

fn state_with_github_api_base(base_url: String) -> Arc<ServerState> {
    let mut cfg = AppConfig::default();
    cfg.fetch.allow_localhost = true;
    cfg.fetch.allow_private_network = true;
    cfg.search.api.insert(
        "github_code".to_string(),
        eggsearch::core::config::ApiProviderConfig {
            enabled: false,
            api_key_env: None,
            base_url: Some(base_url),
        },
    );
    Arc::new(ServerState::build(cfg).expect("repo_map state"))
}

fn tool_argument_rejection(
    server: &eggsearch::mcp::EggsearchServer,
    name: &str,
    arguments: serde_json::Value,
) -> serde_json::Value {
    let mut request = rmcp::model::CallToolRequestParams::default();
    request.name = name.to_string().into();
    request.arguments = arguments.as_object().cloned();
    let response = server
        .argument_rejection(&request)
        .unwrap_or_else(|| panic!("{name} accepted rejected arguments: {arguments}"));
    let rmcp::model::CallToolResponse::Complete(result) = response else {
        panic!("{name} returned a non-complete rejection")
    };
    assert_eq!(
        result.is_error,
        Some(true),
        "{name} must be an error result"
    );
    result
        .structured_content
        .unwrap_or_else(|| panic!("{name} rejection must be structured"))
}

fn tool_argument_is_accepted(
    server: &eggsearch::mcp::EggsearchServer,
    name: &str,
    arguments: serde_json::Value,
) -> bool {
    let mut request = rmcp::model::CallToolRequestParams::default();
    request.name = name.to_string().into();
    request.arguments = arguments.as_object().cloned();
    server.argument_rejection(&request).is_none()
}

#[tokio::test]
async fn site_inventory_warning_distinguishes_unsupported_text_from_xml_parse_break() {
    use eggsearch::core::batch_fetch::BatchFetchItem;
    use eggsearch::mcp::tools::BatchFetchArgs;
    use httpmock::prelude::*;

    async fn discover(url: String) -> serde_json::Value {
        run_batch_fetch(
            state_with_localhost(),
            BatchFetchArgs {
                items: vec![BatchFetchItem::Site {
                    url,
                    limit: None,
                    include_subdomains: Some(false),
                    link_discovery: Some(false),
                    normalize_query: None,
                }],
                ..Default::default()
            },
        )
        .await
        .expect("site inventory request succeeds")
    }

    let unsupported = MockServer::start();
    let unsupported_base = unsupported.url("/").trim_end_matches('/').to_string();
    let unsupported_robots = format!("User-agent: *\nSitemap: {unsupported_base}/sitemap.txt\n");
    unsupported.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(unsupported_robots);
    });
    unsupported.mock(|when, then| {
        when.method(GET).path("/sitemap.txt");
        then.status(200).body(vec![0x00, 0xff, 0x1b]);
    });
    let unsupported_response = discover(format!("{unsupported_base}/")).await;
    assert_eq!(
        unsupported_response["results"][0]["response"]["site_map"]["empty_state_reason"],
        "sitemap_format_unsupported"
    );
    assert_eq!(
        unsupported_response["results"][0]["response"]["warnings"][0],
        "site_map_sitemap_format_unsupported: sitemap is neither supported XML nor a plain-text URL list"
    );

    let malformed = MockServer::start();
    let malformed_base = malformed.url("/").trim_end_matches('/').to_string();
    let malformed_robots = format!("User-agent: *\nSitemap: {malformed_base}/sitemap.xml\n");
    malformed.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(malformed_robots);
    });
    malformed.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200).body("<urlset><url>");
    });
    let malformed_response = discover(format!("{malformed_base}/")).await;
    assert_eq!(
        malformed_response["results"][0]["response"]["site_map"]["empty_state_reason"],
        "parse_break"
    );
    assert_eq!(
        malformed_response["results"][0]["response"]["warnings"][0],
        "site_map_parse_break: sitemap XML could not be parsed"
    );
}

#[test]
fn invalid_search_intent_repair_lists_the_message_vocabulary() {
    let server = eggsearch::mcp::EggsearchServer::new(state_with_default());
    let error = tool_argument_rejection(
        &server,
        "web_search",
        serde_json::json!({"query": "rust", "intent": "comparison"}),
    );
    let accepted =
        serde_json::json!(["web", "docs", "code", "issues", "releases", "security", "news"]);
    assert_eq!(error["code"], "invalid_request");
    assert_eq!(error["field"], "intent");
    assert_eq!(error["repair"]["field"], "intent");
    assert_eq!(error["accepted"], accepted);
    assert_eq!(error["repair"]["accepted"], accepted);
    assert!(error["message"]
        .as_str()
        .unwrap()
        .contains("valid values: web, docs, code, issues, releases, security, news"));
}

#[tokio::test]
async fn invalid_cutoff_precision_repair_lists_the_message_vocabulary() {
    let error = eggsearch::mcp::tools::run_knowledge_brief(
        state_with_default(),
        eggsearch::mcp::tools::KnowledgeBriefArgs {
            topic: "rust releases".to_string(),
            refresh: Some("index".to_string()),
            cutoff_override: Some(eggsearch::core::knowledge_delta::CutoffOverrideInput {
                date: "2024".to_string(),
                precision: "decade".to_string(),
                source: "caller".to_string(),
                reason: "regression test".to_string(),
            }),
            ..Default::default()
        },
    )
    .await
    .expect_err("invalid precision is rejected before retrieval");
    let payload = error.error_payload();
    let accepted = serde_json::json!(["day", "month", "year", "unknown"]);
    assert_eq!(payload["code"], "invalid_semantic_value");
    assert_eq!(payload["field"], "cutoff_override.precision");
    assert_eq!(payload["repair"]["field"], "cutoff_override.precision");
    assert_eq!(
        payload["message"],
        "cutoff_override: precision must be day, month, year, or unknown"
    );
    assert_eq!(payload["accepted"], accepted);
    assert_eq!(payload["repair"]["accepted"], accepted);
}

#[tokio::test]
async fn mutually_exclusive_search_knobs_name_the_later_field_and_both_values() {
    let args: WebSearchArgs = serde_json::from_value(serde_json::json!({
        "query": "rust releases",
        "freshness": "year",
        "date_range": {"start": "2024-01-01", "end": "2024-01-31"}
    }))
    .expect("search arguments deserialize");
    let error = run_web_search(state_with_default(), args)
        .await
        .expect_err("date range conflicts with freshness");
    let payload = error.error_payload();
    let accepted = serde_json::json!(["date_range", "freshness"]);
    assert_eq!(payload["code"], "invalid_semantic_value");
    assert_eq!(payload["field"], "date_range");
    assert_eq!(payload["repair"]["field"], "date_range");
    assert_eq!(
        payload["message"],
        "invalid query: date_range and freshness are mutually exclusive"
    );
    assert_eq!(payload["accepted"], accepted);
    assert_eq!(payload["repair"]["accepted"], accepted);
}

#[tokio::test]
async fn overlapping_domain_rejection_names_both_repair_fields() {
    let args = serde_json::from_value::<WebSearchArgs>(serde_json::json!({
        "query": "rust",
        "include_domains": ["example.com"],
        "exclude_domains": ["example.com"]
    }))
    .expect("search arguments deserialize");
    let error = run_web_search(state_with_default(), args)
        .await
        .expect_err("overlapping domain filters are rejected");
    let payload = error.error_payload();
    assert_eq!(payload["code"], "invalid_semantic_value");
    assert_eq!(payload["field"], "include_domains");
    assert_eq!(
        payload["accepted"],
        serde_json::json!(["include_domains", "exclude_domains"])
    );
}

async fn web_search_repair(args: serde_json::Value) -> serde_json::Value {
    let args = serde_json::from_value::<WebSearchArgs>(args).expect("search arguments deserialize");
    run_web_search(state_with_default(), args)
        .await
        .expect_err("invalid search arguments")
        .error_payload()
}

fn assert_repair(payload: &serde_json::Value, message: &str, field: &str, accepted: &[&str]) {
    let accepted = serde_json::json!(accepted);
    assert_eq!(payload["code"], "invalid_semantic_value", "{payload}");
    assert_eq!(payload["message"], message, "{payload}");
    assert_eq!(payload["field"], field, "{payload}");
    assert_eq!(payload["accepted"], accepted, "{payload}");
    assert_eq!(payload["repair"]["field"], field, "{payload}");
    assert_eq!(payload["repair"]["accepted"], accepted, "{payload}");
}

#[tokio::test]
async fn invalid_domain_filter_entries_name_the_offending_list() {
    let include = web_search_repair(serde_json::json!({
        "query": "rust",
        "include_domains": ["https://github.com"]
    }))
    .await;
    assert_repair(
        &include,
        "invalid query: invalid include_domains entry: domain 'https://github.com' must not contain a scheme",
        "include_domains",
        &["lowercase hostnames"],
    );
    let exclude = web_search_repair(serde_json::json!({
        "query": "rust",
        "exclude_domains": ["github.com:443"]
    }))
    .await;
    assert_repair(
        &exclude,
        "invalid query: invalid exclude_domains entry: domain 'github.com:443' must not contain a port",
        "exclude_domains",
        &["lowercase hostnames"],
    );
    let empty_query = web_search_repair(serde_json::json!({"query": "   "})).await;
    assert_repair(
        &empty_query,
        "invalid query: query must not be empty",
        "query",
        &["non-empty query"],
    );
    let zero_max = web_search_repair(serde_json::json!({"query": "rust", "max_results": 0})).await;
    assert_repair(
        &zero_max,
        "invalid query: max_results must be > 0",
        "max_results",
        &["an integer greater than 0"],
    );
    let overlap = web_search_repair(serde_json::json!({
        "query": "rust",
        "include_domains": ["example.com"],
        "exclude_domains": ["example.com"]
    }))
    .await;
    assert_repair(
        &overlap,
        "invalid query: domain 'example.com' appears in both include_domains and exclude_domains",
        "include_domains",
        &["include_domains", "exclude_domains"],
    );
}

#[tokio::test]
async fn overlong_domain_filter_lists_name_the_list_limit() {
    let include: Vec<String> = (0..33).map(|i| format!("d{i}.example.com")).collect();
    let include = web_search_repair(serde_json::json!({
        "query": "rust",
        "include_domains": include
    }))
    .await;
    assert_repair(
        &include,
        "invalid query: include_domains must contain <= 32 entries",
        "include_domains",
        &["at most 32 entries"],
    );
    let exclude: Vec<String> = (0..33).map(|i| format!("d{i}.example.com")).collect();
    let exclude = web_search_repair(serde_json::json!({
        "query": "rust",
        "exclude_domains": exclude
    }))
    .await;
    assert_repair(
        &exclude,
        "invalid query: exclude_domains must contain <= 32 entries",
        "exclude_domains",
        &["at most 32 entries"],
    );
}

#[tokio::test]
async fn invalid_language_and_region_repairs_name_their_field() {
    let language = web_search_repair(serde_json::json!({"query": "rust", "language": "x"})).await;
    assert_repair(
        &language,
        "invalid query: invalid language: language must be 2-32 chars",
        "language",
        &["a 2-32 character language tag (for example en or en-US)"],
    );
    let region = web_search_repair(serde_json::json!({"query": "rust", "region": "U"})).await;
    assert_repair(
        &region,
        "invalid query: invalid region: region must be 2-32 chars",
        "region",
        &["a 2-32 character region code (for example US or GB)"],
    );
}

#[tokio::test]
async fn malformed_date_range_names_date_range() {
    let malformed = web_search_repair(serde_json::json!({
        "query": "rust",
        "date_range": {"start": "2024-13-40", "end": "2024-01-01"}
    }))
    .await;
    assert_repair(
        &malformed,
        "invalid query: invalid date '2024-13-40'; expected YYYY-MM-DD",
        "date_range",
        &["YYYY-MM-DD"],
    );
    let reversed = web_search_repair(serde_json::json!({
        "query": "rust",
        "date_range": {"start": "2024-06-02", "end": "2024-06-01"}
    }))
    .await;
    assert_repair(
        &reversed,
        "invalid query: date_range start must be <= end",
        "date_range",
        &["a start date at or before the end date"],
    );
}

#[test]
fn empty_evidence_bundle_names_both_input_fields() {
    let args =
        serde_json::from_value::<eggsearch::mcp::tools::EvidenceBundleArgs>(serde_json::json!({}))
            .expect("empty bundle arguments deserialize");
    let error = eggsearch::mcp::tools::run_build_evidence_bundle(args)
        .expect_err("empty evidence bundle is rejected");
    let payload = error.error_payload();
    assert_eq!(payload["code"], "invalid_semantic_value");
    assert_eq!(payload["field"], "sources");
    assert_eq!(
        payload["accepted"],
        serde_json::json!(["sources", "fetches"])
    );
}

#[tokio::test]
async fn retain_without_an_enabled_index_names_its_repair() {
    let args =
        serde_json::from_value::<eggsearch::mcp::tools::KnowledgeBriefArgs>(serde_json::json!({
            "topic": "rust releases",
            "refresh": "index",
            "retain": true
        }))
        .expect("knowledge brief arguments deserialize");
    let error = eggsearch::mcp::tools::run_knowledge_brief(state_with_default(), args)
        .await
        .expect_err("retain requires an enabled index");
    let payload = error.error_payload();
    assert_eq!(payload["code"], "invalid_semantic_value");
    assert_eq!(payload["field"], "retain");
    assert_eq!(payload["accepted"], serde_json::json!(["false"]));
    let message = payload["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("[knowledge_delta.index].enabled"),
        "the retain rejection must name the config section: {message}"
    );
    assert!(
        message.contains("restart"),
        "the retain rejection must name the enable-and-restart step: {message}"
    );
    assert!(
        !message.contains("a live call does not open the index"),
        "the retain rejection must not imply the request can open the index: {message}"
    );
}

#[tokio::test]
async fn invalid_fetch_scheme_names_the_accepted_url_forms() {
    let args = serde_json::from_value::<BatchFetchArgs>(serde_json::json!({
        "items": [{"type": "web", "url": "file:///tmp/private"}]
    }))
    .expect("batch fetch arguments deserialize");
    let error = run_batch_fetch(state_with_default(), args)
        .await
        .expect_err("non-HTTP(S) fetch URL is rejected");
    let payload = error.error_payload();
    assert_eq!(payload["code"], "locator_invalid");
    assert_eq!(payload["field"], "url");
    assert_eq!(
        payload["accepted"],
        serde_json::json!(["http://", "https://"])
    );
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn security_package_without_ecosystem_names_the_ecosystem_repair() {
    let error = run_security_search(
        state_with_default(),
        SecuritySearchArgs {
            package: Some("openssl".to_string()),
            version: Some("3.0.0".to_string()),
            ..Default::default()
        },
    )
    .await
    .expect_err("a package without an ecosystem cannot identify advisories");
    let payload = error.error_payload();
    let accepted = serde_json::json!([
        "crates_io",
        "pypi",
        "npm",
        "go",
        "maven",
        "nuget",
        "rubygems",
        "packagist",
        "oci",
        "github_actions"
    ]);
    assert_eq!(payload["code"], "invalid_semantic_value");
    assert_eq!(payload["field"], "ecosystem");
    assert_eq!(payload["accepted"], accepted);
    assert_eq!(payload["repair"]["field"], "ecosystem");
    assert_eq!(payload["repair"]["accepted"], accepted);
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn empty_security_query_without_package_keeps_the_query_repair() {
    let error = run_security_search(
        state_with_default(),
        SecuritySearchArgs {
            query: Some("   ".to_string()),
            ..Default::default()
        },
    )
    .await
    .expect_err("an empty query without identifiers is rejected");
    let payload = error.error_payload();
    assert_eq!(payload["code"], "invalid_semantic_value");
    assert_eq!(payload["field"], "query");
    assert_ne!(payload["field"], "ecosystem");
    assert!(payload["message"]
        .as_str()
        .is_some_and(|message| message.contains("security_search requires a non-empty query")));
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn empty_security_query_with_blank_identifiers_dispatches_nothing() {
    let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let engine = eggsearch::meta::mock::CountingMockEngine::new(
        "mock_a",
        Vec::new(),
        std::sync::Arc::clone(&calls),
    );
    let state = state_with_arc_engines(
        test_cfg(),
        vec![engine.into_engine()],
        std::time::Duration::from_secs(5),
    );
    let error = run_security_search(
        state,
        SecuritySearchArgs {
            query: Some(String::new()),
            cve_id: Some(String::new()),
            ghsa_id: Some(String::new()),
            osv_id: Some(String::new()),
            rustsec_id: Some(String::new()),
            package: Some(String::new()),
            ecosystem: Some(String::new()),
            max_results: Some(5),
            providers: vec!["mock_a".to_string()],
            ..Default::default()
        },
    )
    .await
    .expect_err("blank selector fields cannot replace a non-empty query");
    let payload = error.error_payload();
    assert_eq!(payload["code"], "invalid_semantic_value");
    assert_eq!(payload["field"], "query");
    assert_eq!(payload["accepted"], serde_json::json!(["non-empty query"]));
    assert_eq!(payload["repair"]["field"], "query");
    assert_eq!(
        payload["repair"]["accepted"],
        serde_json::json!(["non-empty query"])
    );
    assert_eq!(
        calls.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "validation must reject before dispatching any provider"
    );
}

#[test]
fn invalid_legacy_urls_items_list_the_accepted_shapes() {
    let server = eggsearch::mcp::EggsearchServer::new(state_with_default());
    let error = tool_argument_rejection(
        &server,
        "batch_fetch",
        serde_json::json!({"urls": ["https://example.com"]}),
    );
    let accepted = serde_json::json!([
        r#"{"type":"web","url":"<url>"}"#,
        r#"{"type":"repo","owner":"<owner>","repo":"<repo>","path":"<path>"}"#,
        r#"{"type":"site","url":"<url>"}"#,
    ]);
    assert_eq!(error["code"], "invalid_request");
    assert_eq!(error["field"], "urls");
    assert_eq!(error["repair"]["field"], "urls");
    assert_eq!(error["accepted"], accepted);
    assert_eq!(error["repair"]["accepted"], accepted);
    let message = error["message"]
        .as_str()
        .expect("the rejection carries its message");
    for shape in [r#"type: "web""#, r#"type: "repo""#, r#"type: "site""#] {
        assert!(
            message.contains(shape),
            "the rejection must name the tagged shapes; {shape} is missing: {message}"
        );
    }
    assert!(
        !message.contains("BatchFetchItem"),
        "the rejection must not name the internal enum: {message}"
    );
}

#[tokio::test]
async fn item_errors_state_their_code_once_on_fetch_batch_fetch_and_repo_fetch() {
    use eggsearch::core::batch_fetch::BatchFetchItem;

    const TARGET: &str = "http://127.0.0.1:9/m051";
    const CODE: &str = "private_network_blocked:";

    fn repo_target() -> eggsearch::core::repo_fetch::RepoTarget {
        eggsearch::core::repo_fetch::RepoTarget {
            owner: "m051-owner".to_string(),
            repo: "m051-repo".to_string(),
            ref_name: Some("main".to_string()),
            path: "src/lib.rs".to_string(),
            ..Default::default()
        }
    }

    fn code_occurrences(message: &str) -> usize {
        message.matches(CODE).count()
    }

    let direct = run_web_fetch(
        state_with_default(),
        WebFetchArgs {
            url: TARGET.to_string(),
            ..Default::default()
        },
    )
    .await
    .expect_err("a loopback target is blocked before any request");
    let direct_message = direct.error_payload()["message"]
        .as_str()
        .expect("the direct failure carries a message")
        .to_string();
    assert_eq!(
        code_occurrences(&direct_message),
        1,
        "the direct item error states its code once: {direct_message}"
    );

    let web_item: BatchFetchItem =
        serde_json::from_value(serde_json::json!({"type": "web", "url": TARGET}))
            .expect("web item");
    let batch = run_batch_fetch(
        state_with_default(),
        BatchFetchArgs {
            items: vec![web_item],
            ..Default::default()
        },
    )
    .await
    .expect("an item failure keeps the batch envelope");
    let web_error = batch["results"][0]["error"]
        .as_str()
        .expect("the web item carries its error")
        .to_string();
    assert_eq!(batch["results"][0]["ok"], false, "{batch}");
    assert_eq!(
        code_occurrences(&web_error),
        1,
        "the web item error states its code once: {web_error}"
    );
    assert_eq!(
        eggsearch::mcp::tools::map_tool_result(Ok(batch.clone()))
            .expect("the item envelope maps")
            .is_error,
        Some(false),
        "an item failure keeps isError false: {batch}"
    );

    let repo = run_repo_fetch(
        state_with_default(),
        RepoFetchArgs {
            host: Some("github".to_string()),
            target: repo_target(),
            timeout_ms: None,
            test_fetch_url: Some(TARGET.to_string()),
            response_detail: None,
        },
    )
    .await
    .expect_err("a loopback target is blocked before any request");
    let repo_message = repo.error_payload()["message"]
        .as_str()
        .expect("the repo failure carries a message")
        .to_string();
    assert_eq!(
        code_occurrences(&repo_message),
        1,
        "the repo item error states its code once: {repo_message}"
    );

    let mut gitea_config = AppConfig::default();
    gitea_config.search.api.insert(
        "gitea".to_string(),
        eggsearch::core::config::ApiProviderConfig {
            enabled: false,
            api_key_env: None,
            base_url: Some("http://127.0.0.1:9".to_string()),
        },
    );
    let repo_item: BatchFetchItem = serde_json::from_value(serde_json::json!({
        "type": "repo",
        "host": "gitea",
        "owner": "m051-owner",
        "repo": "m051-repo",
        "path": "src/lib.rs"
    }))
    .expect("repo item");
    let repo_batch = run_batch_fetch(
        Arc::new(ServerState::build(gitea_config).expect("gitea state builds")),
        BatchFetchArgs {
            items: vec![repo_item],
            ..Default::default()
        },
    )
    .await
    .expect("an item failure keeps the batch envelope");
    let repo_item_error = repo_batch["results"][0]["error"]
        .as_str()
        .expect("the repo item carries its error")
        .to_string();
    assert_eq!(repo_batch["results"][0]["ok"], false, "{repo_batch}");
    assert_eq!(
        code_occurrences(&repo_item_error),
        1,
        "the batched repo item error states its code once: {repo_item_error}"
    );
    assert_eq!(
        eggsearch::mcp::tools::map_tool_result(Ok(repo_batch.clone()))
            .expect("the item envelope maps")
            .is_error,
        Some(false),
        "a repo item failure keeps isError false: {repo_batch}"
    );
}

#[test]
fn invalid_fetch_item_type_keeps_its_existing_repair_vocabulary() {
    let server = eggsearch::mcp::EggsearchServer::new(state_with_default());
    let error = tool_argument_rejection(
        &server,
        "fetch",
        serde_json::json!({"items": {"type": "invalid", "url": "https://example.com"}}),
    );
    let accepted = serde_json::json!([
        r#"{"type":"web","url":"<url>"}"#,
        r#"{"type":"repo","owner":"<owner>","repo":"<repo>","path":"<path>"}"#,
        r#"{"type":"site","url":"<url>"}"#,
    ]);
    assert_eq!(error["code"], "invalid_request");
    assert_eq!(error["accepted"], accepted);
    assert_eq!(error["repair"]["accepted"], accepted);
}

#[tokio::test]
async fn fetch_rejects_zero_total_budget_with_field_and_accepted_range() {
    let args = serde_json::from_value::<BatchFetchArgs>(serde_json::json!({
        "items": [{"type": "web", "url": "https://example.com/"}],
        "max_total_chars": 0
    }))
    .expect("batch fetch arguments deserialize");
    let error = run_batch_fetch(state_with_default(), args)
        .await
        .expect_err("a zero total character budget is rejected");
    let payload = error.error_payload();
    let accepted = serde_json::json!(["an integer greater than 0"]);
    assert_eq!(payload["code"], "invalid_semantic_value");
    assert_eq!(payload["field"], "max_total_chars");
    assert_eq!(payload["repair"]["field"], "max_total_chars");
    assert_eq!(payload["accepted"], accepted);
    assert_eq!(payload["repair"]["accepted"], accepted);
}

#[tokio::test]
async fn fetch_rejects_zero_timeout_with_field_and_accepted_range() {
    let args = serde_json::from_value::<BatchFetchArgs>(serde_json::json!({
        "items": [{"type": "web", "url": "https://example.com/"}],
        "timeout_ms": 0
    }))
    .expect("batch fetch arguments deserialize");
    let error = run_batch_fetch(state_with_default(), args)
        .await
        .expect_err("a zero timeout is rejected");
    let payload = error.error_payload();
    assert_eq!(payload["code"], "invalid_semantic_value");
    assert_eq!(payload["field"], "timeout_ms");
    assert_eq!(payload["repair"]["field"], "timeout_ms");
    assert_eq!(
        payload["repair"]["accepted"],
        serde_json::json!(["an integer greater than 0"])
    );
}

#[tokio::test]
async fn batch_fetch_zero_limit_retains_window_explanation_and_repair() {
    let args = serde_json::from_value::<BatchFetchArgs>(serde_json::json!({
        "items": [{"type": "web", "url": "https://example.com/"}],
        "limit": 0
    }))
    .expect("batch fetch arguments deserialize");
    let error = run_batch_fetch(state_with_default(), args)
        .await
        .expect_err("a zero addressed-window limit is rejected");
    let payload = error.error_payload();
    let accepted = serde_json::json!(["an integer greater than 0"]);
    assert_eq!(payload["code"], "invalid_semantic_value");
    assert_eq!(payload["field"], "limit");
    assert_eq!(
        payload["message"],
        "limit must be > 0; an addressed window is a half-open item range"
    );
    assert_eq!(payload["accepted"], accepted);
    assert_eq!(payload["repair"]["field"], "limit");
    assert_eq!(payload["repair"]["accepted"], accepted);
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn symbol_without_selector_keeps_its_existing_repair_metadata() {
    let error = run_repo_search(
        state_with_default(),
        RepoSearchArgs {
            symbol: Some("some_symbol".to_string()),
            ..Default::default()
        },
    )
    .await
    .expect_err("symbol alone is not a selector");
    let payload = error.error_payload();
    assert_eq!(payload["code"], "invalid_semantic_value");
    assert_eq!(payload["field"], "query");
    assert_eq!(payload["repair"]["field"], "query");
    assert_eq!(
        payload["accepted"],
        serde_json::json!(["non-empty query", "owner+repo", "repo:owner/name"])
    );
    assert_eq!(
        payload["repair"]["accepted"],
        serde_json::json!(["non-empty query", "owner+repo", "repo:owner/name"])
    );
    assert_eq!(payload["message"], "repo_search requires a non-empty query or a repository locator with both owner and repo; symbol and package fields are not selectors");
}

/// Build a `WebSearchArgs` that uses the given mock provider ids
/// instead of the configured defaults.
#[cfg(feature = "mock")]
fn args_for(providers: &[&'static str], query: &'static str) -> WebSearchArgs {
    WebSearchArgs {
        query: query.into(),
        max_results: None,
        providers: providers.iter().map(|s| s.to_string()).collect(),
        safe_search: None,
        timeout_ms: None,
        intent: None,
        freshness: None,
        date_range: None,
        include_domains: Vec::new(),
        exclude_domains: Vec::new(),
        language: None,
        region: None,
        excerpt_count: None,
        response_detail: None,
    }
}

#[test]
fn mcp_server_get_info() {
    let state = state_with_default();
    let server = eggsearch::mcp::EggsearchServer::new(state);
    let info = server.get_info();
    assert_eq!(info.server_info.name, "eggsearch");
    assert_eq!(info.server_info.version, env!("CARGO_PKG_VERSION"));
    assert!(
        info.capabilities.tools.is_some(),
        "tools capability must be enabled"
    );
    // Server instructions should mention both tools by name so a host
    // agent can discover them from the initialize handshake.
    let instructions = info.instructions.unwrap_or_default();
    assert!(
        instructions.contains("web_search"),
        "instructions should mention web_search: {instructions}"
    );
    assert!(
        instructions.contains("provider_status"),
        "instructions should mention provider_status: {instructions}"
    );
    // Instructions must not suggest crawling is conditionally allowed.
    assert!(
        instructions.contains("never use it as a crawler"),
        "instructions should contain anti-crawling wording: {instructions}"
    );
    assert!(
        instructions.contains("one or more explicitly selected web URLs or repository targets"),
        "instructions should describe the single-or-array fetch input: {instructions}"
    );
    assert!(
        !instructions.contains("unless the user explicitly asks for research"),
        "instructions must not contain crawling-permissive wording: {instructions}"
    );
}

#[test]
fn mcp_server_lists_canonical_tools() {
    let state = state_with_default();
    let server = eggsearch::mcp::EggsearchServer::new(state);
    let tools = server.tool_definitions();
    let names: Vec<String> = tools.iter().map(|t| t.name.to_string()).collect();
    assert!(
        names.contains(&"web_search".to_string()),
        "tools: {names:?}"
    );
    assert!(names.contains(&"fetch".to_string()), "tools: {names:?}");
    assert!(!names.contains(&"web_fetch".to_string()));
    assert!(!names.contains(&"batch_fetch".to_string()));
    assert!(
        names.contains(&"provider_status".to_string()),
        "tools: {names:?}"
    );
    // Legacy tools must not be exposed.
    for legacy in ["local_search", "search_and_fetch"] {
        assert!(
            !names.contains(&legacy.to_string()),
            "legacy tool {legacy} must not be exposed: {names:?}"
        );
    }
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn fetch_tool_listed() {
    let state = state_with_default();
    let server = eggsearch::mcp::EggsearchServer::new(state);
    let tools = server.tool_definitions();
    let tool_names: Vec<String> = tools.iter().map(|t| t.name.to_string()).collect();
    assert!(
        tool_names.contains(&"fetch".to_string()),
        "fetch should be in tools list: {tool_names:?}"
    );
}

#[test]
fn fetch_schema_advertises_tagged_web_and_repo_items() {
    let state = state_with_default();
    let server = eggsearch::mcp::EggsearchServer::new(state);
    let fetch = server
        .tool_definitions()
        .into_iter()
        .find(|tool| tool.name == "fetch")
        .expect("fetch tool is registered");
    let schema = serde_json::Value::Object(fetch.input_schema.as_ref().clone()).to_string();
    for expected in ["items", "type", "web", "repo", "url", "owner", "path"] {
        assert!(schema.contains(&format!("\"{expected}\"")), "{schema}");
    }
    assert!(schema.contains("required"), "{schema}");
}

#[test]
fn advertised_knob_descriptions_name_values_and_fetch_item_types_match_skill() {
    fn enum_values(schema: &serde_json::Value, values: &mut std::collections::HashSet<String>) {
        match schema {
            serde_json::Value::Object(object) => {
                if let Some(value) = object.get("const").and_then(serde_json::Value::as_str) {
                    values.insert(value.to_string());
                }
                if let Some(items) = object.get("enum").and_then(serde_json::Value::as_array) {
                    values.extend(
                        items
                            .iter()
                            .filter_map(serde_json::Value::as_str)
                            .map(str::to_string),
                    );
                }
                for value in object.values() {
                    enum_values(value, values);
                }
            }
            serde_json::Value::Array(items) => {
                for item in items {
                    enum_values(item, values);
                }
            }
            _ => {}
        }
    }

    fn fetch_item_types(
        schema: &serde_json::Value,
        root: &serde_json::Value,
        references: &mut std::collections::HashSet<String>,
        values: &mut std::collections::HashSet<String>,
    ) {
        match schema {
            serde_json::Value::Object(object) => {
                if let Some(reference) = object.get("$ref").and_then(serde_json::Value::as_str) {
                    if references.insert(reference.to_string()) {
                        if let Some(target) = reference
                            .strip_prefix('#')
                            .and_then(|pointer| root.pointer(pointer))
                        {
                            fetch_item_types(target, root, references, values);
                        }
                    }
                }
                if let Some(type_schema) = object
                    .get("properties")
                    .and_then(|properties| properties.get("type"))
                {
                    enum_values(type_schema, values);
                }
                for value in object.values() {
                    fetch_item_types(value, root, references, values);
                }
            }
            serde_json::Value::Array(items) => {
                for item in items {
                    fetch_item_types(item, root, references, values);
                }
            }
            _ => {}
        }
    }

    let server = eggsearch::mcp::EggsearchServer::new(state_with_default());
    let definitions = server.tool_definitions();
    for (tool_name, field) in [
        ("repo_search", "goal"),
        ("research_search", "goal"),
        ("research_search", "research_domain"),
        ("security_search", "goal"),
        ("provider_status", "response_detail"),
    ] {
        let tool = definitions
            .iter()
            .find(|tool| tool.name.as_ref() == tool_name)
            .unwrap_or_else(|| panic!("{tool_name} is advertised"));
        let schema = serde_json::Value::Object(tool.input_schema.as_ref().clone());
        let property = &schema["properties"][field];
        let description = property["description"]
            .as_str()
            .unwrap_or_else(|| panic!("{tool_name}.{field} has a description: {property}"));
        assert!(!description.trim().is_empty(), "{tool_name}.{field}");
        let accepted: Vec<String> = if tool_name == "provider_status" {
            ["compact", "standard", "brief", "diagnostic"]
                .iter()
                .map(|value| (*value).to_string())
                .collect()
        } else {
            let mut values = std::collections::HashSet::new();
            enum_values(property, &mut values);
            values.into_iter().collect()
        };
        assert!(
            !accepted.is_empty(),
            "{tool_name}.{field} advertises accepted values"
        );
        for value in accepted {
            assert!(
                description.contains(&value),
                "{tool_name}.{field} description does not name accepted value {value:?}: {description}"
            );
        }
    }

    let fetch = definitions
        .iter()
        .find(|tool| tool.name.as_ref() == "fetch")
        .expect("fetch tool is advertised");
    let fetch_schema = serde_json::Value::Object(fetch.input_schema.as_ref().clone());
    let mut item_types = std::collections::HashSet::new();
    fetch_item_types(
        &fetch_schema["properties"]["items"],
        &fetch_schema,
        &mut std::collections::HashSet::new(),
        &mut item_types,
    );
    assert!(!item_types.is_empty(), "fetch advertises tagged item types");
    for expected in ["web", "repo", "site"] {
        assert!(
            item_types.contains(expected),
            "fetch schema item types: {item_types:?}"
        );
    }
    let skill = include_str!("../skills/eggsearch-mcp/SKILL.md");
    for item_type in item_types {
        assert!(
            skill.contains(&item_type),
            "eggsearch-mcp skill must name advertised fetch item type {item_type}"
        );
    }
}

#[test]
fn fetch_item_rejections_name_the_field_and_accepted_values() {
    let server = eggsearch::mcp::EggsearchServer::new(state_with_default());
    let cases: Vec<(serde_json::Value, &str, &[&str])> = vec![
        (
            serde_json::json!({"items": {"type": "web", "url": "https://example.com", "render": true}}),
            "items[0].render",
            &["http_only", "auto", "browser"],
        ),
        (
            serde_json::json!({"items": {"type": "web", "url": "https://example.com", "pdf": true}}),
            "items[0].pdf",
            &["object with optional fields: pages:string; pdf_password:string; include_media:boolean; pdf_ocr:never|auto|always"],
        ),
        (
            serde_json::json!({"items": {"type": "web", "url": "https://example.com", "unexpected": true}}),
            "items[0].unexpected",
            &["type", "url"],
        ),
    ];
    for (arguments, field, expected) in cases {
        let error = tool_argument_rejection(&server, "fetch", arguments);
        assert_eq!(error["code"], "invalid_request", "{error}");
        assert_eq!(error["field"], field, "{error}");
        assert_eq!(error["repair"]["field"], field, "{error}");
        let accepted = error["accepted"]
            .as_array()
            .expect("accepted repair values");
        assert_eq!(error["repair"]["accepted"], error["accepted"]);
        for value in expected {
            assert!(accepted.iter().any(|actual| actual == value), "{error}");
            assert!(
                error["message"].as_str().unwrap().contains(value),
                "{error}"
            );
        }
    }
}

#[test]
fn unknown_top_level_fields_are_rejected_and_metadata_and_aliases_are_tolerated() {
    let server = eggsearch::mcp::EggsearchServer::new(state_with_default());
    let tools = server.tool_definitions();
    assert_eq!(tools.len(), 9, "all canonical tools are covered");
    for tool in tools {
        let name = tool.name.to_string();
        let error = tool_argument_rejection(&server, &name, serde_json::json!({"foo": 1}));
        assert_eq!(error["code"], "invalid_request", "{name}: {error}");
        assert_eq!(error["field"], "foo", "{name}: {error}");
        assert_eq!(error["repair"]["field"], "foo", "{name}: {error}");
        assert!(
            !error["accepted"].as_array().unwrap().is_empty(),
            "{name}: {error}"
        );
        assert_eq!(
            error["repair"]["accepted"], error["accepted"],
            "{name}: {error}"
        );
    }
    assert!(tool_argument_is_accepted(
        &server,
        "web_search",
        serde_json::json!({"query": "test", "_meta": {"trace": true}}),
    ));
    let aliases = [
        (
            "web_fetch",
            serde_json::json!({"url": "https://example.com", "max_length": 10}),
        ),
        (
            "web_fetch",
            serde_json::json!({"url": "https://example.com", "question": "topic"}),
        ),
        (
            "web_fetch",
            serde_json::json!({"url": "https://example.com", "prompt": "topic"}),
        ),
        (
            "web_fetch",
            serde_json::json!({"url": "https://example.com", "start_index": 1}),
        ),
        (
            "batch_fetch",
            serde_json::json!({"urls": [{"type": "web", "url": "https://example.com"}]}),
        ),
        (
            "research_search",
            serde_json::json!({"query": "test", "domain": "general"}),
        ),
        (
            "research_search",
            serde_json::json!({"query": "test", "sources": ["docs"]}),
        ),
        (
            "research_search",
            serde_json::json!({"query": "test", "source_types": ["docs"]}),
        ),
    ];
    for (name, arguments) in aliases {
        assert!(
            tool_argument_is_accepted(&server, name, arguments),
            "{name}"
        );
    }
}

#[tokio::test]
async fn repo_map_missing_repository_is_upstream_failed_without_host_hint() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    let missing = server.mock(|when, then| {
        when.method(GET).path("/repos/missing-owner/missing-repo");
        then.status(404).body("not found");
    });
    let error = run_repo_map(
        state_with_github_api_base(server.base_url()),
        RepoMapArgs {
            host: None,
            owner: "missing-owner".to_string(),
            repo: "missing-repo".to_string(),
            ref_name: None,
            commit_sha: None,
            max_entries: None,
            max_depth: None,
            include_files: None,
            include_directories: None,
            include_ci: None,
            include_security: None,
            timeout_ms: None,
            providers: Vec::new(),
            response_detail: None,
        },
    )
    .await
    .expect_err("a missing repository with an empty fallback is a tool error");
    missing.assert();
    assert_eq!(error.code().as_str(), "upstream_failed");
    let message = error.error_payload()["message"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(message.contains("repository_not_found"), "{message}");
    assert!(message.contains("missing-owner/missing-repo"), "{message}");
    assert!(message.contains("github"), "{message}");
    assert!(!message.contains("host was not supplied"), "{message}");
}
#[tokio::test]
#[cfg(feature = "mock")]
async fn all_ten_canonical_tools_advertised() {
    let state = state_with_default();
    let server = eggsearch::mcp::EggsearchServer::new(state);
    let tools = server.tool_definitions();
    let names: Vec<String> = tools.iter().map(|t| t.name.to_string()).collect();

    let expected = [
        "web_search",
        "fetch",
        "knowledge_brief",
        "provider_status",
        "repo_search",
        "repo_map",
        "security_search",
        "research_search",
        "build_evidence_bundle",
    ];

    for name in &expected {
        assert!(
            names.contains(&name.to_string()),
            "canonical tool `{name}` not found in tool_definitions(); advertised tools: {names:?}"
        );
    }
    assert_eq!(
        names.len(),
        expected.len(),
        "expected exactly {} canonical tools, got {}: {names:?}",
        expected.len(),
        names.len()
    );
}

fn fetch_disabled_state() -> Arc<ServerState> {
    let mut cfg = AppConfig::default();
    cfg.fetch.enabled = false;
    Arc::new(ServerState::build(cfg).expect("state with fetch disabled"))
}

#[cfg(feature = "mock")]
#[test]
fn mcp_tool_surface_all_canonical_tools_with_mock_state() {
    let engines = vec![MockEngine::success("mock_a", vec![])];
    let state = state_with_engines(test_cfg(), engines, Duration::from_secs(5));
    let server = eggsearch::mcp::EggsearchServer::new(state);
    let tools = server.tool_definitions();
    let names: Vec<String> = tools.iter().map(|t| t.name.to_string()).collect();

    assert_eq!(
        names.len(),
        9,
        "expected exactly nine canonical tools, got: {names:?}"
    );
    assert!(
        names.contains(&"web_search".to_string()),
        "missing web_search: {names:?}"
    );
    assert!(
        names.contains(&"fetch".to_string()),
        "missing fetch: {names:?}"
    );
    assert!(
        names.contains(&"provider_status".to_string()),
        "missing provider_status: {names:?}"
    );
    assert!(
        names.contains(&"repo_search".to_string()),
        "missing repo_search: {names:?}"
    );
    assert!(
        names.contains(&"repo_map".to_string()),
        "missing repo_map: {names:?}"
    );
    assert!(
        names.contains(&"security_search".to_string()),
        "missing security_search: {names:?}"
    );
    assert!(
        names.contains(&"research_search".to_string()),
        "missing research_search: {names:?}"
    );
    assert!(!names.contains(&"web_fetch".to_string()));
    assert!(!names.contains(&"batch_fetch".to_string()));
    assert!(
        names.contains(&"build_evidence_bundle".to_string()),
        "missing build_evidence_bundle: {names:?}"
    );

    // Verify the tools have non-empty descriptions (MCP contract).
    for tool in &tools {
        assert!(
            !tool.description.as_deref().unwrap_or("").is_empty(),
            "tool '{}' should have a non-empty description",
            tool.name
        );
    }
}

// ---------------------------------------------------------------------------
// Task 8: MCP-Level web_fetch Test With Local HTTP Server
//
// Verifies the web_fetch tool works end-to-end through the MCP layer
// against a local HTTP server, checking response shape, trust label,
// trust_markers, and minimal sanitize/framing behavior.
// ---------------------------------------------------------------------------

#[test]
fn provider_status_omitted_detail_projects_all_routable_providers() {
    let state = state_with_default();
    let diagnostic = run_provider_status(
        state.clone(),
        ProviderStatusArgs {
            probe: false,
            recipe_detail: None,
            response_detail: Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic),
        },
    )
    .expect("diagnostic provider status");
    let projected = run_provider_status(
        state,
        ProviderStatusArgs {
            probe: false,
            recipe_detail: None,
            response_detail: None,
        },
    )
    .expect("default provider status");

    let bytes = serde_json::to_vec(&projected)
        .expect("serialize projected status")
        .len();
    assert!(bytes <= 10_000, "default payload is {bytes} bytes");
    assert_eq!(projected["response_detail"], "compact");

    let diagnostic_providers = diagnostic["providers"]
        .as_array()
        .expect("diagnostic providers");
    let projected_providers = projected["providers"]
        .as_array()
        .expect("projected providers");
    for provider in projected_providers {
        assert!(provider
            .get("id")
            .and_then(serde_json::Value::as_str)
            .is_some());
        assert!(provider
            .get("routable")
            .and_then(serde_json::Value::as_bool)
            .is_some());
    }
    let routable_ids: Vec<&str> = diagnostic_providers
        .iter()
        .filter(|provider| provider["routable"].as_bool() == Some(true))
        .filter_map(|provider| provider["id"].as_str())
        .collect();
    assert!(!routable_ids.is_empty(), "fixture has routable providers");
    for id in routable_ids {
        assert!(
            projected_providers
                .iter()
                .any(|provider| provider["id"] == id && provider["routable"] == true),
            "routable provider {id} remains represented in compact output"
        );
    }
}

#[test]
fn provider_status_explicit_diagnostic_remains_unprojected() {
    let payload = run_provider_status(
        state_with_default(),
        ProviderStatusArgs {
            probe: false,
            recipe_detail: None,
            response_detail: Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic),
        },
    )
    .expect("diagnostic provider status");

    let bytes = serde_json::to_vec(&payload)
        .expect("serialize diagnostic status")
        .len();
    assert!(bytes > 20_000, "diagnostic payload is {bytes} bytes");
    let providers = payload["providers"].as_array().expect("providers array");
    assert!(
        providers.iter().any(|provider| {
            provider.get("display_name").is_some()
                && provider.get("capabilities").is_some()
                && provider.get("enabled").is_some()
        }),
        "diagnostic providers retain their richer descriptor fields"
    );
}

#[test]
fn provider_status_pdf_capabilities_track_feature_and_config() {
    for pdf_enabled in [false, true] {
        let mut cfg = AppConfig::default();
        cfg.fetch.pdf_enabled = pdf_enabled;
        let state = Arc::new(ServerState::build(cfg).expect("state builds"));
        let v = run_provider_status(
            state,
            ProviderStatusArgs {
                probe: false,
                recipe_detail: None,
                response_detail: None,
            },
        )
        .expect("provider status");

        let caps = &v["pdf_capabilities"];
        assert_eq!(
            caps["compiled"],
            cfg!(feature = "pdf"),
            "compiled must match the build feature"
        );
        assert_eq!(
            caps["configured"], pdf_enabled,
            "configured must match [fetch].pdf_enabled"
        );
        assert_eq!(
            caps["usable"],
            cfg!(feature = "pdf") && pdf_enabled,
            "usable must agree with feature and config"
        );
        assert_eq!(caps["layout"], "deferred");
        assert_eq!(caps["ocr"], "deferred");
    }
}

#[test]
fn provider_status_documents_capabilities_track_feature_and_config() {
    for documents_enabled in [false, true] {
        let mut cfg = AppConfig::default();
        cfg.fetch.documents_enabled = documents_enabled;
        let state = Arc::new(ServerState::build(cfg).expect("state builds"));
        let v = run_provider_status(
            state,
            ProviderStatusArgs {
                probe: false,
                recipe_detail: None,
                response_detail: None,
            },
        )
        .expect("provider status");

        let caps = &v["documents_capabilities"];
        assert_eq!(
            caps["compiled"],
            cfg!(feature = "documents"),
            "compiled must match the build feature"
        );
        let expected_configured = cfg!(feature = "documents") && documents_enabled;
        assert_eq!(
            caps["configured"], expected_configured,
            "configured must require both the feature and the setting"
        );
        assert_eq!(caps["usable"], expected_configured);
        assert_eq!(
            caps["formats"],
            serde_json::json!(["csv", "epub", "docx", "xlsx", "pptx"])
        );
        assert_eq!(
            v["server_capabilities"]["container_documents"],
            serde_json::json!(expected_configured)
        );
    }
}

#[test]
fn provider_status_reports_active_mcp_advertisement() {
    let cases = [
        (eggsearch::core::config::McpToolPreset::Full, 9usize, 0usize),
        (eggsearch::core::config::McpToolPreset::Research, 6, 3),
        (eggsearch::core::config::McpToolPreset::Code, 6, 3),
        (eggsearch::core::config::McpToolPreset::Minimal, 3, 6),
    ];
    for (preset, advertised, hidden) in cases {
        let mut cfg = AppConfig::default();
        cfg.mcp.tool_preset = preset;
        let state = Arc::new(ServerState::build(cfg).expect("state builds"));
        let payload = run_provider_status(
            state,
            ProviderStatusArgs {
                probe: false,
                recipe_detail: None,
                response_detail: Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic),
            },
        )
        .expect("provider status");
        let advertisement = &payload["mcp_advertisement"];
        assert_eq!(advertisement["tool_preset"], preset.as_str());
        assert_eq!(advertisement["schema_profile"], "full");
        assert_eq!(
            advertisement["advertised_count"].as_u64().unwrap(),
            advertised as u64,
            "{preset:?} advertised count"
        );
        assert_eq!(
            advertisement["advertised_tools"].as_array().unwrap().len(),
            advertised,
            "{preset:?} advertised names"
        );
        assert_eq!(
            advertisement["hidden_tools"].as_array().unwrap().len(),
            hidden,
            "{preset:?} hidden count"
        );
        let advertised_has_brief = advertisement["advertised_tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|name| name == "knowledge_brief");
        let hidden_has_brief = advertisement["hidden_tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|name| name == "knowledge_brief");
        let expect_brief = preset == eggsearch::core::config::McpToolPreset::Full
            || preset == eggsearch::core::config::McpToolPreset::Research;
        assert_eq!(advertised_has_brief, expect_brief);
        assert_eq!(hidden_has_brief, !expect_brief);
        for name in advertisement["advertised_tools"].as_array().unwrap() {
            assert!(
                eggsearch::mcp::tool_contract::is_known_tool(name.as_str().unwrap()),
                "{preset:?} advertises a non-canonical name: {name}"
            );
        }
        assert!(
            payload.get("next_actions_omitted").is_none(),
            "provider_status builds an unfiltered payload; the response seam filters"
        );
    }
}

// ---- M009 long-running progress and pagination ----

mod pagination {
    use super::*;
    use eggsearch::core::batch_fetch::BatchFetchItem;
    use eggsearch::mcp::progress::ProgressSink;
    use httpmock::prelude::*;

    fn long_page_server(chars: usize) -> MockServer {
        let server = MockServer::start();
        let paragraph = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu ";
        let mut body = String::from("<html><body>");
        while body.len() < chars {
            body.push_str("<p>");
            body.push_str(paragraph);
            body.push_str(paragraph);
            body.push_str("</p>");
        }
        body.push_str("</body></html>");
        server.mock(move |when, then| {
            when.method(GET).path("/long");
            then.status(200)
                .header("content-type", "text/html")
                .body(body);
        });
        server
    }

    fn multibyte_page_server(chars: usize) -> MockServer {
        let server = MockServer::start();
        let paragraph = "héllo wörld — ünïcode ✓ 日本語 текст ";
        let mut body = String::from("<html><body>");
        while body.len() < chars {
            body.push_str("<p>");
            body.push_str(paragraph);
            body.push_str(paragraph);
            body.push_str("</p>");
        }
        body.push_str("</body></html>");
        server.mock(move |when, then| {
            when.method(GET).path("/uni");
            then.status(200)
                .header("content-type", "text/html")
                .body(body);
        });
        server
    }

    fn small_page_server() -> MockServer {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/small");
            then.status(200)
                .header("content-type", "text/plain")
                .body("short document body");
        });
        server
    }

    fn fetch_args(url: String) -> WebFetchArgs {
        WebFetchArgs {
            offset: None,
            limit: None,
            url,
            max_chars: None,
            timeout_ms: None,
            extract_mode: None,
            include_links: None,
            include_selectors: None,
            exclude_selectors: None,
            attributes: None,
            pdf: None,
            cache_policy: None,
            max_cache_age_seconds: None,
            focus: None,
            focus_max_chunks: None,
            focus_max_chars: None,
            render: None,
            browser_profile: None,
            snapshot: None,
            include_screenshot: None,
            response_detail: None,
        }
    }

    fn chunk_ids(value: &serde_json::Value) -> Vec<String> {
        value["document"]["chunks"]
            .as_array()
            .map(|chunks| {
                chunks
                    .iter()
                    .filter_map(|chunk| chunk["chunk_id"].as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    }

    #[tokio::test]
    async fn legacy_client_payload_has_no_cursor_keys() {
        let server = small_page_server();
        let state = state_with_localhost();
        let value = run_web_fetch(state, fetch_args(server.url("/small")))
            .await
            .expect("fetch works");
        assert!(value.get("next_cursor").is_none());
        assert!(value.get("cursor_status").is_none());
        for key in [
            "text_from",
            "text_to",
            "text_total",
            "next_offset",
            "doc_id",
        ] {
            assert!(
                value.get(key).is_none(),
                "unaddressed payload carries {key}"
            );
        }
        assert!(
            value["text"]
                .as_str()
                .unwrap_or_default()
                .contains("short document body"),
            "legacy text: {}",
            value["text"]
        );
        assert_eq!(value["fetched"], true);
    }

    #[tokio::test]
    async fn web_fetch_offset_windows_compose_to_the_whole_document() {
        let server = long_page_server(40_000);
        let mut cfg = AppConfig::default();
        cfg.fetch.allow_localhost = true;
        cfg.fetch.allow_private_network = true;
        cfg.fetch.sanitize_output = false;
        let state = Arc::new(ServerState::build(cfg).expect("state builds"));
        let limit = 2_000usize;
        let mut offset = 0usize;
        let mut composed = String::new();
        let mut total: Option<usize> = None;
        let mut doc_id: Option<String> = None;
        let mut windows = 0usize;
        loop {
            let mut args = fetch_args(server.url("/long"));
            args.offset = Some(offset);
            args.limit = Some(limit);
            let page = run_web_fetch(state.clone(), args).await.expect("window");
            windows += 1;
            assert!(windows < 60, "the window chain must terminate");
            let from = page["text_from"].as_u64().expect("text_from") as usize;
            let to = page["text_to"].as_u64().expect("text_to") as usize;
            let reported = page["text_total"].as_u64().expect("text_total") as usize;
            assert_eq!(from, offset, "windows must start where the last ended");
            assert!(to > from, "every window must return addressable text");
            assert!(to <= reported);
            assert_eq!(*total.get_or_insert(reported), reported);
            let id = page["doc_id"].as_str().expect("doc_id").to_string();
            assert_eq!(*doc_id.get_or_insert(id), page["doc_id"].as_str().unwrap());
            composed.push_str(page["text"].as_str().unwrap_or_default());
            match page["next_offset"].as_u64() {
                Some(next) => {
                    assert_eq!(next as usize, to, "next_offset is the window end");
                    offset = next as usize;
                }
                None => break,
            }
        }
        assert!(windows > 2, "a 40k document must span several windows");
        assert_eq!(composed.chars().count(), total.expect("total"));
    }

    #[tokio::test]
    async fn addressed_web_fetch_rejects_a_clamped_plan_field() {
        let server = small_page_server();
        let state = state_with_localhost();
        let mut args = fetch_args(server.url("/small"));
        args.offset = Some(0);
        args.focus = Some("body".to_string());
        args.focus_max_chars = Some(state.config.fetch.max_chars_cap + 1);
        let error = run_web_fetch(state, args)
            .await
            .expect_err("a clamped plan field is a mismatch");
        assert_eq!(error.code().as_str(), "plan_mismatch");
    }

    #[tokio::test]
    async fn web_fetch_accepts_reference_compatibility_aliases() {
        let server = small_page_server();
        let state = state_with_localhost();
        let args: WebFetchArgs = serde_json::from_value(serde_json::json!({
            "url": server.url("/small"),
            "start_index": 6,
            "max_length": 8,
            "question": "document",
        }))
        .expect("reference-style fetch aliases deserialize");
        assert_eq!(args.offset, Some(6));
        assert_eq!(args.max_chars, Some(8));
        assert_eq!(args.focus.as_deref(), Some("document"));

        let page = run_web_fetch(state, args)
            .await
            .expect("aliased fetch succeeds");
        assert_eq!(page["text_from"], 6);
        assert_eq!(page["text_to"], 14);
        assert!(
            page["focus"]["chunks"].is_array(),
            "the question alias reaches focus selection: {page}"
        );
    }

    #[test]
    fn web_fetch_rejects_a_canonical_field_and_its_alias_together() {
        let error = serde_json::from_value::<WebFetchArgs>(serde_json::json!({
            "url": "https://example.com",
            "offset": 1,
            "start_index": 2,
        }))
        .expect_err("sending both spellings is ambiguous");
        assert!(
            error.to_string().contains("duplicate field"),
            "got: {error}"
        );
    }

    #[tokio::test]
    async fn windows_are_scalar_safe_on_multibyte_text() {
        let server = multibyte_page_server(20_000);
        let mut cfg = AppConfig::default();
        cfg.fetch.allow_localhost = true;
        cfg.fetch.allow_private_network = true;
        cfg.fetch.sanitize_output = false;
        let state = Arc::new(ServerState::build(cfg).expect("state builds"));

        let mut whole = fetch_args(server.url("/uni"));
        whole.offset = Some(0);
        whole.limit = Some(50_000);
        let whole = run_web_fetch(state.clone(), whole).await.expect("whole");
        let total = whole["text_total"].as_u64().expect("text_total") as usize;
        assert!(total > 1_000, "fixture must exceed one small window");
        let whole_text = whole["text"].as_str().unwrap_or_default().to_string();
        assert_eq!(whole_text.chars().count(), total);
        assert!(
            !whole_text.is_ascii(),
            "the fixture must contain multi-byte scalars"
        );

        let limit = 1_001usize;
        let mut offset = 0usize;
        let mut composed = String::new();
        let mut windows = 0usize;
        loop {
            let mut args = fetch_args(server.url("/uni"));
            args.offset = Some(offset);
            args.limit = Some(limit);
            let page = run_web_fetch(state.clone(), args).await.expect("window");
            windows += 1;
            assert!(windows < 200, "the window chain must terminate");
            let from = page["text_from"].as_u64().expect("text_from") as usize;
            let to = page["text_to"].as_u64().expect("text_to") as usize;
            assert_eq!(from, offset);
            assert_eq!(to - from, limit.min(total - from));
            let text = page["text"].as_str().unwrap_or_default();
            assert_eq!(text.chars().count(), to - from);
            assert!(!text.contains('\u{FFFD}'), "a scalar must never be split");
            composed.push_str(text);
            match page["next_offset"].as_u64() {
                Some(next) => {
                    assert_eq!(next as usize, to);
                    offset = next as usize;
                }
                None => break,
            }
        }
        assert!(windows > 2, "the fixture must span several windows");
        assert_eq!(composed, whole_text);
    }

    #[tokio::test]
    async fn trust_framing_never_moves_an_offset() {
        let server = long_page_server(40_000);
        let mut plain_cfg = AppConfig::default();
        plain_cfg.fetch.allow_localhost = true;
        plain_cfg.fetch.allow_private_network = true;
        plain_cfg.fetch.sanitize_output = false;
        let plain_state = Arc::new(ServerState::build(plain_cfg).expect("state builds"));
        let framed_state = state_with_localhost();

        let mut plain_args = fetch_args(server.url("/long"));
        plain_args.offset = Some(1_000);
        plain_args.limit = Some(500);
        let plain = run_web_fetch(plain_state, plain_args)
            .await
            .expect("plain window");
        let mut framed_args = fetch_args(server.url("/long"));
        framed_args.offset = Some(1_000);
        framed_args.limit = Some(500);
        let framed = run_web_fetch(framed_state.clone(), framed_args)
            .await
            .expect("framed window");

        for key in [
            "text_from",
            "text_to",
            "text_total",
            "next_offset",
            "doc_id",
        ] {
            assert_eq!(plain[key], framed[key], "framing moved {key}");
        }
        let plain_text = plain["text"].as_str().unwrap_or_default();
        let framed_text = framed["text"].as_str().unwrap_or_default();
        assert_ne!(plain_text, framed_text, "framing must wrap the slice");
        assert!(
            framed_text.contains(plain_text),
            "framing must wrap the same slice, not a different one"
        );

        let total = framed["text_total"].as_u64().expect("text_total") as usize;
        let mut empty_args = fetch_args(server.url("/long"));
        empty_args.offset = Some(total);
        let empty = run_web_fetch(framed_state, empty_args)
            .await
            .expect("empty window");
        assert_eq!(empty["text"].as_str(), Some(""));
        assert_eq!(empty["text_from"].as_u64(), Some(total as u64));
        assert_eq!(empty["text_to"].as_u64(), Some(total as u64));
        assert!(empty.get("next_offset").is_none());

        let mut past_args = fetch_args(server.url("/long"));
        past_args.offset = Some(total + 50);
        past_args.limit = Some(10);
        let past = run_web_fetch(state_with_localhost(), past_args)
            .await
            .expect("an offset past the end clamps rather than failing");
        assert_eq!(past["text"].as_str(), Some(""));
        assert_eq!(past["text_from"].as_u64(), Some(total as u64));
        assert_eq!(past["text_to"].as_u64(), Some(total as u64));
        assert!(past.get("next_offset").is_none());
    }

    #[tokio::test]
    async fn addressed_reads_report_distinguishable_codes() {
        let server = small_page_server();
        let state = state_with_localhost();
        let mut args = fetch_args(server.url("/small"));
        args.offset = Some(0);
        args.extract_mode = Some(eggsearch::core::fetch::ExtractMode::MetadataOnly);
        let error = run_web_fetch(state.clone(), args)
            .await
            .expect_err("metadata_only has no addressable text");
        assert_eq!(error.code().as_str(), "document_unavailable");

        let mut args = fetch_args("http://127.0.0.1:1/refused".to_string());
        args.offset = Some(0);
        let error = run_web_fetch(state, args)
            .await
            .expect_err("connection refused");
        assert_eq!(error.code().as_str(), "upstream_failed");
    }

    #[tokio::test]
    async fn zero_limit_is_a_repairable_rejection() {
        let server = small_page_server();
        let state = state_with_localhost();
        let mut args = fetch_args(server.url("/small"));
        args.offset = Some(0);
        args.limit = Some(0);
        let error = run_web_fetch(state, args).await.expect_err("zero limit");
        assert_eq!(error.code().as_str(), "invalid_semantic_value");
        let result = eggsearch::mcp::tools::map_tool_result(Err(error)).expect("maps");
        let payload = result.structured_content.expect("payload");
        let accepted = serde_json::json!(["an integer greater than 0"]);
        assert_eq!(payload["code"], "invalid_semantic_value");
        assert_eq!(payload["field"], "limit");
        assert_eq!(
            payload["message"],
            "limit must be > 0; an addressed window is a half-open character range"
        );
        assert_eq!(payload["accepted"], accepted);
        assert_eq!(payload["repair"]["field"], "limit");
        assert_eq!(payload["repair"]["accepted"], accepted);
    }

    #[tokio::test]
    async fn progress_token_never_changes_the_payload() {
        let server = long_page_server(40_000);
        let state = state_with_localhost();
        let mut bypass = fetch_args(server.url("/long"));
        bypass.cache_policy = Some(eggsearch::core::fetch::FetchCachePolicy::Bypass);
        let plain = run_web_fetch(state.clone(), bypass.clone())
            .await
            .expect("plain fetch");
        let mut sink = ProgressSink::for_test(rmcp::model::ProgressToken(
            rmcp::model::NumberOrString::String("progress-token".into()),
        ));
        let observed = eggsearch::mcp::tools::run_web_fetch_with_progress(state, bypass, &mut sink)
            .await
            .expect("fetch with progress");
        assert!(sink.is_enabled());
        assert!(sink.emitted_count() >= 1);
        assert_eq!(plain, observed);
    }

    fn batch_items(server: &MockServer, count: usize) -> Vec<BatchFetchItem> {
        (0..count)
            .map(|index| BatchFetchItem::Web {
                url: server.url(format!("/item{index}")),
                extract_mode: None,
                include_links: None,
                include_selectors: None,
                exclude_selectors: None,
                attributes: None,
                max_chars: None,
                cache_policy: None,
                max_cache_age_seconds: None,
                focus: None,
                focus_max_chunks: None,
                focus_max_chars: None,
                pdf: None,
                render: None,
                browser_profile: None,
                snapshot: None,
                include_screenshot: None,
            })
            .collect()
    }

    #[tokio::test]
    async fn batch_fetch_pages_every_item_once() {
        let server = MockServer::start();
        for index in 0..10 {
            server.mock(move |when, then| {
                when.method(GET).path(format!("/item{index}"));
                then.status(200)
                    .header("content-type", "text/plain")
                    .body(format!("body {index}"));
            });
        }
        let state = state_with_localhost();
        let mut args = BatchFetchArgs {
            offset: Some(0),
            limit: None,
            items: batch_items(&server, 10),
            max_items: Some(4),
            max_chars_per_item: None,
            max_total_chars: None,
            timeout_ms: None,
            continue_on_error: None,
            response_detail: None,
        };
        let mut seen: Vec<u64> = Vec::new();
        let mut pages = 0;
        loop {
            let value = run_batch_fetch(state.clone(), args.clone())
                .await
                .expect("batch page");
            pages += 1;
            for result in value["results"].as_array().expect("results") {
                seen.push(result["index"].as_u64().expect("index"));
            }
            let Some(next) = value["next_offset"].as_u64() else {
                break;
            };
            args.offset = Some(next as usize);
        }
        assert_eq!(seen, (0..10u64).collect::<Vec<_>>());
        assert_eq!(pages, 3);
    }

    #[tokio::test]
    async fn batch_fetch_above_page_capacity_still_terminates() {
        let server = MockServer::start();
        for index in 0..20 {
            server.mock(move |when, then| {
                when.method(GET).path(format!("/item{index}"));
                then.status(200)
                    .header("content-type", "text/plain")
                    .body(format!("body {index}"));
            });
        }
        let state = state_with_localhost();
        let mut args = BatchFetchArgs {
            offset: Some(0),
            limit: None,
            items: batch_items(&server, 20),
            max_items: Some(3),
            max_chars_per_item: None,
            max_total_chars: None,
            timeout_ms: None,
            continue_on_error: None,
            response_detail: None,
        };
        let mut seen: Vec<u64> = Vec::new();
        for _ in 0..16 {
            let value = run_batch_fetch(state.clone(), args.clone())
                .await
                .expect("batch page");
            for result in value["results"].as_array().expect("results") {
                seen.push(result["index"].as_u64().expect("index"));
            }
            match value["next_offset"].as_u64() {
                Some(next) => args.offset = Some(next as usize),
                None => break,
            }
        }
        assert_eq!(seen, (0..20u64).collect::<Vec<_>>());
    }

    #[tokio::test]
    async fn batch_budget_floor_error_uses_the_repairable_mcp_envelope() {
        let server = MockServer::start();
        let links = (0..12)
            .map(|index| format!("<a href='/linked/{index}'>Linked destination {index}</a>"))
            .collect::<String>();
        let html = format!(
            "<!doctype html><html><head><title>Budget minimum</title></head><body><h1>Budget minimum</h1><p>{}</p>{links}</body></html>",
            "Page details. ".repeat(200)
        );
        let fetch = server.mock(|when, then| {
            when.method(GET).path("/item0");
            then.status(200)
                .header("content-type", "text/html; charset=utf-8")
                .body(html.clone());
        });
        let mut items = batch_items(&server, 1);
        if let eggsearch::core::batch_fetch::BatchFetchItem::Web { include_links, .. } =
            &mut items[0]
        {
            *include_links = Some(true);
        }
        let make_args = |budget| BatchFetchArgs {
            offset: None,
            limit: None,
            items: items.clone(),
            max_items: None,
            max_chars_per_item: Some(800),
            max_total_chars: Some(budget),
            timeout_ms: None,
            continue_on_error: None,
            response_detail: None,
        };
        let floor_error = run_batch_fetch(state_with_localhost(), make_args(1))
            .await
            .expect_err("the small probe budget fails preflight");
        let floor_payload = floor_error.error_payload();
        let accepted = floor_payload["accepted"][0]
            .as_str()
            .expect("pre-flight lower bound");
        let lower_bound = accepted
            .strip_prefix("pre-flight lower bound: ")
            .and_then(|value| value.split_whitespace().next())
            .and_then(|value| value.parse::<usize>().ok())
            .expect("numeric pre-flight lower bound");
        assert_eq!(fetch.calls(), 0, "the pre-flight probe does not fetch");

        let requested = lower_bound + 1;
        let error = run_batch_fetch(state_with_localhost(), make_args(requested))
            .await
            .expect_err("the post-dispatch budget is below the measured minimum");
        let result = eggsearch::mcp::tools::map_tool_result(Err(error)).expect("maps");
        assert_eq!(result.is_error, Some(true));
        let payload = result.structured_content.expect("structured error payload");
        assert_eq!(payload["code"], "invalid_semantic_value");
        assert_eq!(payload["field"], "max_total_chars");
        let message = payload["message"].as_str().expect("error message");
        assert!(message.contains(&format!("'{requested}'")));
        let accepted = payload["accepted"][0]
            .as_str()
            .expect("measured minimum in accepted values");
        let minimum = accepted
            .strip_prefix("at least ")
            .and_then(|value| value.strip_suffix(" Unicode scalar characters"))
            .and_then(|value| value.parse::<usize>().ok())
            .expect("numeric measured minimum");
        assert!(
            minimum > requested,
            "minimum {minimum} must exceed {requested}"
        );
        assert!(message.contains(&minimum.to_string()));
        assert_eq!(payload["repair"]["accepted"][0], accepted);
        assert_eq!(
            fetch.calls(),
            1,
            "post-dispatch validation follows one fetch"
        );
    }

    #[tokio::test]
    async fn addressed_batch_fetch_rejects_a_clamped_plan_bound() {
        let server = MockServer::start();
        let state = state_with_localhost();
        let cap = state.config.fetch.batch_max_items_cap;
        let args = BatchFetchArgs {
            offset: Some(0),
            limit: None,
            items: batch_items(&server, 1),
            max_items: Some(cap + 1),
            max_chars_per_item: None,
            max_total_chars: None,
            timeout_ms: None,
            continue_on_error: None,
            response_detail: None,
        };
        let error = run_batch_fetch(state, args)
            .await
            .expect_err("a clamped plan bound is a mismatch");
        assert_eq!(error.code().as_str(), "plan_mismatch");
    }
}

#[cfg(feature = "mock")]
mod research_pagination {
    use super::*;
    use eggsearch::mcp::tools::{run_research_search, ResearchSearchArgs};

    fn research_args(query: &str, max_groups: Option<usize>) -> ResearchSearchArgs {
        ResearchSearchArgs {
            offset: None,
            limit: None,
            query: query.to_string(),
            max_groups,
            providers: vec!["mock_a".to_string()],
            ..ResearchSearchArgs::default()
        }
    }

    fn multi_group_state() -> (Arc<ServerState>, Vec<&'static str>) {
        let results = vec![
            MockResult::new(
                "Tokio docs",
                "https://docs.rs/tokio/latest/tokio/",
                "mock_a",
            ),
            MockResult::new(
                "Tokio source",
                "https://github.com/tokio-rs/tokio/blob/master/README.md",
                "mock_a",
            ),
            MockResult::new(
                "Tokio issue",
                "https://github.com/tokio-rs/tokio/issues/1234",
                "mock_a",
            ),
            MockResult::new(
                "Tokio discussion",
                "https://news.ycombinator.com/item?id=1",
                "mock_a",
            ),
            MockResult::new(
                "HTTP semantics",
                "https://www.ietf.org/rfc/rfc9110.html",
                "mock_a",
            ),
        ];
        let engines = vec![MockEngine::success("mock_a", results)];
        let state = state_with_engines(test_cfg(), engines, Duration::from_secs(5));
        (state, Vec::new())
    }

    #[tokio::test]
    async fn research_search_pages_groups_without_gap_or_duplication() {
        let (state, _) = multi_group_state();
        let mut args = research_args("tokio runtime", Some(2));
        args.offset = Some(0);
        let mut labels: Vec<String> = Vec::new();
        let mut pages = 0;
        for _ in 0..8 {
            let value = run_research_search(state.clone(), args.clone())
                .await
                .expect("research page");
            pages += 1;
            for group in value["groups"].as_array().expect("groups") {
                labels.push(group["label"].as_str().unwrap_or_default().to_string());
            }
            match value["next_offset"].as_u64() {
                Some(next) => args.offset = Some(next as usize),
                None => break,
            }
        }
        assert!(pages > 1, "multiple groups must paginate: {labels:?}");
        let unique: std::collections::BTreeSet<&String> = labels.iter().collect();
        assert_eq!(
            labels.len(),
            unique.len(),
            "no group may repeat: {labels:?}"
        );
    }

    #[tokio::test]
    async fn research_search_wide_max_groups_is_single_page() {
        let (state, _) = multi_group_state();
        let value = run_research_search(state, research_args("tokio runtime", None))
            .await
            .expect("research page");
        assert!(value.get("next_offset").is_none());
        assert!(value.get("group_from").is_none());
    }

    #[tokio::test]
    async fn research_search_always_returns_aggregate_counts_and_addresses_next_groups() {
        let (state, _) = multi_group_state();
        let unaddressed = run_research_search(state.clone(), research_args("tokio runtime", None))
            .await
            .expect("unaddressed research response");
        assert_eq!(unaddressed["aggregate_scope"], "document");
        let total = unaddressed["total_groups"].as_u64().expect("total_groups");
        let returned = unaddressed["returned_groups"]
            .as_u64()
            .expect("returned_groups");
        assert_eq!(
            returned,
            unaddressed["groups"].as_array().unwrap().len() as u64
        );
        assert_eq!(returned, total);
        assert!(unaddressed.get("group_from").is_none());
        assert!(unaddressed.get("next_offset").is_none());

        let mut first_args = research_args("tokio runtime", Some(1));
        first_args.offset = Some(0);
        first_args.limit = Some(1);
        let first = run_research_search(state.clone(), first_args)
            .await
            .expect("first addressed research response");
        assert!(total > 1, "fixture has a following group: {unaddressed}");
        assert_eq!(first["aggregate_scope"], "document");
        assert_eq!(first["total_groups"], total);
        assert_eq!(first["returned_groups"], 1);
        assert_eq!(first["group_from"], 0);
        assert_eq!(first["next_offset"], 1);

        let mut last_args = research_args("tokio runtime", Some(1));
        last_args.offset = Some(total as usize - 1);
        last_args.limit = Some(1);
        let last = run_research_search(state, last_args)
            .await
            .expect("last addressed research response");
        assert_eq!(last["aggregate_scope"], "document");
        assert_eq!(last["total_groups"], total);
        assert_eq!(last["returned_groups"], 1);
        assert_eq!(last["group_from"], total - 1);
        assert!(last.get("next_offset").is_none());
    }
}

mod document_budget {
    use super::*;
    use httpmock::prelude::*;

    fn windowed_page_server(chars: usize) -> MockServer {
        let server = MockServer::start();
        let paragraph = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu ";
        let mut body = String::from("<html><body>");
        while body.len() < chars {
            body.push_str("<p>");
            body.push_str(paragraph);
            body.push_str(paragraph);
            body.push_str("</p>");
        }
        body.push_str("</body></html>");
        server.mock(move |when, then| {
            when.method(GET).path("/long");
            then.status(200)
                .header("content-type", "text/html")
                .body(body);
        });
        server
    }

    fn plain_state() -> Arc<ServerState> {
        let mut cfg = AppConfig::default();
        cfg.fetch.allow_localhost = true;
        cfg.fetch.allow_private_network = true;
        cfg.fetch.sanitize_output = false;
        Arc::new(ServerState::build(cfg).expect("state builds"))
    }

    fn framed_state() -> Arc<ServerState> {
        let mut cfg = AppConfig::default();
        cfg.fetch.allow_localhost = true;
        cfg.fetch.allow_private_network = true;
        cfg.fetch.sanitize_output = true;
        Arc::new(ServerState::build(cfg).expect("state builds"))
    }

    fn shared_derived_page_server() -> MockServer {
        let server = MockServer::start();
        let body = "<!doctype html><html><head><title>Shared Derived Title</title><meta name=\"description\" content=\"Shared derived description\"></head><body><main><p>shared derived body alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu</p></main></body></html>";
        server.mock(move |when, then| {
            when.method(GET).path("/shared");
            then.status(200)
                .header("content-type", "text/html")
                .body(body);
        });
        server
    }

    fn normalized_cache_response(mut value: serde_json::Value) -> serde_json::Value {
        value["cache_status"] = serde_json::Value::Null;
        value["cache_age_seconds"] = serde_json::Value::Null;
        value
    }

    fn capped_state(cap: usize) -> Arc<ServerState> {
        let mut cfg = AppConfig::default();
        cfg.fetch.allow_localhost = true;
        cfg.fetch.allow_private_network = true;
        cfg.fetch.sanitize_output = false;
        cfg.fetch.max_chars_default = cap;
        cfg.fetch.max_chars_cap = cap;
        Arc::new(ServerState::build(cfg).expect("capped state builds"))
    }

    fn args(url: String, max_chars: Option<usize>) -> WebFetchArgs {
        WebFetchArgs {
            offset: None,
            limit: None,
            url,
            max_chars,
            timeout_ms: None,
            extract_mode: None,
            include_links: None,
            include_selectors: None,
            exclude_selectors: None,
            attributes: None,
            pdf: None,
            cache_policy: None,
            render: None,
            browser_profile: None,
            snapshot: None,
            include_screenshot: None,
            max_cache_age_seconds: None,
            focus: None,
            focus_max_chunks: None,
            focus_max_chars: None,
            response_detail: None,
        }
    }

    fn page_chars(document: &serde_json::Value) -> usize {
        document["chunks"]
            .as_array()
            .map(|chunks| {
                chunks
                    .iter()
                    .map(|chunk| chunk["text"].as_str().unwrap_or_default().chars().count())
                    .sum()
            })
            .unwrap_or(0)
    }

    fn chunk_count(document: &serde_json::Value) -> usize {
        document["chunks"].as_array().map_or(0, Vec::len)
    }

    async fn walk_document(
        state: Arc<ServerState>,
        url: String,
        max_chars: Option<usize>,
    ) -> (Vec<serde_json::Value>, usize, usize) {
        let mut pages = Vec::new();
        let mut chars = 0usize;
        let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        let mut offset: Option<usize> = Some(0);
        while let Some(from) = offset {
            let mut request = args(url.clone(), max_chars);
            request.offset = Some(from);
            request.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic);
            let page = run_web_fetch(state.clone(), request).await.expect("window");
            let to = page["text_to"].as_u64().expect("text_to") as usize;
            chars += to.saturating_sub(from);
            for chunk in page["document"]["chunks"].as_array().expect("chunks") {
                seen.insert(chunk["chunk_id"].as_str().unwrap_or_default().to_string());
            }
            offset = page["next_offset"].as_u64().map(|next| next as usize);
            pages.push(page);
            assert!(pages.len() < 40, "the window chain must terminate");
        }
        (pages, chars, seen.len())
    }

    fn windowed_text_server(chars: usize) -> MockServer {
        let server = MockServer::start();
        let paragraph = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu ";
        let mut body = String::new();
        while body.len() < chars {
            body.push_str(paragraph);
            body.push_str(paragraph);
            body.push_str("\n\n");
        }
        server.mock(move |when, then| {
            when.method(GET).path("/text");
            then.status(200)
                .header("content-type", "text/plain")
                .body(body);
        });
        server
    }

    #[tokio::test]
    async fn plain_text_total_does_not_vary_with_the_caller_window() {
        let server = windowed_text_server(20_000);
        let state = plain_state();
        let mut totals = Vec::new();
        for window in [2_000usize, 8_000, 12_000] {
            let mut request = args(server.url("/text"), Some(window));
            request.offset = Some(0);
            request.limit = Some(50_000);
            let value = run_web_fetch(state.clone(), request)
                .await
                .expect("wide read");
            assert_eq!(value["text_from"].as_u64(), Some(0));
            totals.push(value["text_total"].as_u64().expect("text_total"));
        }
        assert!(
            totals.iter().all(|total| *total == totals[0]),
            "text_total must not vary with the caller window: {totals:?}"
        );
        assert!(
            totals[0] > 12_000,
            "the document must exceed the default window, saw {}",
            totals[0]
        );
    }

    #[tokio::test]
    async fn plain_text_windows_reach_the_tail_and_compose() {
        let server = windowed_text_server(20_000);
        let state = plain_state();
        let url = server.url("/text");

        let mut wide_args = args(url.clone(), None);
        wide_args.offset = Some(0);
        wide_args.limit = Some(50_000);
        let wide = run_web_fetch(state.clone(), wide_args)
            .await
            .expect("wide read");
        let total = wide["text_total"].as_u64().expect("text_total") as usize;
        let whole = wide["text"].as_str().unwrap_or_default().to_string();
        assert_eq!(whole.chars().count(), total);

        let limit = 2_000usize;
        let mut offset = 0usize;
        let mut composed = String::new();
        let mut windows = 0usize;
        loop {
            let mut request = args(url.clone(), None);
            request.offset = Some(offset);
            request.limit = Some(limit);
            let page = run_web_fetch(state.clone(), request).await.expect("window");
            windows += 1;
            assert!(windows < 40, "the window chain must terminate");
            let from = page["text_from"].as_u64().expect("text_from") as usize;
            let to = page["text_to"].as_u64().expect("text_to") as usize;
            assert_eq!(from, offset);
            assert_eq!(page["text_total"].as_u64(), Some(total as u64));
            composed.push_str(page["text"].as_str().unwrap_or_default());
            match page["next_offset"].as_u64() {
                Some(next) => {
                    assert_eq!(next as usize, to);
                    offset = next as usize;
                }
                None => break,
            }
        }
        assert!(windows > 5, "a 20k document must span several windows");
        assert_eq!(composed, whole);

        let plain = run_web_fetch(state.clone(), args(url.clone(), None))
            .await
            .expect("unaddressed");
        assert_eq!(plain["document"]["text_truncated"], serde_json::json!(true));
        assert!(plain.get("text_total").is_none());
        assert!(plain.get("next_offset").is_none());

        let mut first_args = args(url, None);
        first_args.offset = Some(0);
        first_args.limit = Some(limit);
        let first = run_web_fetch(state, first_args)
            .await
            .expect("first window");
        assert_eq!(first["document"]["text_truncated"], serde_json::json!(true));
        assert!(first["next_offset"].as_u64().is_some());
    }

    #[tokio::test]
    async fn a_document_larger_than_one_window_is_still_served() {
        let server = windowed_page_server(40_000);
        let (pages, chars, chunks) =
            walk_document(plain_state(), server.url("/long"), Some(2_000)).await;

        assert!(pages.len() > 1, "a 40k page cannot fit one 2k window");
        assert!(
            chars > 20_000,
            "the document must cover most of the page, saw {chars}"
        );
        assert!(chunks > 10, "the document must be chunked, saw {chunks}");
        for page in &pages {
            for chunk in page["document"]["chunks"].as_array().expect("chunks") {
                let chars = chunk["text"].as_str().unwrap_or_default().chars().count();
                assert!(
                    chars <= 4_096,
                    "a chunk must stay inside the chunk budget, saw {chars}"
                );
            }
        }
        let first_text = pages[0]["text"].as_str().unwrap_or_default();
        assert!(!first_text.is_empty());
    }

    #[tokio::test]
    async fn truncation_flags_never_claim_completeness_below_the_document() {
        let long = windowed_page_server(40_000);
        let small = windowed_page_server(400);

        let cases = [
            (
                "small page, no window",
                run_web_fetch(plain_state(), args(small.url("/long"), None)).await,
            ),
            (
                "small page, explicit window",
                run_web_fetch(plain_state(), args(small.url("/long"), Some(4_000))).await,
            ),
            (
                "long page, default window",
                run_web_fetch(plain_state(), args(long.url("/long"), None)).await,
            ),
            (
                "long page, cap reached",
                run_web_fetch(capped_state(2_000), args(long.url("/long"), None)).await,
            ),
        ];

        for (label, result) in cases {
            let value = result.expect(label);
            let document = &value["document"];
            let text_truncated = document["text_truncated"].as_bool().unwrap_or_default();
            let document_truncated = document
                .get("document_truncated")
                .and_then(|flag| flag.as_bool())
                .unwrap_or(false);
            let returned = document["text_chars_returned"].as_u64().unwrap_or_default() as usize;
            let addressable = page_chars(document);
            let boundaries = chunk_count(document);

            if !text_truncated && !document_truncated {
                assert!(
                    returned + boundaries >= addressable,
                    "{label}: both flags are false but only {returned} of {addressable} characters are returned"
                );
            }

            match label {
                "small page, no window" | "small page, explicit window" => {
                    assert!(!text_truncated, "{label}: a 400-byte page fits the window");
                    assert!(
                        !document_truncated,
                        "{label}: nothing was extracted past a cap"
                    );
                }
                "long page, default window" => {
                    assert!(text_truncated, "{label}: the window clipped the document");
                    assert!(
                        !document_truncated,
                        "{label}: extraction reached the whole page"
                    );
                }
                _ => {
                    assert!(
                        document_truncated,
                        "{label}: extraction stopped at the configured cap"
                    );
                    assert!(
                        returned <= 2_000,
                        "{label}: the returned text must stay inside the cap-sized window"
                    );
                }
            }
        }
    }

    #[tokio::test]
    async fn document_total_is_caller_independent() {
        let server = windowed_page_server(40_000);
        let state = plain_state();
        let mut totals = Vec::new();
        for window in [2_000usize, 8_000, 12_000] {
            let (pages, chars, chunks) =
                walk_document(state.clone(), server.url("/long"), Some(window)).await;
            totals.push(chars);
            assert!(chunks > 0);

            let mut seen = std::collections::HashSet::new();
            for page in &pages {
                let mut per_page = std::collections::HashSet::new();
                for chunk in page["document"]["chunks"].as_array().expect("chunks") {
                    let id = chunk["chunk_id"].as_str().unwrap_or_default().to_string();
                    assert!(
                        per_page.insert(id.clone()),
                        "a chunk must appear once per window"
                    );
                    seen.insert(id);
                }
            }
            assert_eq!(seen.len(), chunks, "no chunk may be lost across windows");
            assert!(chunks > 10, "the document must be chunked, saw {chunks}");

            let blocks = pages[0]["document"]["blocks"].as_array().expect("blocks");
            let mut expected_start = 0usize;
            for chunk in pages[0]["document"]["chunks"].as_array().expect("chunks") {
                let start = chunk["block_start"].as_u64().unwrap_or_default() as usize;
                let end = chunk["block_end"].as_u64().unwrap_or_default() as usize;
                assert_eq!(start, expected_start, "chunk coverage must be contiguous");
                assert!(end >= start);
                expected_start = end + 1;
            }
            assert!(expected_start <= blocks.len());
        }
        assert_eq!(totals[0], totals[1]);
        assert_eq!(totals[1], totals[2]);
    }

    #[tokio::test]
    async fn cache_hit_matches_miss_and_reprojects_per_window() {
        let server = windowed_page_server(40_000);
        let url = server.url("/long");

        let cold_4k = run_web_fetch(plain_state(), args(url.clone(), Some(4_000)))
            .await
            .expect("cold 4k");
        assert_eq!(cold_4k["cache_status"], serde_json::json!("miss"));

        let warm_state = plain_state();
        let wide = run_web_fetch(warm_state.clone(), args(url.clone(), Some(8_000)))
            .await
            .expect("wide");
        let hit_4k = run_web_fetch(warm_state.clone(), args(url.clone(), Some(4_000)))
            .await
            .expect("hit 4k");
        assert_eq!(wide["cache_status"], serde_json::json!("miss"));
        assert_eq!(hit_4k["cache_status"], serde_json::json!("hit"));

        let mut left = cold_4k.clone();
        let mut right = hit_4k.clone();
        left["cache_status"] = serde_json::Value::Null;
        right["cache_status"] = serde_json::Value::Null;
        left["cache_age_seconds"] = serde_json::Value::Null;
        right["cache_age_seconds"] = serde_json::Value::Null;
        assert_eq!(
            left, right,
            "a cache hit must return the bytes a cold fetch of the same window returns"
        );

        let narrow_chars = hit_4k["text"].as_str().unwrap_or_default().chars().count();
        let wide_chars = wide["text"].as_str().unwrap_or_default().chars().count();
        assert!(
            narrow_chars <= 4_000,
            "the narrow window must bound its own text, saw {narrow_chars}"
        );
        assert!(
            narrow_chars < wide_chars,
            "a shared document must still project per caller window"
        );
        assert_eq!(
            hit_4k["document"]["text_truncated"],
            serde_json::json!(true)
        );
    }

    #[tokio::test]
    async fn shared_derived_entry_frames_each_url_for_title_description_and_text() {
        let server_a = shared_derived_page_server();
        let server_b = shared_derived_page_server();
        let state = framed_state();
        let url_a = server_a.url("/shared");
        let url_b = server_b.url("/shared");
        let detail = Some(eggsearch::mcp::projection::ResponseDetail::Standard);
        let mut miss_a_args = args(url_a.clone(), Some(4_000));
        miss_a_args.response_detail = detail;
        let mut miss_b_args = args(url_b.clone(), Some(4_000));
        miss_b_args.response_detail = detail;
        let mut hit_a_args = args(url_a.clone(), Some(4_000));
        hit_a_args.response_detail = detail;
        let mut hit_b_args = args(url_b.clone(), Some(4_000));
        hit_b_args.response_detail = detail;
        let miss_a = run_web_fetch(state.clone(), miss_a_args)
            .await
            .expect("miss a");
        let miss_b = run_web_fetch(state.clone(), miss_b_args)
            .await
            .expect("miss b");
        let hit_a = run_web_fetch(state.clone(), hit_a_args)
            .await
            .expect("hit a");
        let hit_b = run_web_fetch(state.clone(), hit_b_args)
            .await
            .expect("hit b");
        assert_eq!(miss_a["cache_status"], serde_json::json!("miss"));
        assert_eq!(miss_b["cache_status"], serde_json::json!("miss"));
        assert_eq!(hit_a["cache_status"], serde_json::json!("hit"));
        assert_eq!(hit_b["cache_status"], serde_json::json!("hit"));
        assert_ne!(miss_a["final_url"], miss_b["final_url"]);
        for (label, value) in [
            ("miss_a", &miss_a),
            ("miss_b", &miss_b),
            ("hit_a", &hit_a),
            ("hit_b", &hit_b),
        ] {
            let final_url = value["final_url"].as_str().expect("final_url");
            for field in ["title", "description", "text"] {
                let framed = value[field]
                    .as_str()
                    .unwrap_or_else(|| panic!("{label} is missing {field}"));
                let prefix = format!("<<<EXTERNAL_UNTRUSTED field={field} id={final_url}>>>");
                assert!(
                    framed.starts_with(&prefix),
                    "{label} {field} must frame {final_url}: {framed}"
                );
            }
            assert_eq!(value["trust_markers"]["text_framed"], true, "{label}");
            assert_eq!(value["trust_markers"]["text_sanitized"], true, "{label}");
        }
        assert!(!hit_a["title"]
            .as_str()
            .expect("hit_a title")
            .contains(miss_b["final_url"].as_str().expect("final b")));
        assert!(!hit_b["title"]
            .as_str()
            .expect("hit_b title")
            .contains(miss_a["final_url"].as_str().expect("final a")));
        assert_eq!(
            normalized_cache_response(miss_a),
            normalized_cache_response(hit_a),
            "a same-URL hit must match the original miss"
        );
        assert_eq!(
            normalized_cache_response(miss_b),
            normalized_cache_response(hit_b),
            "a same-URL hit must match the original miss"
        );
    }

    #[tokio::test]
    async fn shared_derived_entry_without_sanitization_keeps_unframed_metadata() {
        let server_a = shared_derived_page_server();
        let server_b = shared_derived_page_server();
        let state = plain_state();
        let url_a = server_a.url("/shared");
        let url_b = server_b.url("/shared");
        let detail = Some(eggsearch::mcp::projection::ResponseDetail::Standard);
        let mut miss_a_args = args(url_a.clone(), Some(4_000));
        miss_a_args.response_detail = detail;
        let mut miss_b_args = args(url_b.clone(), Some(4_000));
        miss_b_args.response_detail = detail;
        let mut hit_a_args = args(url_a.clone(), Some(4_000));
        hit_a_args.response_detail = detail;
        let mut hit_b_args = args(url_b, Some(4_000));
        hit_b_args.response_detail = detail;
        let miss_a = run_web_fetch(state.clone(), miss_a_args)
            .await
            .expect("miss a");
        let miss_b = run_web_fetch(state.clone(), miss_b_args)
            .await
            .expect("miss b");
        let hit_a = run_web_fetch(state.clone(), hit_a_args)
            .await
            .expect("hit a");
        let hit_b = run_web_fetch(state.clone(), hit_b_args)
            .await
            .expect("hit b");
        assert_eq!(hit_a["cache_status"], serde_json::json!("hit"));
        assert_eq!(hit_b["cache_status"], serde_json::json!("hit"));
        for (label, value) in [
            ("miss_a", &miss_a),
            ("miss_b", &miss_b),
            ("hit_a", &hit_a),
            ("hit_b", &hit_b),
        ] {
            assert_eq!(
                value["title"],
                serde_json::json!("Shared Derived Title"),
                "{label}"
            );
            assert_eq!(
                value["description"],
                serde_json::json!("Shared derived description"),
                "{label}"
            );
            assert_eq!(value["trust_markers"]["text_framed"], false, "{label}");
            assert!(!value["text"]
                .as_str()
                .expect("text")
                .contains("EXTERNAL_UNTRUSTED"));
        }
        assert_eq!(
            normalized_cache_response(miss_a),
            normalized_cache_response(hit_a)
        );
        assert_eq!(
            normalized_cache_response(miss_b),
            normalized_cache_response(hit_b)
        );
    }
}

mod derived_cache_projection {
    use super::*;
    use httpmock::prelude::*;

    #[derive(Clone, Copy)]
    enum RequestShape {
        Plain,
        Addressed { offset: usize, limit: usize },
    }

    struct SharedCase {
        path_a: &'static str,
        path_b: &'static str,
        content_type: &'static str,
        content_type_b: Option<&'static str>,
        body: Vec<u8>,
        headers_a: Vec<(&'static str, String)>,
        headers_b: Vec<(&'static str, String)>,
        sanitize_output: bool,
        max_chars: usize,
        shape: RequestShape,
        extract_mode: Option<eggsearch::core::fetch::ExtractMode>,
        include_links: Option<bool>,
    }

    impl SharedCase {
        fn new(content_type: &'static str, body: Vec<u8>) -> Self {
            Self {
                path_a: "/shared",
                path_b: "/shared",
                content_type,
                content_type_b: None,
                body,
                headers_a: Vec::new(),
                headers_b: Vec::new(),
                sanitize_output: false,
                max_chars: 4_000,
                shape: RequestShape::Plain,
                extract_mode: None,
                include_links: None,
            }
        }
    }

    struct SharedResponses {
        url_a: String,
        url_b: String,
        miss_a: serde_json::Value,
        miss_b: serde_json::Value,
        hit_a: serde_json::Value,
        hit_b: serde_json::Value,
        recross_b: serde_json::Value,
    }

    fn state(sanitize_output: bool) -> Arc<ServerState> {
        let mut cfg = AppConfig::default();
        cfg.fetch.allow_localhost = true;
        cfg.fetch.allow_private_network = true;
        cfg.fetch.sanitize_output = sanitize_output;
        Arc::new(ServerState::build(cfg).expect("state builds"))
    }

    fn normalized_cache_response(mut value: serde_json::Value) -> serde_json::Value {
        value["cache_status"] = serde_json::Value::Null;
        value["cache_age_seconds"] = serde_json::Value::Null;
        value
    }

    fn origin_of(url: &str) -> String {
        let parsed = url::Url::parse(url).expect("valid url");
        parsed
            .join("/")
            .expect("origin")
            .as_str()
            .trim_end_matches('/')
            .to_string()
    }

    fn shared_server_with(
        path: &'static str,
        content_type: &'static str,
        body: Vec<u8>,
        headers: Vec<(&'static str, String)>,
    ) -> MockServer {
        let server = MockServer::start();
        server.mock(move |when, then| {
            when.method(GET).path(path);
            let mut then = then
                .status(200)
                .header("content-type", content_type)
                .body(body.as_slice());
            for (name, value) in &headers {
                then = then.header(*name, value.as_str());
            }
        });
        server
    }

    fn shared_server(content_type: &'static str, body: Vec<u8>) -> MockServer {
        shared_server_with("/shared", content_type, body, Vec::new())
    }

    fn fetch_request(url: String, shape: RequestShape, bypass: bool) -> WebFetchArgs {
        let mut request = WebFetchArgs {
            url,
            max_chars: Some(4_000),
            response_detail: Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic),
            ..Default::default()
        };
        if let RequestShape::Addressed { offset, limit } = shape {
            request.offset = Some(offset);
            request.limit = Some(limit);
        }
        if bypass {
            request.cache_policy = Some(eggsearch::core::fetch::FetchCachePolicy::Bypass);
        }
        request
    }

    fn fetch_request_with(
        url: String,
        shape: RequestShape,
        bypass: bool,
        extract_mode: Option<eggsearch::core::fetch::ExtractMode>,
        include_links: Option<bool>,
        max_chars: usize,
    ) -> WebFetchArgs {
        let mut request = fetch_request(url, shape, bypass);
        request.max_chars = Some(max_chars);
        request.extract_mode = extract_mode;
        request.include_links = include_links;
        request
    }

    async fn shared_responses(
        content_type: &'static str,
        body: Vec<u8>,
        sanitize_output: bool,
        shape: RequestShape,
    ) -> SharedResponses {
        let mut case = SharedCase::new(content_type, body);
        case.sanitize_output = sanitize_output;
        case.shape = shape;
        shared_responses_for(case).await
    }

    async fn shared_responses_for(case: SharedCase) -> SharedResponses {
        shared_responses_for_with_state(case).await.0
    }

    async fn shared_responses_for_with_state(
        case: SharedCase,
    ) -> (SharedResponses, Arc<ServerState>) {
        let shape = case.shape;
        let extract_mode = case.extract_mode;
        let include_links = case.include_links;
        let max_chars = case.max_chars;
        let content_type_b = case.content_type_b.unwrap_or(case.content_type);
        let server_a = shared_server_with(
            case.path_a,
            case.content_type,
            case.body.clone(),
            case.headers_a,
        );
        let server_b = shared_server_with(case.path_b, content_type_b, case.body, case.headers_b);
        let url_a = server_a.url(case.path_a);
        let url_b = server_b.url(case.path_b);
        let state = state(case.sanitize_output);
        let request = |url: String, bypass: bool| {
            fetch_request_with(url, shape, bypass, extract_mode, include_links, max_chars)
        };
        let miss_a = run_web_fetch(state.clone(), request(url_a.clone(), false))
            .await
            .expect("miss a");
        assert_eq!(miss_a["cache_status"], serde_json::json!("miss"));
        let miss_b = run_web_fetch(state.clone(), request(url_b.clone(), false))
            .await
            .expect("miss b");
        assert_eq!(miss_b["cache_status"], serde_json::json!("miss"));
        let hit_a = run_web_fetch(state.clone(), request(url_a.clone(), false))
            .await
            .expect("hit a");
        assert_eq!(hit_a["cache_status"], serde_json::json!("hit"));
        let hit_b = run_web_fetch(state.clone(), request(url_b.clone(), false))
            .await
            .expect("hit b");
        assert_eq!(hit_b["cache_status"], serde_json::json!("hit"));
        run_web_fetch(state.clone(), request(url_a.clone(), true))
            .await
            .expect("bypass a");
        let recross_b = run_web_fetch(state.clone(), request(url_b.clone(), false))
            .await
            .expect("recross b");
        assert_eq!(recross_b["cache_status"], serde_json::json!("hit"));
        (
            SharedResponses {
                url_a,
                url_b,
                miss_a,
                miss_b,
                hit_a,
                hit_b,
                recross_b,
            },
            state,
        )
    }

    fn assert_field_frame(value: &serde_json::Value, field: &str, url: &str, sanitize: bool) {
        if let Some(text) = value[field].as_str() {
            if sanitize {
                let prefix = format!("<<<EXTERNAL_UNTRUSTED field={field} id={url}>>>");
                assert!(
                    text.starts_with(&prefix),
                    "{field} must frame {url}: {text}"
                );
                assert!(
                    text.ends_with("<<<END>>>"),
                    "{field} must be closed: {text}"
                );
            } else {
                assert!(
                    !text.contains("EXTERNAL_UNTRUSTED") && !text.contains("<<<END>>>"),
                    "{field} must stay unframed: {text}"
                );
            }
        }
    }

    fn assert_frames_and_isolation(
        value: &serde_json::Value,
        own_url: &str,
        other_url: &str,
        sanitize: bool,
    ) {
        for field in ["title", "description", "text"] {
            assert_field_frame(value, field, own_url, sanitize);
        }
        if let Some(parts) = value["document"]["parts"].as_array() {
            for part in parts {
                if let Some(title) = part["title"].as_str() {
                    if sanitize {
                        let prefix = format!(
                            "<<<EXTERNAL_UNTRUSTED field=document_part_title id={own_url}>>>"
                        );
                        assert!(title.starts_with(&prefix), "part title frame: {title}");
                    } else {
                        assert!(!title.contains("EXTERNAL_UNTRUSTED"), "part title: {title}");
                    }
                }
                let text = part["text"].as_str().expect("part text");
                if sanitize {
                    let prefix =
                        format!("<<<EXTERNAL_UNTRUSTED field=document_part id={own_url}>>>");
                    assert!(text.starts_with(&prefix), "part text frame: {text}");
                } else {
                    assert!(!text.contains("EXTERNAL_UNTRUSTED"), "part text: {text}");
                }
                assert_eq!(
                    part["chars"].as_u64(),
                    Some(text.chars().count() as u64),
                    "part chars must match rendered text"
                );
            }
        }
        let serialized = value.to_string();
        assert!(
            !serialized.contains(other_url),
            "response for {own_url} must not contain {other_url}: {serialized}"
        );
    }

    fn assert_shared_case(responses: &SharedResponses, sanitize: bool, addressed: bool) {
        for (value, url, other) in [
            (&responses.miss_a, &responses.url_a, &responses.url_b),
            (&responses.miss_b, &responses.url_b, &responses.url_a),
            (&responses.hit_a, &responses.url_a, &responses.url_b),
            (&responses.hit_b, &responses.url_b, &responses.url_a),
            (&responses.recross_b, &responses.url_b, &responses.url_a),
        ] {
            assert_frames_and_isolation(value, url, other, sanitize);
        }
        assert_eq!(
            normalized_cache_response(responses.miss_a.clone()),
            normalized_cache_response(responses.hit_a.clone()),
            "same-url hit a must equal miss a"
        );
        assert_eq!(
            normalized_cache_response(responses.miss_b.clone()),
            normalized_cache_response(responses.hit_b.clone()),
            "same-url hit b must equal miss b"
        );
        assert_eq!(
            normalized_cache_response(responses.miss_b.clone()),
            normalized_cache_response(responses.recross_b.clone()),
            "cross-url hit b must equal fresh miss b"
        );
        if addressed {
            let doc_a = responses.hit_a["doc_id"].as_str().expect("hit a doc_id");
            let doc_b = responses.hit_b["doc_id"].as_str().expect("hit b doc_id");
            assert!(doc_a.starts_with("doc_"));
            assert!(doc_b.starts_with("doc_"));
            assert_ne!(doc_a, doc_b, "distinct URLs must have distinct doc ids");
            assert_eq!(
                responses.miss_a["doc_id"], responses.hit_a["doc_id"],
                "address hit a doc_id must match miss a"
            );
            assert_eq!(
                responses.miss_b["doc_id"], responses.hit_b["doc_id"],
                "address hit b doc_id must match miss b"
            );
            assert_eq!(
                responses.miss_b["doc_id"], responses.recross_b["doc_id"],
                "cross-url address hit b doc_id must match miss b"
            );
            let chunks_a = responses.hit_a["document"]["chunks"]
                .as_array()
                .expect("chunks a");
            let chunks_b = responses.hit_b["document"]["chunks"]
                .as_array()
                .expect("chunks b");
            assert!(!chunks_a.is_empty());
            assert!(!chunks_b.is_empty());
            for (hit_chunks, miss_chunks, label) in [
                (
                    chunks_a,
                    responses.miss_a["document"]["chunks"].as_array().unwrap(),
                    "a",
                ),
                (
                    chunks_b,
                    responses.miss_b["document"]["chunks"].as_array().unwrap(),
                    "b",
                ),
                (
                    responses.recross_b["document"]["chunks"]
                        .as_array()
                        .unwrap(),
                    responses.miss_b["document"]["chunks"].as_array().unwrap(),
                    "recross b",
                ),
            ] {
                assert_eq!(hit_chunks.len(), miss_chunks.len(), "{label} chunk count");
                for (hit_chunk, miss_chunk) in hit_chunks.iter().zip(miss_chunks) {
                    assert!(hit_chunk["chunk_id"]
                        .as_str()
                        .expect("chunk id")
                        .starts_with("chunk_"));
                    assert_eq!(hit_chunk, miss_chunk, "{label} chunk parity");
                }
            }
            let kind_a = responses.hit_a["document"]["kind"]
                .as_str()
                .unwrap_or_default();
            let ids_a: Vec<&str> = chunks_a
                .iter()
                .map(|chunk| chunk["chunk_id"].as_str().unwrap())
                .collect();
            let ids_b: Vec<&str> = chunks_b
                .iter()
                .map(|chunk| chunk["chunk_id"].as_str().unwrap())
                .collect();
            if kind_a != "pdf" {
                assert_ne!(ids_a, ids_b, "distinct URLs must derive distinct chunk ids");
            }
        }
    }

    fn html_blocks_body() -> Vec<u8> {
        b"<!doctype html><html><head><title>Shared HTML Title</title><meta name=\"description\" content=\"Shared HTML description\"></head><body><main><h1>Heading</h1><p>shared html body alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron pi rho sigma tau upsilon phi chi psi omega shared html body alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu</p><p>second paragraph with more text for chunk and window coverage alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu</p></main></body></html>".to_vec()
    }

    fn html_empty_blocks_body() -> Vec<u8> {
        b"<!doctype html><html><head><title>Empty Blocks Title</title><meta name=\"description\" content=\"Empty blocks description\"></head><body></body></html>".to_vec()
    }

    fn plain_text_body() -> Vec<u8> {
        b"shared plain text body alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron pi rho sigma tau upsilon phi chi psi omega shared plain text body alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu".to_vec()
    }

    fn markdown_body() -> Vec<u8> {
        b"# Shared Markdown Title\n\nshared markdown body alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu\n\n## Second section\n\nmore markdown body alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu".to_vec()
    }

    #[tokio::test]
    async fn shared_derived_entry_reprojects_html_blocks_for_each_url() {
        for sanitize in [false, true] {
            let responses = shared_responses(
                "text/html",
                html_blocks_body(),
                sanitize,
                RequestShape::Addressed {
                    offset: 5,
                    limit: 50,
                },
            )
            .await;
            assert_shared_case(&responses, sanitize, true);
        }
    }

    #[tokio::test]
    async fn shared_derived_entry_reprojects_html_empty_blocks_for_each_url() {
        for sanitize in [false, true] {
            let responses = shared_responses(
                "text/html",
                html_empty_blocks_body(),
                sanitize,
                RequestShape::Plain,
            )
            .await;
            assert_shared_case(&responses, sanitize, false);
        }
    }

    #[tokio::test]
    async fn shared_derived_entry_reprojects_plain_text_for_each_url() {
        for sanitize in [false, true] {
            let responses = shared_responses(
                "text/plain",
                plain_text_body(),
                sanitize,
                RequestShape::Addressed {
                    offset: 5,
                    limit: 50,
                },
            )
            .await;
            assert_shared_case(&responses, sanitize, true);
        }
    }

    #[tokio::test]
    async fn shared_derived_entry_reprojects_markdown_for_each_url() {
        for sanitize in [false, true] {
            let responses = shared_responses(
                "text/markdown",
                markdown_body(),
                sanitize,
                RequestShape::Addressed {
                    offset: 0,
                    limit: 40,
                },
            )
            .await;
            assert_shared_case(&responses, sanitize, true);
        }
    }

    #[cfg(feature = "documents")]
    fn csv_body() -> Vec<u8> {
        let mut text = String::from("name,value");
        for row in 1..=400 {
            text.push('\n');
            text.push_str(&format!("name{row},value{row}"));
        }
        text.into_bytes()
    }

    #[cfg(feature = "documents")]
    #[tokio::test]
    async fn shared_derived_entry_reframes_container_parts_and_text_for_each_url() {
        for sanitize in [false, true] {
            let responses =
                shared_responses("text/csv", csv_body(), sanitize, RequestShape::Plain).await;
            assert_shared_case(&responses, sanitize, false);
            let parts = responses.hit_a["document"]["parts"]
                .as_array()
                .expect("container parts");
            assert!(parts.len() >= 2, "csv fixture must have multiple parts");
            assert!(responses.hit_a["document"]["text_truncated"] == true);
        }
    }

    #[cfg(feature = "pdf")]
    fn pdf_body() -> Vec<u8> {
        use lopdf::content::{Content, Operation};
        use lopdf::{dictionary, Document, Object, Stream};
        let text = "Shared PDF Title body alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron pi rho sigma tau upsilon phi chi psi omega";
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let font_id = doc.add_object(dictionary! {
            "Type" => "Font",
            "Subtype" => "Type1",
            "BaseFont" => "Helvetica",
        });
        let resources_id = doc.add_object(dictionary! {
            "Font" => dictionary! { "F1" => font_id },
        });
        let content = Content {
            operations: vec![
                Operation::new("BT", vec![]),
                Operation::new("Tf", vec!["F1".into(), 12.into()]),
                Operation::new("Td", vec![100.into(), 700.into()]),
                Operation::new("Tj", vec![Object::string_literal(text)]),
                Operation::new("ET", vec![]),
            ],
        };
        let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
            "Contents" => content_id,
            "Resources" => resources_id,
        });
        doc.objects.insert(
            pages_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => vec![page_id.into()],
                "Count" => 1,
            }),
        );
        let catalog_id = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        let info_id = doc.add_object(dictionary! {
            "Title" => Object::string_literal("Shared PDF Document Title"),
        });
        doc.trailer.set("Root", catalog_id);
        doc.trailer.set("Info", info_id);
        let mut bytes = Vec::new();
        doc.save_to(&mut bytes).unwrap();
        bytes
    }

    #[cfg(feature = "pdf")]
    #[tokio::test]
    async fn shared_derived_entry_reframes_pdf_text_and_identity_for_each_url() {
        for sanitize in [false, true] {
            let responses = shared_responses(
                "application/pdf",
                pdf_body(),
                sanitize,
                RequestShape::Addressed {
                    offset: 0,
                    limit: 40,
                },
            )
            .await;
            assert_shared_case(&responses, sanitize, true);
            assert_eq!(
                responses.hit_a["document"]["kind"],
                serde_json::json!("pdf")
            );
            assert!(responses.hit_a["title"].is_string());
        }
    }

    fn html_links_body() -> Vec<u8> {
        b"<!doctype html><html><head><title>Shared Links Title</title><meta name=\"description\" content=\"Shared links description\"></head><body><main><h1>Links Heading</h1><p>Shared body with <a href=\"/relative-target\">relative target</a> and <a href=\"https://github.com/org/repo/issues/7\">issue target</a> for link projection across shared entries.</p></main></body></html>".to_vec()
    }

    fn html_many_links_body() -> Vec<u8> {
        let mut body = String::from(
            "<!doctype html><html><head><title>Shared Cap Title</title></head><body><main>",
        );
        for index in 0..(eggsearch::fetch::extract::MAX_LINKS + 5) {
            body.push_str(&format!("<a href=\"/page-{index}\">page {index}</a>"));
        }
        body.push_str(&format!("<a href=\"/{}\">overlong</a>", "x".repeat(700)));
        body.push_str("</main></body></html>");
        body.into_bytes()
    }

    fn html_overlong_link_body() -> Vec<u8> {
        format!(
            "<!doctype html><html><head><title>Shared Overlong Title</title></head><body><main><a href=\"/{}\">overlong</a><a href=\"/ok\">ok</a></main></body></html>",
            "x".repeat(700)
        )
        .into_bytes()
    }

    fn assert_link_response(value: &serde_json::Value, origin: &str, other_origin: &str) {
        let links = value["links"].as_array().expect("links");
        assert_eq!(links.len(), 2, "links: {value}");
        assert_eq!(links[0]["url"], format!("{origin}/relative-target"));
        assert_eq!(links[0]["link_kind"], serde_json::json!("same_domain"));
        assert_eq!(links[0]["same_domain"], serde_json::json!(true));
        assert_eq!(links[1]["url"], "https://github.com/org/repo/issues/7");
        assert_eq!(links[1]["link_kind"], serde_json::json!("issue"));
        assert_eq!(links[1]["same_domain"], serde_json::json!(false));
        assert_eq!(value["links_seen"], serde_json::json!(2));
        assert!(!value["links_truncated"].as_bool().unwrap_or(false));
        assert!(!value.to_string().contains(other_origin));
    }

    fn assert_markdown_link_response(value: &serde_json::Value, origin: &str, other_origin: &str) {
        let target = format!("{origin}/relative-target");
        let text = value["text"].as_str().expect("text");
        assert!(text.contains(&target), "text must contain {target}: {text}");
        assert!(
            !text.contains(other_origin),
            "text leaked other origin: {text}"
        );
        let blocks = value["document"]["blocks"].as_array().expect("blocks");
        assert!(!blocks.is_empty());
        assert!(blocks.iter().any(|block| {
            block["text"]
                .as_str()
                .is_some_and(|text| text.contains(&target))
        }));
        let chunks = value["document"]["chunks"].as_array().expect("chunks");
        assert!(!chunks.is_empty());
        assert!(chunks.iter().any(|chunk| {
            chunk["text"]
                .as_str()
                .is_some_and(|text| text.contains(&target))
        }));
        assert!(!value.to_string().contains(other_origin));
    }

    #[tokio::test]
    async fn shared_derived_entry_reprojects_html_links_for_each_url() {
        for sanitize in [false, true] {
            for shape in [
                RequestShape::Plain,
                RequestShape::Addressed {
                    offset: 0,
                    limit: 400,
                },
            ] {
                let mut case = SharedCase::new("text/html", html_links_body());
                case.sanitize_output = sanitize;
                case.shape = shape;
                case.include_links = Some(true);
                let responses = shared_responses_for(case).await;
                let addressed = matches!(shape, RequestShape::Addressed { .. });
                assert_shared_case(&responses, sanitize, addressed);
                let origin_a = origin_of(&responses.url_a);
                let origin_b = origin_of(&responses.url_b);
                assert_link_response(&responses.hit_a, &origin_a, &origin_b);
                assert_link_response(&responses.hit_b, &origin_b, &origin_a);
                assert_link_response(&responses.recross_b, &origin_b, &origin_a);
            }
        }
    }

    #[tokio::test]
    async fn shared_derived_entry_reprojects_html_markdown_targets_for_each_url() {
        for sanitize in [false, true] {
            for shape in [
                RequestShape::Plain,
                RequestShape::Addressed {
                    offset: 0,
                    limit: 400,
                },
            ] {
                let mut case = SharedCase::new("text/html", html_links_body());
                case.sanitize_output = sanitize;
                case.shape = shape;
                case.extract_mode = Some(eggsearch::core::fetch::ExtractMode::Markdown);
                case.include_links = Some(true);
                let responses = shared_responses_for(case).await;
                let addressed = matches!(shape, RequestShape::Addressed { .. });
                assert_shared_case(&responses, sanitize, addressed);
                let origin_a = origin_of(&responses.url_a);
                let origin_b = origin_of(&responses.url_b);
                assert_markdown_link_response(&responses.hit_a, &origin_a, &origin_b);
                assert_markdown_link_response(&responses.hit_b, &origin_b, &origin_a);
            }
        }
    }

    #[tokio::test]
    async fn shared_derived_entry_matches_link_cap_and_overlong_filtering_for_each_url() {
        let mut case = SharedCase::new("text/html", html_many_links_body());
        case.include_links = Some(true);
        case.max_chars = 30_000;
        let responses = shared_responses_for(case).await;
        assert_shared_case(&responses, false, false);
        let origin_a = origin_of(&responses.url_a);
        let origin_b = origin_of(&responses.url_b);
        for (value, origin, other) in [
            (&responses.hit_a, &origin_a, &origin_b),
            (&responses.hit_b, &origin_b, &origin_a),
            (&responses.recross_b, &origin_b, &origin_a),
        ] {
            let links = value["links"].as_array().expect("links");
            assert_eq!(links.len(), eggsearch::fetch::extract::MAX_LINKS);
            assert_eq!(
                value["links_seen"],
                serde_json::json!(eggsearch::fetch::extract::MAX_LINKS + 6)
            );
            assert!(value["links_truncated"].as_bool().unwrap_or(false));
            assert_eq!(
                value["links_truncated_reason"],
                serde_json::json!("max_links")
            );
            assert!(links[0]["url"]
                .as_str()
                .is_some_and(|url| url.starts_with(origin)));
            assert!(!value.to_string().contains(other));
        }

        let mut overlong = SharedCase::new("text/html", html_overlong_link_body());
        overlong.include_links = Some(true);
        let responses = shared_responses_for(overlong).await;
        assert_shared_case(&responses, false, false);
        for value in [&responses.hit_a, &responses.hit_b, &responses.recross_b] {
            let links = value["links"].as_array().expect("links");
            assert_eq!(links.len(), 1);
            assert_eq!(value["links_seen"], serde_json::json!(2));
            assert!(!value["links_truncated"].as_bool().unwrap_or(false));
        }

        let mut disabled = SharedCase::new("text/html", html_links_body());
        disabled.include_links = Some(false);
        let responses = shared_responses_for(disabled).await;
        assert_shared_case(&responses, false, false);
        for value in [&responses.hit_a, &responses.hit_b, &responses.recross_b] {
            assert!(value["links"]
                .as_array()
                .is_none_or(|links| links.is_empty()));
            assert_eq!(value["links_seen"], serde_json::Value::Null);
            assert!(!value["links_truncated"].as_bool().unwrap_or(false));
        }
    }

    #[tokio::test]
    async fn shared_derived_entry_keeps_plain_text_classification_divergent_urls_apart() {
        let mut case = SharedCase::new("text/plain", plain_text_body());
        case.path_a = "/notes.txt";
        case.path_b = "/notes.md";
        let (responses, state) = shared_responses_for_with_state(case).await;
        assert_shared_case(&responses, false, false);
        assert_eq!(
            responses.miss_a["document"]["kind"],
            serde_json::json!("plain_text")
        );
        assert_eq!(
            responses.miss_b["document"]["kind"],
            serde_json::json!("markdown")
        );
        assert_eq!(
            responses.miss_a["document"]["metadata"]["source_extension"],
            serde_json::json!("txt")
        );
        assert_eq!(
            responses.miss_b["document"]["metadata"]["source_extension"],
            serde_json::json!("md")
        );
        assert_eq!(
            responses.miss_a["document"]["metadata"]["detected_language"],
            serde_json::Value::Null
        );
        assert_eq!(
            responses.miss_b["document"]["metadata"]["detected_language"],
            serde_json::json!("markdown")
        );
        let stats = state.fetch_cache.as_ref().expect("cache").stats().await;
        assert_eq!(stats.derived_entries, 2);
    }

    #[tokio::test]
    async fn shared_derived_entry_shares_html_like_classification_and_separates_language_hints() {
        let mut shared = SharedCase::new("text/html", html_links_body());
        shared.path_a = "/page.html";
        shared.path_b = "/page.htm";
        let (responses, state) = shared_responses_for_with_state(shared).await;
        assert_shared_case(&responses, false, false);
        assert_eq!(
            responses.miss_a["document"]["metadata"]["source_extension"],
            serde_json::json!("html")
        );
        assert_eq!(
            responses.miss_b["document"]["metadata"]["source_extension"],
            serde_json::json!("htm")
        );
        assert_eq!(
            responses.hit_b["document"]["metadata"]["source_extension"],
            serde_json::json!("htm")
        );
        assert_eq!(
            responses.hit_a["document"]["metadata"]["detected_language"],
            serde_json::json!("html")
        );
        assert_eq!(
            responses.hit_b["document"]["metadata"]["detected_language"],
            serde_json::json!("html")
        );
        let stats = state.fetch_cache.as_ref().expect("cache").stats().await;
        assert_eq!(stats.derived_entries, 1);

        let mut divergent = SharedCase::new("text/html", html_links_body());
        divergent.path_a = "/page.html";
        divergent.path_b = "/page.rs";
        let (responses, state) = shared_responses_for_with_state(divergent).await;
        assert_shared_case(&responses, false, false);
        assert_eq!(
            responses.miss_a["document"]["metadata"]["detected_language"],
            serde_json::json!("html")
        );
        assert_eq!(
            responses.miss_b["document"]["metadata"]["detected_language"],
            serde_json::json!("rust")
        );
        assert_eq!(
            responses.hit_b["document"]["metadata"]["source_extension"],
            serde_json::json!("rs")
        );
        let stats = state.fetch_cache.as_ref().expect("cache").stats().await;
        assert_eq!(stats.derived_entries, 2);
    }

    #[tokio::test]
    async fn shared_derived_entry_refreshes_header_derived_metadata_for_each_url() {
        let mut case = SharedCase::new("text/html; charset=utf-8", html_links_body());
        case.content_type_b = Some("text/html; charset=iso-8859-1");
        case.headers_a = vec![
            ("x-markdown-tokens", "111".to_string()),
            ("x-original-tokens", "222".to_string()),
        ];
        case.headers_b = vec![
            ("x-markdown-tokens", "333".to_string()),
            ("x-original-tokens", "444".to_string()),
        ];
        let (responses, state) = shared_responses_for_with_state(case).await;
        assert_shared_case(&responses, false, false);
        let meta_a = &responses.hit_a["document"]["metadata"];
        assert_eq!(meta_a["charset"], serde_json::json!("utf-8"));
        assert_eq!(meta_a["x-markdown-tokens"], serde_json::json!(111));
        assert_eq!(meta_a["x-original-tokens"], serde_json::json!(222));
        let meta_b = &responses.hit_b["document"]["metadata"];
        assert_eq!(meta_b["charset"], serde_json::json!("iso-8859-1"));
        assert_eq!(meta_b["x-markdown-tokens"], serde_json::json!(333));
        assert_eq!(meta_b["x-original-tokens"], serde_json::json!(444));
        let stats = state.fetch_cache.as_ref().expect("cache").stats().await;
        assert_eq!(stats.derived_entries, 1);
    }

    #[tokio::test]
    async fn raw_hit_derived_miss_reprojects_links_and_markdown_like_a_fresh_miss() {
        let server = shared_server("text/html", html_links_body());
        let url = server.url("/shared");
        let state = state(false);
        let mut base = WebFetchArgs {
            url: url.clone(),
            max_chars: Some(4_000),
            response_detail: Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic),
            include_links: Some(true),
            ..Default::default()
        };
        let first = run_web_fetch(state.clone(), base.clone())
            .await
            .expect("http miss");
        assert_eq!(first["cache_status"], serde_json::json!("miss"));
        let origin = origin_of(&url);

        base.extract_mode = Some(eggsearch::core::fetch::ExtractMode::Markdown);
        let derived_miss = run_web_fetch(state.clone(), base.clone())
            .await
            .expect("http raw hit derived miss");
        assert_eq!(derived_miss["cache_status"], serde_json::json!("hit"));
        assert_markdown_link_response(&derived_miss, &origin, "https://other.example/");
        let mut fresh_request = base.clone();
        fresh_request.cache_policy = Some(eggsearch::core::fetch::FetchCachePolicy::Bypass);
        let fresh = run_web_fetch(state.clone(), fresh_request)
            .await
            .expect("http bypass fresh");
        assert_eq!(
            normalized_cache_response(derived_miss.clone()),
            normalized_cache_response(fresh),
            "http raw-hit derived-miss must match a fresh miss"
        );
        let hit = run_web_fetch(state, base).await.expect("http derived hit");
        assert_eq!(hit["cache_status"], serde_json::json!("hit"));
        assert_eq!(
            normalized_cache_response(derived_miss),
            normalized_cache_response(hit)
        );
    }

    #[cfg(all(feature = "mock", feature = "browser"))]
    fn browser_state(url_body: Vec<u8>) -> Arc<ServerState> {
        use eggsearch::core::sanitize::TrustMarkers;
        use eggsearch::fetch::browser::{
            BrowserConfig, BrowserDiscovery, BrowserDiscoveryState, BrowserFamily,
            BrowserFetchOutcome, BrowserFetchResult, BrowserLifecycle, BrowserSource,
            FetchDisposition, FetchTransportKind, TransportResponse, TransportTiming,
        };
        let mut cfg = AppConfig::default();
        cfg.fetch.allow_localhost = true;
        cfg.fetch.allow_private_network = true;
        cfg.fetch.sanitize_output = true;
        cfg.fetch.browser.enabled = true;
        cfg.fetch.browser.policy = "browser".to_string();
        let mut state = Arc::new(ServerState::build(cfg).expect("state builds"));
        let discovery = BrowserDiscovery {
            path: std::path::PathBuf::from("/synthetic/chrome"),
            family: BrowserFamily::Chrome,
            version: "Chrome 120.0.0.0".to_string(),
            source: BrowserSource::AutoDiscovered,
            headed_capable: true,
        };
        let state_mut = Arc::get_mut(&mut state).expect("unique state");
        state_mut.browser_discovery_state = BrowserDiscoveryState::Available(discovery.clone());
        state_mut.browser_headed_discovery_state =
            BrowserDiscoveryState::Available(discovery.clone());
        state_mut.browser_lifecycle = Some(Arc::new(BrowserLifecycle::new(
            Some(discovery),
            BrowserConfig {
                enabled: true,
                ..BrowserConfig::default()
            },
        )));
        state_mut.browser_fetch_override = Some(Arc::new(move |request| {
            Ok(BrowserFetchOutcome {
                result: BrowserFetchResult {
                    response: TransportResponse {
                        transport: FetchTransportKind::Browser,
                        requested_url: request.url.clone(),
                        final_url: request.url,
                        status: Some(200),
                        headers: Vec::new(),
                        body: url_body.clone(),
                        content_type: Some("text/html".to_string()),
                        redirects: Vec::new(),
                        timing: TransportTiming::default(),
                        classification: Some(FetchDisposition::UsefulContent),
                    },
                    extracted_title: Some("Browser Shared Title".to_string()),
                    extracted_text: "<p>browser text</p>".to_string(),
                    trust_markers: TrustMarkers::default(),
                    warnings: Vec::new(),
                    challenge_completed: false,
                    challenge: None,
                },
                screenshot: None,
            })
        }));
        state
    }

    #[cfg(all(feature = "mock", feature = "browser"))]
    #[tokio::test]
    async fn shared_derived_entry_reframes_browser_document_for_each_url() {
        let url_a = "http://127.0.0.1:4101/shared.txt".to_string();
        let url_b = "http://127.0.0.1:4102/shared.txt".to_string();
        let state = browser_state(b"<html><head><title>Browser Shared Title</title></head><body><h1>Browser Heading</h1><p>browser shared body alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu</p></body></html>".to_vec());
        let mut req_a = WebFetchArgs {
            url: url_a.clone(),
            max_chars: Some(4_000),
            response_detail: Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic),
            ..Default::default()
        };
        req_a.render = Some("browser".to_string());
        let mut req_b = req_a.clone();
        req_b.url = url_b.clone();
        let miss_a = run_web_fetch(state.clone(), req_a.clone())
            .await
            .expect("browser miss a");
        let miss_b = run_web_fetch(state.clone(), req_b.clone())
            .await
            .expect("browser miss b");
        assert_eq!(miss_a["cache_status"], serde_json::json!("miss"));
        assert_eq!(miss_b["cache_status"], serde_json::json!("miss"));
        let hit_a = run_web_fetch(state.clone(), req_a.clone())
            .await
            .expect("browser hit a");
        let hit_b = run_web_fetch(state.clone(), req_b.clone())
            .await
            .expect("browser hit b");
        assert_eq!(hit_a["cache_status"], serde_json::json!("hit"));
        assert_eq!(hit_b["cache_status"], serde_json::json!("hit"));
        let responses = SharedResponses {
            url_a,
            url_b,
            miss_a,
            miss_b,
            hit_a,
            hit_b: hit_b.clone(),
            recross_b: hit_b,
        };
        assert_shared_case(&responses, true, false);
        assert!(responses.hit_a["document"]["chunks"].as_array().is_some());
        assert!(responses.hit_a["document"]["chunks"]
            .as_array()
            .unwrap()
            .iter()
            .all(|chunk| chunk["chunk_id"]
                .as_str()
                .is_some_and(|id| id.starts_with("chunk_"))));
    }

    #[cfg(all(feature = "mock", feature = "browser"))]
    #[tokio::test]
    async fn browser_raw_hit_derived_miss_reprojects_links_and_markdown_like_a_fresh_miss() {
        let url = "http://127.0.0.1:4103/shared.txt".to_string();
        let state = browser_state(
            b"<!doctype html><html><head><title>Browser Shared Title</title><meta name=\"description\" content=\"Shared links description\"></head><body><main><h1>Links Heading</h1><p>Shared body with <a href=\"/relative-target\">relative target</a> and <a href=\"https://github.com/org/repo/issues/7\">issue target</a> for link projection across shared entries.</p></main></body></html>".to_vec(),
        );
        let base = WebFetchArgs {
            url: url.clone(),
            max_chars: Some(4_000),
            response_detail: Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic),
            render: Some("browser".to_string()),
            ..Default::default()
        };
        let first = run_web_fetch(state.clone(), base.clone())
            .await
            .expect("browser text miss");
        assert_eq!(first["cache_status"], serde_json::json!("miss"));

        let mut variation = base.clone();
        variation.extract_mode = Some(eggsearch::core::fetch::ExtractMode::Markdown);
        variation.include_links = Some(true);
        let derived_miss = run_web_fetch(state.clone(), variation.clone())
            .await
            .expect("browser raw hit derived miss");
        assert_eq!(derived_miss["cache_status"], serde_json::json!("hit"));
        let origin = origin_of(&url);
        assert_markdown_link_response(&derived_miss, &origin, "https://other.example/");
        assert_link_response(&derived_miss, &origin, "https://other.example/");

        let mut fresh_request = variation.clone();
        fresh_request.cache_policy = Some(eggsearch::core::fetch::FetchCachePolicy::Bypass);
        let fresh = run_web_fetch(state.clone(), fresh_request)
            .await
            .expect("browser bypass fresh");
        assert_eq!(fresh["cache_status"], serde_json::json!("bypassed"));
        assert_eq!(
            normalized_cache_response(derived_miss.clone()),
            normalized_cache_response(fresh),
            "browser raw-hit derived-miss must match a fresh browser miss"
        );

        let stats = state.fetch_cache.as_ref().expect("cache").stats().await;
        assert_eq!(stats.raw_entries, 1);
        assert_eq!(stats.derived_entries, 2);
        let hit = run_web_fetch(state, variation)
            .await
            .expect("browser derived hit");
        assert_eq!(hit["cache_status"], serde_json::json!("hit"));
        assert_eq!(
            normalized_cache_response(derived_miss),
            normalized_cache_response(hit)
        );
    }
}

#[cfg(feature = "documents")]
mod document_error_mapping {
    use super::*;
    use httpmock::prelude::*;

    fn state() -> Arc<ServerState> {
        let mut config = AppConfig::default();
        config.fetch.allow_localhost = true;
        config.fetch.allow_private_network = true;
        Arc::new(ServerState::build(config).expect("state builds"))
    }

    fn fetch_args(url: String) -> WebFetchArgs {
        WebFetchArgs {
            url,
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn document_unsupported_container_is_capability_unavailable() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/legacy.odt");
            then.status(200)
                .header("content-type", "application/vnd.oasis.opendocument.text")
                .body("legacy body");
        });
        let error = run_web_fetch(state(), fetch_args(server.url("/legacy.odt")))
            .await
            .expect_err("unsupported document format is a capability miss");
        assert_eq!(
            error.code(),
            eggsearch::mcp::tools::ToolErrorCode::CapabilityUnavailable
        );
        assert_eq!(
            error.error_payload()["data"]["code"],
            "document_unsupported"
        );
    }

    #[tokio::test]
    async fn malformed_container_remains_upstream_failed() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/broken.docx");
            then.status(200)
                .header(
                    "content-type",
                    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                )
                .body(b"PK\x03\x04not-a-real-archive".as_slice());
        });
        let error = run_web_fetch(state(), fetch_args(server.url("/broken.docx")))
            .await
            .expect_err("malformed document container is an upstream failure");
        assert_eq!(
            error.code(),
            eggsearch::mcp::tools::ToolErrorCode::UpstreamFailed
        );
        let payload = error.error_payload();
        let message = payload["message"].as_str().expect("message is a string");
        assert!(
            message.contains("document_malformed"),
            "message names the fetch code: {message}"
        );
    }

    #[tokio::test]
    async fn csv_document_includes_detected_format_and_parts() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/table.csv");
            then.status(200)
                .header("content-type", "text/csv")
                .body("name,value\nalpha,1\nbeta,2\n");
        });
        let response = run_web_fetch(state(), fetch_args(server.url("/table.csv")))
            .await
            .expect("CSV fetch returns");
        assert_eq!(response["document"]["kind"], "csv");
        assert_eq!(response["document"]["format"], "csv");
        assert_eq!(
            response["document"]["parts"].as_array().map(Vec::len),
            Some(1)
        );
    }

    #[tokio::test]
    async fn a_csv_served_as_text_plain_keeps_the_rendered_document_shape() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/table.csv");
            then.status(200)
                .header("content-type", "text/plain; charset=utf-8")
                .body("name,value\nalpha,1\nbeta,2\n");
        });
        let response = run_web_fetch(state(), fetch_args(server.url("/table.csv")))
            .await
            .expect("CSV fetch returns");
        assert_eq!(response["document"]["kind"], "csv");
        assert_eq!(response["document"]["parts_total"], serde_json::json!(0));
        assert!(
            response["document"].get("format").is_none(),
            "a text/* content type is not extracted as a container document"
        );
        assert!(
            response["document"].get("parts").is_none(),
            "a rendered document carries no parts"
        );
    }
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn web_search_total_provider_failure_publishes_its_computed_diagnostics() {
    let engines = vec![
        MockEngine::failure("mock_a", MockFailure::Blocked),
        MockEngine::failure("mock_b", MockFailure::Timeout),
    ];
    let state = state_with_engines(test_cfg(), engines, Duration::from_secs(5));

    let error = run_web_search(state, args_for(&["mock_a", "mock_b"], "rust"))
        .await
        .expect_err("every selected provider fails");

    let payload = error.error_payload();
    assert_eq!(payload["code"], "upstream_failed");
    assert!(
        payload["message"]
            .as_str()
            .unwrap_or_default()
            .starts_with("all providers failed:"),
        "the message text is unchanged: {payload}"
    );

    let data = &payload["data"];
    assert_eq!(data["query"], "rust");
    assert!(data["mode"].is_string());

    let failed = data["providers_failed"]
        .as_array()
        .expect("providers_failed is an array");
    assert_eq!(failed.len(), 2);
    let mut classes: Vec<String> = failed
        .iter()
        .map(|failure| {
            failure["error_class"]
                .as_str()
                .expect("a failure carries its error_class")
                .to_string()
        })
        .collect();
    classes.sort();
    assert_eq!(classes, vec!["blocked".to_string(), "timeout".to_string()]);
    for failure in failed {
        assert!(failure["id"].is_string());
        assert!(failure["message"].is_string());
    }

    assert!(
        !data["warnings"]
            .as_array()
            .expect("warnings is an array")
            .is_empty(),
        "the failure publishes the warnings it computed: {data}"
    );
    assert!(
        !data["structured_warnings"]
            .as_array()
            .expect("structured_warnings is an array")
            .is_empty(),
        "the failure publishes the structured warnings it computed: {data}"
    );
    assert!(data["routing_decision"].is_object());

    let actions = data["next_actions"]
        .as_array()
        .expect("next_actions is an array");
    assert!(!actions.is_empty());
    assert!(
        actions
            .iter()
            .any(|action| action["tool"] == "provider_status"),
        "the failure publishes a recovery action: {actions:?}"
    );
    for action in actions {
        assert!(action["tool"].is_string());
        assert!(action["reason_code"].is_string());
        assert!(action["priority"].is_number());
    }
}
