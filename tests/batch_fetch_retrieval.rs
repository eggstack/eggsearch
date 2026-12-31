#![cfg(feature = "mock")]

//! Network-free batch evidence retrieval contract tests.

use std::sync::Arc;
use std::time::Duration;

use eggsearch::mcp::EggsearchServer;

use eggsearch::core::batch_fetch::BatchFetchItem;
use eggsearch::core::config::AppConfig;
use eggsearch::core::fetch::ExtractMode;
use eggsearch::mcp::state::ServerState;
use eggsearch::mcp::tools::{
    run_batch_fetch, run_repo_fetch, run_web_fetch, BatchFetchArgs, RepoFetchArgs, WebFetchArgs,
};
use eggsearch::meta::mock::{mock_engines, MockEngine};
use eggsearch::meta::MetadataSearchAdapter;

fn localhost_state() -> Arc<ServerState> {
    let defaults = AppConfig::default();
    localhost_state_with_brief_limits(
        defaults.mcp.brief_max_chars,
        defaults.fetch.batch_concurrency,
    )
}

fn localhost_state_with_brief_limits(
    brief_max_chars: usize,
    batch_concurrency: usize,
) -> Arc<ServerState> {
    let engines = vec![MockEngine::success("mock_a", vec![])];
    let adapter =
        MetadataSearchAdapter::from_engines(mock_engines(engines), Duration::from_secs(5));
    let mut cfg = AppConfig::default();
    cfg.search.providers.insert("mock_a".to_string(), true);
    cfg.fetch.allow_localhost = true;
    cfg.fetch.allow_private_network = true;
    cfg.fetch.batch_concurrency = batch_concurrency;
    cfg.mcp.brief_max_chars = brief_max_chars;
    Arc::new(ServerState::with_adapter(cfg, Arc::new(adapter)))
}

fn web_item(url: String) -> BatchFetchItem {
    BatchFetchItem::Web {
        url,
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
    }
}

fn focused_web_item(url: String, focus: &str) -> BatchFetchItem {
    BatchFetchItem::Web {
        url,
        extract_mode: None,
        include_links: None,
        include_selectors: None,
        exclude_selectors: None,
        attributes: None,
        max_chars: None,
        cache_policy: None,
        max_cache_age_seconds: None,
        focus: Some(focus.to_string()),
        focus_max_chunks: Some(2),
        focus_max_chars: Some(500),
        pdf: None,
        render: None,
        browser_profile: None,
        snapshot: None,
        include_screenshot: None,
    }
}

fn article_body() -> Vec<u8> {
    b"<!DOCTYPE html><html><head><title>Tokio Guide</title></head><body>\
      <h1>Tokio Runtime</h1>\
      <p>The tokio runtime drives async tasks to completion with a work stealing scheduler.</p>\
      <h2>Configuration</h2>\
      <p>Configure worker threads with Builder and enable all features for full runtime support.</p>\
      <h2>Cooking Recipes</h2>\
      <p>Unrelated dinner recipes follow in this final section about pasta.</p>\
      </body></html>"
        .to_vec()
}

fn batch_args(items: Vec<BatchFetchItem>) -> BatchFetchArgs {
    BatchFetchArgs {
        offset: None,
        limit: None,
        items,
        max_items: None,
        max_chars_per_item: None,
        max_total_chars: None,
        timeout_ms: None,
        continue_on_error: None,
        response_detail: None,
    }
}

fn workspace_state(root: &std::path::Path) -> Arc<ServerState> {
    let mut cfg = AppConfig::default();
    cfg.fetch.allow_localhost = true;
    cfg.fetch.allow_private_network = true;
    cfg.local.enabled = true;
    cfg.local.roots = vec![root.to_path_buf()];
    let backend = eggsearch::meta::local_backend::LocalWorkspaceBackend::new(cfg.local.clone())
        .expect("backend");
    backend.get_or_build_inventory();
    let mut state = ServerState::build(cfg).expect("state builds");
    state.local_backend = Some(Arc::new(backend));
    Arc::new(state)
}

fn workspace_root_name(root: &std::path::Path) -> String {
    root.file_name().unwrap().to_str().unwrap().to_string()
}

fn workspace_repo_item(owner: &str, path: &str, max_chars: Option<usize>) -> BatchFetchItem {
    serde_json::from_value(serde_json::json!({
        "type": "repo",
        "host": "workspace",
        "owner": owner,
        "repo": path,
        "path": path,
        "max_chars": max_chars
    }))
    .expect("workspace repo item")
}

fn visible_string_chars(value: Option<&serde_json::Value>) -> usize {
    value
        .and_then(serde_json::Value::as_str)
        .map_or(0, |text| text.chars().count())
}

fn expected_batch_returned_chars(payload: &serde_json::Value, repo: bool) -> usize {
    let mut chars = ["text", "title", "description"]
        .iter()
        .map(|key| visible_string_chars(payload.get(key)))
        .sum::<usize>();
    chars += payload
        .get("links")
        .and_then(serde_json::Value::as_array)
        .map_or(0, |links| {
            links
                .iter()
                .map(|link| {
                    visible_string_chars(link.get("url")) + visible_string_chars(link.get("text"))
                })
                .sum()
        });
    if repo {
        chars += payload
            .get("locator")
            .and_then(serde_json::Value::as_object)
            .map_or(0, |locator| {
                locator
                    .values()
                    .map(|value| visible_string_chars(Some(value)))
                    .sum()
            });
        chars += [
            "browser_url",
            "raw_url",
            "permalink_url",
            "raw_permalink_url",
            "fetched_url",
        ]
        .iter()
        .map(|key| visible_string_chars(payload.get(key)))
        .sum::<usize>();
    }
    chars
}

#[tokio::test]
async fn mixed_focused_unfocused_batch_items() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    server.mock(|when, then| {
        when.method(GET).path("/a");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(article_body());
    });
    server.mock(|when, then| {
        when.method(GET).path("/b");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(article_body());
    });
    let state = localhost_state();
    let v = run_batch_fetch(
        state,
        batch_args(vec![
            focused_web_item(server.url("/a"), "tokio runtime scheduler"),
            web_item(server.url("/b")),
        ]),
    )
    .await
    .expect("batch works");
    assert_eq!(v["fetched"], 2);
    let focused = &v["results"][0]["response"]["focus"];
    assert!(focused.is_object(), "focused item must carry focus");
    let chunks = focused["chunks"].as_array().expect("chunks");
    assert!(!chunks.is_empty());
    assert!(chunks.len() <= 2);
    let unfocused = &v["results"][1]["response"]["focus"];
    assert!(
        unfocused.is_null(),
        "unfocused item must have null focus, got {unfocused}"
    );
    let telemetry = &v["telemetry"];
    assert_eq!(telemetry["focused_items"], 1);
    assert!(telemetry["focused_chunks_selected"].as_u64().unwrap_or(0) > 0);
}

#[tokio::test]
async fn batch_marks_challenge_pages_per_item() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    server.mock(|when, then| {
        when.method(GET).path("/wall");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(
                r#"<html><head><script id="anubis_challenge">{}</script></head><body><div id="app"></div></body></html>"#,
            );
    });
    server.mock(|when, then| {
        when.method(GET).path("/ok");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(article_body());
    });
    let state = localhost_state();
    let v = run_batch_fetch(
        state,
        batch_args(vec![
            web_item(server.url("/wall")),
            web_item(server.url("/ok")),
        ]),
    )
    .await
    .expect("batch works");

    let wall = &v["results"][0]["response"];
    assert_eq!(wall["manual_interaction_required"], true);
    let warnings = wall["structured_warnings"]
        .as_array()
        .expect("structured warnings");
    let challenge = warnings
        .iter()
        .find(|warning| warning["code"] == "fetch_challenge_page")
        .expect("challenge warning present");
    assert!(
        challenge["message"]
            .as_str()
            .unwrap_or_default()
            .contains("anubis"),
        "got: {}",
        challenge["message"]
    );
    assert_eq!(
        v["results"][1]["response"]["manual_interaction_required"],
        false
    );
}

const ANUBIS_PASS_COOKIE: &str = "pass-cookie-123";

fn anubis_fast_challenge_page() -> String {
    let payload = serde_json::json!({
        "rules": {"algorithm": "fast", "difficulty": 2},
        "challenge": {
            "issuedAt": "2026-11-11T00:00:00Z",
            "metadata": {"User-Agent": "eggsearch"},
            "id": "01a1cc17-0000-7000-8000-000000000000",
            "method": "fast",
            "randomData": "abc123def456",
            "redir": "/",
            "policyRuleHash": "00",
            "difficulty": 2,
            "spent": false
        }
    });
    format!(
        r#"<html><head><script id="anubis_challenge" type="application/json">{payload}</script></head><body><div id="app"></div></body></html>"#
    )
}

fn localhost_state_with_challenge() -> Arc<ServerState> {
    let engines = vec![MockEngine::success("mock_a", vec![])];
    let adapter =
        MetadataSearchAdapter::from_engines(mock_engines(engines), Duration::from_secs(5));
    let mut cfg = AppConfig::default();
    cfg.search.providers.insert("mock_a".to_string(), true);
    cfg.fetch.allow_localhost = true;
    cfg.fetch.allow_private_network = true;
    cfg.search.challenge.enabled = true;
    Arc::new(ServerState::with_adapter(cfg, Arc::new(adapter)))
}

#[tokio::test]
async fn batch_inherits_the_fetch_side_anubis_solve() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    let replay = server.mock(|when, then| {
        when.method(GET)
            .path("/")
            .header("cookie", format!("spchal-auth={ANUBIS_PASS_COOKIE}"));
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(article_body());
    });
    let wall = server.mock(|when, then| {
        when.method(GET).path("/");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .header("set-cookie", "sp_pow=pow-1; Path=/")
            .body(anubis_fast_challenge_page());
    });
    let pass = server.mock(|when, then| {
        when.method(GET)
            .path("/.within.website/x/cmd/anubis/api/pass-challenge");
        then.status(200)
            .header(
                "set-cookie",
                format!("spchal-auth={ANUBIS_PASS_COOKIE}; Path=/; HttpOnly"),
            )
            .body("");
    });

    let state = localhost_state_with_challenge();
    let v = run_batch_fetch(state, batch_args(vec![web_item(server.url("/"))]))
        .await
        .expect("batch works");

    assert_eq!(wall.calls(), 1, "the wall is fetched once");
    assert_eq!(
        pass.calls(),
        1,
        "the batch path must attempt the published challenge"
    );
    assert_eq!(
        replay.calls(),
        1,
        "the batch path must replay with the issued cookie"
    );

    let item = &v["results"][0]["response"];
    assert_eq!(item["manual_interaction_required"], false);
    let warnings = item["structured_warnings"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(
        !warnings
            .iter()
            .any(|warning| warning["code"] == "fetch_challenge_page"),
        "a solved wall must not keep the challenge warning: {warnings:?}"
    );
    let title = item["title"].as_str().unwrap_or_default();
    assert!(
        title.contains("Tokio Guide"),
        "the batch path must return the replayed document: {title}"
    );
}

#[tokio::test]
async fn batch_focus_validation_aligned_to_web_fetch() {
    let state = localhost_state();
    let bad_empty = BatchFetchItem::Web {
        url: "https://example.com".to_string(),
        extract_mode: None,
        include_links: None,
        include_selectors: None,
        exclude_selectors: None,
        attributes: None,
        max_chars: None,
        cache_policy: None,
        max_cache_age_seconds: None,
        focus: Some("   ".to_string()),
        focus_max_chunks: None,
        focus_max_chars: None,
        pdf: None,
        render: None,
        browser_profile: None,
        snapshot: None,
        include_screenshot: None,
    };
    let err = run_batch_fetch(state.clone(), batch_args(vec![bad_empty]))
        .await
        .expect_err("empty focus must fail");
    assert!(err.to_string().contains("focus must not be empty"));

    let bad_chunks = BatchFetchItem::Web {
        url: "https://example.com".to_string(),
        extract_mode: None,
        include_links: None,
        include_selectors: None,
        exclude_selectors: None,
        attributes: None,
        max_chars: None,
        cache_policy: None,
        max_cache_age_seconds: None,
        focus: Some("tokio".to_string()),
        focus_max_chunks: Some(99),
        focus_max_chars: None,
        pdf: None,
        render: None,
        browser_profile: None,
        snapshot: None,
        include_screenshot: None,
    };
    let err = run_batch_fetch(state.clone(), batch_args(vec![bad_chunks]))
        .await
        .expect_err("oversized chunks must fail");
    assert!(err.to_string().contains("focus_max_chunks"));

    let bad_chars = BatchFetchItem::Web {
        url: "https://example.com".to_string(),
        extract_mode: None,
        include_links: None,
        include_selectors: None,
        exclude_selectors: None,
        attributes: None,
        max_chars: None,
        cache_policy: None,
        max_cache_age_seconds: None,
        focus: Some("tokio".to_string()),
        focus_max_chunks: None,
        focus_max_chars: Some(0),
        pdf: None,
        render: None,
        browser_profile: None,
        snapshot: None,
        include_screenshot: None,
    };
    let err = run_batch_fetch(state, batch_args(vec![bad_chars]))
        .await
        .expect_err("zero focus chars must fail");
    assert!(err.to_string().contains("focus_max_chars"));
}

#[tokio::test]
async fn batch_prevalidates_target_options_before_fetching_any_item() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/must-not-fetch");
        then.status(200)
            .header("content-type", "text/plain")
            .body("should not be fetched");
    });
    let state = localhost_state();
    let mut invalid_render = web_item(server.url("/must-not-fetch"));
    if let BatchFetchItem::Web {
        include_selectors: None,
        exclude_selectors: None,
        attributes: None,
        ref mut render,
        ..
    } = invalid_render
    {
        *render = Some("invalid".to_string());
    }
    let error = run_batch_fetch(
        state.clone(),
        batch_args(vec![
            web_item(server.url("/must-not-fetch")),
            invalid_render,
        ]),
    )
    .await
    .expect_err("invalid render must fail batch prevalidation");
    assert!(error.to_string().contains("render policy"));
    assert_eq!(mock.calls(), 0);

    let invalid_repo = BatchFetchItem::Repo {
        host: Some("github".to_string()),
        target: eggsearch::core::repo_fetch::RepoTarget {
            owner: "owner".to_string(),
            repo: "repo".to_string(),
            path: "src/lib.rs".to_string(),
            symbol: Some("Thing".to_string()),
            symbol_kind: Some("constructor".to_string()),
            ..Default::default()
        },
        focus: None,
        focus_max_chunks: None,
        focus_max_chars: None,
    };
    let error = run_batch_fetch(
        state,
        batch_args(vec![web_item(server.url("/must-not-fetch")), invalid_repo]),
    )
    .await
    .expect_err("invalid repo selector must fail batch prevalidation");
    assert!(error.to_string().contains("symbol_kind"));
    assert_eq!(mock.calls(), 0);
}

#[tokio::test]
async fn batch_validation_error_uses_request_item_index_with_offset() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/offset-validation");
        then.status(200)
            .header("content-type", "text/plain")
            .body("must not be fetched");
    });
    let mut invalid = web_item(server.url("/offset-validation"));
    if let BatchFetchItem::Web {
        include_selectors: None,
        exclude_selectors: None,
        attributes: None,
        ref mut render,
        ..
    } = invalid
    {
        *render = Some("invalid".to_string());
    }
    let mut args = batch_args(vec![web_item(server.url("/offset-validation")), invalid]);
    args.offset = Some(1);
    let error = run_batch_fetch(localhost_state(), args)
        .await
        .expect_err("invalid render must fail batch prevalidation");
    let message = error.to_string();
    assert!(
        message.contains("item 1"),
        "validation message must use the request-global item index: {message}"
    );
    assert!(
        !message.contains("item 0"),
        "validation message must not use a window-local item index: {message}"
    );
    assert_eq!(mock.calls(), 0);
}

#[tokio::test]
async fn batch_prevalidates_selectors_and_cache_only_render_before_io() {
    use httpmock::prelude::*;

    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/selector-preflight");
        then.status(200).body("must not be fetched");
    });
    let state = localhost_state();
    let mut invalid = web_item(server.url("/selector-preflight"));
    if let BatchFetchItem::Web {
        include_selectors, ..
    } = &mut invalid
    {
        *include_selectors = Some(vec!["[".to_string()]);
    }
    let error = run_batch_fetch(state.clone(), batch_args(vec![invalid]))
        .await
        .expect_err("invalid selector must fail batch preflight");
    assert_eq!(error.error_payload()["data"]["code"], "invalid_selector");
    assert_eq!(error.error_payload()["data"]["item_index"], 0);

    let mut conflict = web_item(server.url("/selector-preflight"));
    if let BatchFetchItem::Web {
        include_selectors: None,
        exclude_selectors: None,
        attributes: None,
        cache_policy,
        render,
        ..
    } = &mut conflict
    {
        *cache_policy = Some(eggsearch::core::fetch::FetchCachePolicy::CacheOnly);
        *render = Some("browser".to_string());
    }
    let error = run_batch_fetch(state, batch_args(vec![conflict]))
        .await
        .expect_err("cache-only browser request must fail batch preflight");
    assert_eq!(
        error.error_payload()["data"]["code"],
        "cache_only_render_conflict"
    );
    mock.assert_calls(0);
}

#[tokio::test]
async fn batch_focus_rejected_for_metadata_only() {
    let state = localhost_state();
    let item = BatchFetchItem::Web {
        url: "https://example.com".to_string(),
        extract_mode: Some(ExtractMode::MetadataOnly),
        include_links: None,
        include_selectors: None,
        exclude_selectors: None,
        attributes: None,
        max_chars: None,
        cache_policy: None,
        max_cache_age_seconds: None,
        focus: Some("tokio".to_string()),
        focus_max_chunks: None,
        focus_max_chars: None,
        pdf: None,
        render: None,
        browser_profile: None,
        snapshot: None,
        include_screenshot: None,
    };
    let err = run_batch_fetch(state, batch_args(vec![item]))
        .await
        .expect_err("metadata-only focus must fail");
    assert!(err.to_string().contains("metadata_only"));
}

#[tokio::test]
async fn batch_budget_shortens_multibyte_text_before_envelope_degradation() {
    use httpmock::prelude::*;

    let server = MockServer::start();
    server.mock(|when, then| {
        when.method(GET).path("/unicode");
        then.status(200)
            .header("content-type", "text/plain; charset=utf-8")
            .body("雪".repeat(10_000));
    });
    let mut args = batch_args(vec![web_item(server.url("/unicode"))]);
    args.max_total_chars = Some(5_000);
    args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic);

    let value = run_batch_fetch(localhost_state(), args)
        .await
        .expect("budgeted batch fetch");
    let result = &value["results"][0];
    let text = result["response"]["text"]
        .as_str()
        .expect("shortened text remains present");
    assert_eq!(result["ok"], true);
    assert!(!text.is_empty(), "a successful item must retain content");
    assert!(text.chars().count() < 10_000, "text must be shortened");
    let (frame, body) = text.split_once('\n').expect("trust frame header");
    assert!(frame.starts_with("<<<EXTERNAL_UNTRUSTED field=text id="));
    let body = body
        .strip_suffix("\n<<<END>>>")
        .expect("trust frame suffix");
    assert!(
        !body.is_empty(),
        "a successful item must retain body content"
    );
    assert!(body.chars().all(|character| character == '雪'));
    assert_eq!(body.len(), body.chars().count() * "雪".len());
    assert!(result["truncated"].as_bool().unwrap_or(false));
    assert!(result["degraded_fields"]
        .as_array()
        .is_some_and(|fields| fields
            .iter()
            .any(|field| field == "content_truncated_to_budget")));
    assert!(result["payload_chars"].as_u64().unwrap_or(u64::MAX) <= 5_000);
}

#[cfg(feature = "documents")]
#[tokio::test]
async fn batch_budget_shortens_container_parts_without_dropping_them() {
    use httpmock::prelude::*;

    let server = MockServer::start();
    let mut csv = String::from("name,note");
    for row in 0..300usize {
        csv.push_str(&format!("\nrow{row},{}", "雪".repeat(96)));
    }
    server.mock(|when, then| {
        when.method(GET).path("/container.csv");
        then.status(200)
            .header("content-type", "text/csv; charset=utf-8")
            .body(csv.as_str());
    });
    let url = server.url("/container.csv");
    let mut full_args = batch_args(vec![web_item(url.clone())]);
    full_args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic);
    let full = run_batch_fetch(localhost_state(), full_args)
        .await
        .expect("full container batch");
    let full_parts = full["results"][0]["response"]["document"]["parts"]
        .as_array()
        .expect("container parts");

    let mut args = batch_args(vec![web_item(url)]);
    args.max_total_chars = Some(5_000);
    args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic);
    let value = run_batch_fetch(localhost_state(), args)
        .await
        .expect("budgeted container batch");
    let result = &value["results"][0];
    assert_eq!(result["ok"], true);
    let parts = result["response"]["document"]["parts"]
        .as_array()
        .expect("container parts remain present");
    assert_eq!(parts.len(), full_parts.len());
    let mut shortened = false;
    for (part, original_part) in parts.iter().zip(full_parts) {
        let text = part["text"].as_str().expect("part text");
        let original_text = original_part["text"].as_str().expect("original part text");
        fn body(text: &str) -> &str {
            if text.starts_with("<<<EXTERNAL_UNTRUSTED") {
                text.split_once('\n')
                    .and_then(|(_, body)| body.strip_suffix("\n<<<END>>>"))
                    .unwrap_or(text)
            } else {
                text
            }
        }
        let visible_text = body(text);
        let original_visible_text = body(original_text);
        assert!(!visible_text.is_empty(), "each part retains content");
        assert!(original_visible_text.starts_with(visible_text));
        assert_eq!(part["chars"].as_u64(), Some(text.chars().count() as u64));
        if visible_text.chars().count() < original_visible_text.chars().count() {
            shortened = true;
            assert_eq!(part["truncated"], true);
        }
    }
    assert!(shortened, "at least one container part is shortened");
    assert!(result["degraded_fields"]
        .as_array()
        .is_some_and(|fields| fields
            .iter()
            .any(|field| field == "content_truncated_to_budget")));
    assert!(result["payload_chars"].as_u64().unwrap_or(u64::MAX) <= 5_000);
}

#[tokio::test]
async fn batch_budget_preflight_lower_bound_fails_before_fetch() {
    use httpmock::prelude::*;

    let server = MockServer::start();
    let fetch = server.mock(|when, then| {
        when.method(GET).path("/page");
        then.status(200)
            .header("content-type", "text/plain")
            .body("must not be fetched");
    });
    let mut args = batch_args(vec![web_item(server.url("/page"))]);
    args.max_total_chars = Some(1);

    let error = run_batch_fetch(localhost_state(), args)
        .await
        .expect_err("a budget below the pre-flight lower bound is invalid");
    let payload = error.error_payload();
    assert_eq!(payload["code"], "invalid_semantic_value");
    assert_eq!(payload["field"], "max_total_chars");
    assert!(payload["message"].as_str().unwrap().contains("'1'"));
    let accepted = payload["accepted"][0]
        .as_str()
        .expect("pre-flight lower bound in accepted values");
    assert!(accepted.starts_with("pre-flight lower bound: "));
    assert!(accepted.contains("actual item minimum may be higher"));
    assert_eq!(fetch.calls(), 0, "the lower-bound check precedes dispatch");
}

#[tokio::test]
async fn batch_budget_measured_minimum_renders_content() {
    use httpmock::prelude::*;

    let server = MockServer::start();
    let links = (0..12)
        .map(|index| format!("<a href='/linked/{index}'>Linked destination {index}</a>"))
        .collect::<String>();
    let html = format!(
        "<!doctype html><html><head><title>Budget minimum</title></head><body><h1>Budget minimum</h1><p>{}</p>{links}</body></html>",
        "Page details. ".repeat(200)
    );
    let fetch = server.mock(|when, then| {
        when.method(GET).path("/page");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(html.clone());
    });
    let make_args = |budget| {
        let mut item = web_item(server.url("/page"));
        if let BatchFetchItem::Web { include_links, .. } = &mut item {
            *include_links = Some(true);
        }
        let mut args = batch_args(vec![item]);
        args.max_chars_per_item = Some(800);
        args.max_total_chars = Some(budget);
        args
    };

    let floor_error = run_batch_fetch(localhost_state(), make_args(1))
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
    assert_eq!(fetch.calls(), 0, "the floor probe must not fetch");

    let probe_budget = lower_bound + 1;
    let measured_error = run_batch_fetch(localhost_state(), make_args(probe_budget))
        .await
        .expect_err("the post-dispatch budget is below the measured minimum");
    let measured_payload = measured_error.error_payload();
    assert_eq!(measured_payload["code"], "invalid_semantic_value");
    assert_eq!(measured_payload["field"], "max_total_chars");
    let measured_message = measured_payload["message"]
        .as_str()
        .expect("post-dispatch error message");
    assert!(measured_message.contains(&format!("'{probe_budget}'")));
    let accepted = measured_payload["accepted"][0]
        .as_str()
        .expect("measured rendering minimum");
    let minimum = accepted
        .strip_prefix("at least ")
        .and_then(|value| value.strip_suffix(" Unicode scalar characters"))
        .and_then(|value| value.parse::<usize>().ok())
        .expect("numeric measured minimum");
    assert!(minimum > probe_budget);
    assert!(
        minimum >= lower_bound,
        "lower bound {lower_bound} exceeds minimum {minimum}"
    );
    assert!(measured_message.contains(&minimum.to_string()));
    assert_eq!(fetch.calls(), 1, "the measured error follows one fetch");

    let exact = run_batch_fetch(localhost_state(), make_args(minimum))
        .await
        .expect("the reported minimum renders");
    let first = &exact["results"][0];
    assert_eq!(first["ok"], true);
    let text = first["response"]["text"].as_str().expect("returned text");
    let body = text
        .split_once(">>>\n")
        .and_then(|(_, body)| body.strip_suffix("\n<<<END>>>"))
        .unwrap_or(text);
    assert!(
        body.chars().count() > 0,
        "minimum {minimum} returns content"
    );

    let below = run_batch_fetch(localhost_state(), make_args(minimum - 1))
        .await
        .expect_err("one below the measured minimum is rejected");
    let below_payload = below.error_payload();
    assert_eq!(below_payload["code"], "invalid_semantic_value");
    assert_eq!(below_payload["field"], "max_total_chars");
    let below_message = below_payload["message"].as_str().expect("error message");
    assert!(below_message.contains(&format!("'{}'", minimum - 1)));
    let below_accepted = below_payload["accepted"][0]
        .as_str()
        .expect("repair minimum");
    assert_eq!(below_accepted, accepted);
    assert_eq!(
        fetch.calls(),
        3,
        "both exact and below-minimum probes fetch"
    );
}

#[tokio::test]
async fn batch_aggregate_truncation_is_explicit() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    let later = server.mock(|when, then| {
        when.method(GET).path("/p1");
        then.status(200)
            .header("content-type", "text/plain")
            .body("x".repeat(5000));
    });
    server.mock(|when, then| {
        when.method(GET).path("/p0");
        then.status(200)
            .header("content-type", "text/plain")
            .body("x".repeat(5000));
    });
    let items: Vec<BatchFetchItem> = (0..2)
        .map(|i| web_item(server.url(format!("/p{i}"))))
        .collect();
    let v = run_batch_fetch(
        localhost_state(),
        BatchFetchArgs {
            offset: None,
            limit: None,
            items,
            max_items: None,
            max_chars_per_item: Some(4_000),
            max_total_chars: Some(3_000),
            timeout_ms: None,
            continue_on_error: Some(false),
            response_detail: None,
        },
    )
    .await
    .expect("batch works");
    let results = v["results"].as_array().expect("results");
    let first = &results[0];
    let second = &results[1];
    assert_eq!(first["ok"], true);
    assert!(!first["response"]["text"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    assert!(first["payload_chars"].as_u64().unwrap_or(u64::MAX) <= 3_000);
    assert_eq!(second["ok"], false);
    assert_eq!(second["response"], serde_json::Value::Null);
    assert_eq!(second["chars_returned"], 0);
    assert_eq!(second["error"], "total character budget exhausted");
    assert_eq!(later.calls(), 0, "later item stays un-dispatched");
    assert_eq!(
        v["total_payload_chars"].as_u64(),
        Some(first["payload_chars"].as_u64().unwrap_or_default())
    );
    assert_eq!(
        v["total_chars_returned"].as_u64(),
        Some(first["chars_returned"].as_u64().unwrap_or_default())
    );
    assert_eq!(v["telemetry"]["aggregate_budget_exhausted"], true);
    assert!(v["warnings"]
        .as_array()
        .is_some_and(|warnings| warnings.iter().any(|warning| warning
            .as_str()
            .unwrap_or_default()
            .contains("batch_total_budget_exhausted"))));
}

#[tokio::test]
async fn batch_repo_large_workspace_file_is_clipped_to_default_total_budget() {
    let dir = tempfile::tempdir().expect("workspace root");
    let root_name = workspace_root_name(dir.path());
    let content = "pub fn routine() { let value = 1; }\n".repeat(3000);
    std::fs::write(dir.path().join("large.rs"), content).expect("write large workspace file");
    let item = workspace_repo_item(&root_name, "large.rs", Some(50_000));
    let mut args = batch_args(vec![item]);
    args.max_chars_per_item = Some(50_000);
    let batch = run_batch_fetch(workspace_state(dir.path()), args)
        .await
        .expect("large workspace batch");
    let result = &batch["results"][0];
    assert_eq!(result["ok"], true);
    assert_eq!(result["truncated"], true);
    assert!(!result["response"]["text"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    assert!(batch["total_chars_returned"].as_u64().unwrap() <= 50_000);
    let budget_warning = batch["structured_warnings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|warning| warning["code"] == "fetch_content_truncated")
        .expect("aggregate budget warning");
    assert!(budget_warning["message"]
        .as_str()
        .unwrap()
        .contains("large.rs"));
}

#[tokio::test]
async fn batch_repo_budget_shortens_text_and_preserves_content() {
    let dir = tempfile::tempdir().expect("workspace root");
    let root_name = workspace_root_name(dir.path());
    let content = "pub fn ready() { let value = 1; }".repeat(2_000);
    std::fs::write(dir.path().join("small.rs"), &content).expect("write");
    let mut args = batch_args(vec![workspace_repo_item(&root_name, "small.rs", None)]);
    args.max_chars_per_item = Some(50_000);
    args.max_total_chars = Some(3_000);
    args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic);
    let batch = run_batch_fetch(workspace_state(dir.path()), args)
        .await
        .expect("budgeted repo batch");
    let result = &batch["results"][0];
    assert_eq!(result["ok"], true);
    let text = result["response"]["text"]
        .as_str()
        .expect("shortened repo text remains present");
    assert!(!text.is_empty());
    assert!(content.starts_with(text));
    assert!(text.chars().count() < content.chars().count());
    assert!(result["response"]["lines"].as_array().is_some());
    assert!(result["degraded_fields"]
        .as_array()
        .is_some_and(|fields| fields
            .iter()
            .any(|field| field == "content_truncated_to_budget")));
    assert!(result["payload_chars"].as_u64().unwrap_or(u64::MAX) <= 3_000);
}

#[tokio::test]
async fn batch_repo_item_respects_request_max_chars_per_item() {
    let dir = tempfile::tempdir().expect("workspace root");
    let root_name = workspace_root_name(dir.path());
    let content = "pub fn routine() { let value = 1; }\n".repeat(200);
    std::fs::write(dir.path().join("bounded.rs"), &content).expect("write bounded file");

    for detail in [
        eggsearch::mcp::projection::ResponseDetail::Diagnostic,
        eggsearch::mcp::projection::ResponseDetail::Compact,
    ] {
        let item = workspace_repo_item(&root_name, "bounded.rs", None);
        let mut args = batch_args(vec![item]);
        args.max_chars_per_item = Some(183);
        args.response_detail = Some(detail);
        let batch = run_batch_fetch(workspace_state(dir.path()), args)
            .await
            .expect("bounded repo batch");
        let result = &batch["results"][0];
        assert_eq!(result["ok"], true);
        assert_eq!(result["truncated"], true, "detail {detail:?}: {batch}");
        let text = result["response"]["text"].as_str().expect("repo text");
        assert!(
            text.chars().count() <= 183,
            "detail {detail:?} returned {} chars: {batch}",
            text.chars().count()
        );
        assert!(
            result["response"]["warnings"]
                .as_array()
                .is_some_and(|warnings| warnings.iter().any(|warning| warning
                    .as_str()
                    .unwrap_or_default()
                    .contains("workspace_fetch_truncated_by_max_chars"))),
            "detail {detail:?} must report the truncation warning: {batch}"
        );
    }

    let item = workspace_repo_item(&root_name, "bounded.rs", Some(60));
    let mut args = batch_args(vec![item]);
    args.max_chars_per_item = Some(183);
    args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic);
    let batch = run_batch_fetch(workspace_state(dir.path()), args)
        .await
        .expect("narrow repo batch");
    let text = batch["results"][0]["response"]["text"]
        .as_str()
        .expect("repo text");
    assert!(text.chars().count() <= 60);
}

#[tokio::test]
async fn batch_focus_utf8_boundaries() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    let body = "<html><head><title>T</title></head><body><p>".to_string()
        + &"héllo wörld tokio runtime 🦀 ".repeat(50)
        + "</p></body></html>";
    server.mock(|when, then| {
        when.method(GET).path("/utf8");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(body.clone());
    });
    let state = localhost_state();
    let mut item = focused_web_item(server.url("/utf8"), "tokio runtime");
    if let BatchFetchItem::Web {
        include_selectors: None,
        exclude_selectors: None,
        attributes: None,
        ref mut focus_max_chars,
        ..
    } = item
    {
        *focus_max_chars = Some(10);
    }
    let v = run_batch_fetch(state, batch_args(vec![item]))
        .await
        .expect("batch works");
    let focus = &v["results"][0]["response"]["focus"];
    let chunks = focus["chunks"].as_array().expect("chunks");
    for c in chunks {
        let text = c["text"].as_str().unwrap_or("");
        assert!(text.chars().count() <= 10 || chunks.len() == 1);
        assert!(text.is_char_boundary(0) && text.is_char_boundary(text.len()));
    }
    let total = focus["total_chars"].as_u64().unwrap_or(0);
    let summed: u64 = chunks
        .iter()
        .map(|c| c["text"].as_str().unwrap_or("").chars().count() as u64)
        .sum();
    assert_eq!(total, summed);
}

#[tokio::test]
async fn batch_focus_with_cache_hit() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/c");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .header("cache-control", "max-age=300")
            .body(article_body());
    });
    let state = localhost_state();
    let run = |focus: Option<String>| {
        let state = state.clone();
        let url = server.url("/c");
        async move {
            run_batch_fetch(
                state,
                batch_args(vec![BatchFetchItem::Web {
                    url,
                    extract_mode: None,
                    include_links: None,
                    include_selectors: None,
                    exclude_selectors: None,
                    attributes: None,
                    max_chars: None,
                    cache_policy: None,
                    max_cache_age_seconds: None,
                    focus,
                    focus_max_chunks: Some(2),
                    focus_max_chars: Some(500),
                    pdf: None,
                    render: None,
                    browser_profile: None,
                    snapshot: None,
                    include_screenshot: None,
                }]),
            )
            .await
        }
    };
    let v = run(None).await.expect("prime works");
    assert_eq!(v["results"][0]["response"]["cache_status"], "miss");
    let v = run(Some("tokio runtime".to_string()))
        .await
        .expect("focused hit works");
    assert_eq!(v["results"][0]["response"]["cache_status"], "hit");
    assert!(v["results"][0]["response"]["focus"].is_object());
    assert_eq!(mock.calls(), 1, "focus must not cause extra fetch");
    assert_eq!(v["telemetry"]["cache_hits"], 1);
    assert_eq!(v["telemetry"]["focused_items"], 1);
}

#[tokio::test]
async fn batch_failure_isolation() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    server.mock(|when, then| {
        when.method(GET).path("/ok");
        then.status(200)
            .header("content-type", "text/plain")
            .body("ok content here");
    });
    server.mock(|when, then| {
        when.method(GET).path("/fail");
        then.status(500).body("boom");
    });
    let state = localhost_state();
    let v = run_batch_fetch(
        state,
        batch_args(vec![
            web_item(server.url("/ok")),
            web_item(server.url("/fail")),
            focused_web_item(server.url("/ok"), "ok content"),
        ]),
    )
    .await
    .expect("batch works");
    assert_eq!(v["fetched"], 2);
    assert_eq!(v["failed"], 1);
    assert_eq!(v["results"][0]["ok"], true);
    assert_eq!(v["results"][1]["ok"], false);
    assert_eq!(v["results"][2]["ok"], true);
    assert!(v["results"][2]["response"]["focus"].is_object());
}

#[tokio::test]
async fn batch_locator_safety_preserved() {
    let state = localhost_state();
    let traversal = BatchFetchItem::Repo {
        host: Some("github".to_string()),
        target: eggsearch::core::repo_fetch::RepoTarget {
            owner: "o".to_string(),
            repo: "r".to_string(),
            ref_name: None,
            commit_sha: None,
            path: "../evil.rs".to_string(),
            line_start: None,
            line_end: None,
            context_before: None,
            context_after: None,
            max_chars: None,
            symbol: None,
            symbol_kind: None,
            match_text: None,
            expand_to_block: None,
            max_block_lines: None,
            prefer_local: None,
        },
        focus: None,
        focus_max_chunks: None,
        focus_max_chars: None,
    };
    let err = run_batch_fetch(state.clone(), batch_args(vec![traversal]))
        .await
        .expect_err("traversal must fail");
    assert!(err.to_string().contains(".."));

    let absolute = BatchFetchItem::Repo {
        host: Some("github".to_string()),
        target: eggsearch::core::repo_fetch::RepoTarget {
            owner: "o".to_string(),
            repo: "r".to_string(),
            path: "/etc/passwd".to_string(),
            ..Default::default()
        },
        focus: None,
        focus_max_chunks: None,
        focus_max_chars: None,
    };
    let err = run_batch_fetch(state.clone(), batch_args(vec![absolute]))
        .await
        .expect_err("absolute must fail");
    assert!(err.to_string().contains("absolute"));

    let bad_host = BatchFetchItem::Repo {
        host: Some("bitbucket".to_string()),
        target: eggsearch::core::repo_fetch::RepoTarget {
            owner: "o".to_string(),
            repo: "r".to_string(),
            path: "src/lib.rs".to_string(),
            ..Default::default()
        },
        focus: None,
        focus_max_chunks: None,
        focus_max_chars: None,
    };
    let err = run_batch_fetch(state, batch_args(vec![bad_host]))
        .await
        .expect_err("bad host must fail");
    assert!(err.to_string().contains("unknown host"));
}

#[tokio::test]
async fn batch_web_and_workspace_repo_in_one_batch() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    server.mock(|when, then| {
        when.method(GET).path("/doc");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(article_body());
    });
    let dir = tempfile::tempdir().expect("tempdir");
    let root_name = workspace_root_name(dir.path());
    std::fs::write(
        dir.path().join("lib.rs"),
        "pub fn tokio_runtime() {}\n// tokio runtime scheduler drives tasks\npub fn other() {}\n",
    )
    .expect("write");
    let state = workspace_state(dir.path());

    let v = run_batch_fetch(
        state,
        batch_args(vec![
            focused_web_item(server.url("/doc"), "tokio runtime"),
            BatchFetchItem::Repo {
                host: Some("workspace".to_string()),
                target: eggsearch::core::repo_fetch::RepoTarget {
                    owner: root_name.clone(),
                    repo: "lib.rs".to_string(),
                    path: "lib.rs".to_string(),
                    ..Default::default()
                },
                focus: Some("tokio_runtime".to_string()),
                focus_max_chunks: Some(3),
                focus_max_chars: Some(1000),
            },
        ]),
    )
    .await
    .expect("mixed batch works");
    assert_eq!(v["fetched"], 2, "batch payload: {v}");
    let web_response = &v["results"][0]["response"];
    let repo_result = &v["results"][1];
    let repo_response = &repo_result["response"];
    assert!(repo_response["text"]
        .as_str()
        .unwrap()
        .contains("tokio_runtime"));
    assert_eq!(repo_response["trust"], "local_trusted");
    let expected_web_chars = expected_batch_returned_chars(web_response, false) as u64;
    assert_eq!(
        v["results"][0]["chars_returned"].as_u64(),
        Some(expected_web_chars)
    );
    let expected_repo_chars = expected_batch_returned_chars(repo_response, true) as u64;
    assert_eq!(
        repo_result["chars_returned"].as_u64(),
        Some(expected_repo_chars)
    );
    assert!(v["results"][0]["response"]["focus"].is_object());
    assert!(v["results"][1]["response"]["focus"].is_object());
    assert_eq!(v["telemetry"]["focused_items"], 2);
    assert!(
        v["telemetry"]["focused_chunks_selected"]
            .as_u64()
            .unwrap_or(0)
            > 0
    );
}

#[tokio::test]
async fn batch_web_target_options_match_web_fetch() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/parity");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(article_body());
    });
    let state = localhost_state();
    let url = server.url("/parity");
    let direct = run_web_fetch(
        state.clone(),
        WebFetchArgs {
            url: url.clone(),
            max_chars: Some(5000),
            extract_mode: Some(ExtractMode::Markdown),
            include_links: Some(true),
            include_selectors: None,
            exclude_selectors: None,
            attributes: None,
            cache_policy: Some(eggsearch::core::fetch::FetchCachePolicy::Bypass),
            focus: Some("tokio runtime scheduler".to_string()),
            focus_max_chunks: Some(2),
            focus_max_chars: Some(500),
            render: Some("http_only".to_string()),
            response_detail: Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic),
            ..Default::default()
        },
    )
    .await
    .expect("direct web fetch works");
    let batch = run_batch_fetch(
        state,
        batch_args(vec![BatchFetchItem::Web {
            url,
            extract_mode: Some(ExtractMode::Markdown),
            include_links: Some(true),
            include_selectors: None,
            exclude_selectors: None,
            attributes: None,
            max_chars: Some(5000),
            cache_policy: Some(eggsearch::core::fetch::FetchCachePolicy::Bypass),
            max_cache_age_seconds: None,
            focus: Some("tokio runtime scheduler".to_string()),
            focus_max_chunks: Some(2),
            focus_max_chars: Some(500),
            pdf: None,
            render: Some("http_only".to_string()),
            browser_profile: None,
            snapshot: None,
            include_screenshot: None,
        }]),
    )
    .await
    .expect("batch web fetch works");
    let batched = &batch["results"][0]["response"];
    for key in [
        "url",
        "final_url",
        "status",
        "fetched",
        "text",
        "document",
        "focus",
        "trust",
        "trust_markers",
        "warnings",
        "structured_warnings",
        "cache_status",
        "representation",
    ] {
        assert_eq!(direct[key], batched[key], "field {key} differs");
    }
    assert_eq!(mock.calls(), 2);
}

#[cfg(feature = "pdf")]
#[tokio::test]
async fn batch_pdf_page_options_do_not_cross_derived_cache_entries() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    let body = include_bytes!("fixtures/pdf/clean_text/single_column_notes.pdf");
    let mock = server.mock(|when, then| {
        when.method(GET).path("/pages.pdf");
        then.status(200)
            .header("content-type", "application/pdf")
            .header("cache-control", "max-age=300")
            .body(body.as_slice());
    });
    let state = localhost_state();
    let url = server.url("/pages.pdf");
    let direct_page_one = run_web_fetch(
        state.clone(),
        WebFetchArgs {
            include_selectors: None,
            exclude_selectors: None,
            attributes: None,
            url: url.clone(),
            max_chars: Some(5000),
            pdf: Some(eggsearch::core::fetch::PdfFetchOptions {
                pages: Some("1".to_string()),
                pdf_password: None,
                include_media: None,
                pdf_ocr: None,
            }),
            render: Some("http_only".to_string()),
            response_detail: Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic),
            ..Default::default()
        },
    )
    .await
    .expect("page one fetch works");
    let mut page_two_args = batch_args(vec![BatchFetchItem::Web {
        url: url.clone(),
        extract_mode: None,
        include_links: None,
        include_selectors: None,
        exclude_selectors: None,
        attributes: None,
        max_chars: Some(5000),
        cache_policy: None,
        max_cache_age_seconds: None,
        focus: None,
        focus_max_chunks: None,
        focus_max_chars: None,
        pdf: Some(eggsearch::core::fetch::PdfFetchOptions {
            pages: Some("2".to_string()),
            pdf_password: None,
            include_media: None,
            pdf_ocr: None,
        }),
        render: Some("http_only".to_string()),
        browser_profile: None,
        snapshot: None,
        include_screenshot: None,
    }]);
    page_two_args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic);
    let page_two = run_batch_fetch(state.clone(), page_two_args)
        .await
        .expect("page two batch fetch works");
    let page_one_text = direct_page_one["text"].as_str().expect("page one text");
    let page_two_response = &page_two["results"][0]["response"];
    let page_two_text = page_two_response["text"].as_str().expect("page two text");
    assert!(page_one_text.contains("Clean text sample"));
    assert_ne!(page_one_text, page_two_text);
    assert!(page_two_response["document"]["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .all(|block| block["page"] == 2));
    assert_eq!(page_two_response["cache_status"], "hit");
    assert_eq!(mock.calls(), 1, "raw PDF bytes should be reused");
}

#[cfg(feature = "pdf")]
#[tokio::test]
async fn batch_pdf_invalid_page_syntax_fails_before_any_fetch() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/invalid.pdf");
        then.status(200)
            .header("content-type", "application/pdf")
            .body(include_bytes!("fixtures/pdf/clean_text/single_column_notes.pdf").as_slice());
    });
    let mut item = web_item(server.url("/invalid.pdf"));
    if let BatchFetchItem::Web {
        include_selectors: None,
        exclude_selectors: None,
        attributes: None,
        pdf,
        ..
    } = &mut item
    {
        *pdf = Some(eggsearch::core::fetch::PdfFetchOptions {
            pages: Some("0".to_string()),
            pdf_password: None,
            include_media: None,
            pdf_ocr: None,
        });
    }
    let error = run_batch_fetch(localhost_state(), batch_args(vec![item]))
        .await
        .expect_err("invalid PDF page syntax must fail preflight");
    assert!(error.to_string().contains("item 0"));
    assert_eq!(mock.calls(), 0);
}

#[cfg(feature = "pdf")]
#[tokio::test]
async fn batch_pdf_out_of_range_is_item_local_and_preserves_mixed_order() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    server.mock(|when, then| {
        when.method(GET).path("/out-of-range.pdf");
        then.status(200)
            .header("content-type", "application/pdf")
            .body(include_bytes!("fixtures/pdf/clean_text/single_column_notes.pdf").as_slice());
    });
    server.mock(|when, then| {
        when.method(GET).path("/html");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(article_body());
    });
    let mut pdf_item = web_item(server.url("/out-of-range.pdf"));
    if let BatchFetchItem::Web {
        include_selectors: None,
        exclude_selectors: None,
        attributes: None,
        pdf,
        ..
    } = &mut pdf_item
    {
        *pdf = Some(eggsearch::core::fetch::PdfFetchOptions {
            pages: Some("99".to_string()),
            pdf_password: None,
            include_media: None,
            pdf_ocr: None,
        });
    }
    let batch = run_batch_fetch(
        localhost_state(),
        batch_args(vec![pdf_item, web_item(server.url("/html"))]),
    )
    .await
    .expect("out-of-range page selection stays item-local");
    assert_eq!(batch["results"][0]["index"], 0);
    assert_eq!(batch["results"][1]["index"], 1);
    assert_eq!(batch["results"][0]["ok"], false);
    assert!(batch["results"][0]["error"]
        .as_str()
        .unwrap()
        .contains("pdf_page_out_of_range"));
    assert_eq!(batch["results"][1]["ok"], true);
    assert!(batch["results"][1]["response"]["text"]
        .as_str()
        .unwrap()
        .contains("Tokio"));
    assert_eq!(batch["telemetry"]["items_completed"], 1);
    assert_eq!(batch["telemetry"]["items_failed"], 1);
}

#[cfg(feature = "pdf")]
#[tokio::test]
async fn batch_pdf_options_are_ignored_for_html_and_metadata_only_matches_web_fetch() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    server.mock(|when, then| {
        when.method(GET).path("/html");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(article_body());
    });
    server.mock(|when, then| {
        when.method(GET).path("/document.pdf");
        then.status(200)
            .header("content-type", "application/pdf")
            .body(include_bytes!("fixtures/pdf/clean_text/single_column_notes.pdf").as_slice());
    });
    let state = localhost_state();
    let url = server.url("/document.pdf");
    let direct = run_web_fetch(
        state.clone(),
        WebFetchArgs {
            include_selectors: None,
            exclude_selectors: None,
            attributes: None,
            url: url.clone(),
            max_chars: Some(5000),
            extract_mode: Some(ExtractMode::MetadataOnly),
            pdf: Some(eggsearch::core::fetch::PdfFetchOptions {
                pages: Some("1".to_string()),
                pdf_password: None,
                include_media: None,
                pdf_ocr: None,
            }),
            cache_policy: Some(eggsearch::core::fetch::FetchCachePolicy::Bypass),
            render: Some("http_only".to_string()),
            response_detail: Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic),
            ..Default::default()
        },
    )
    .await
    .expect("metadata-only web fetch");
    let mut html_item = web_item(server.url("/html"));
    if let BatchFetchItem::Web {
        include_selectors: None,
        exclude_selectors: None,
        attributes: None,
        pdf,
        cache_policy,
        ..
    } = &mut html_item
    {
        *pdf = Some(eggsearch::core::fetch::PdfFetchOptions {
            pages: Some("1".to_string()),
            pdf_password: None,
            include_media: None,
            pdf_ocr: None,
        });
        *cache_policy = Some(eggsearch::core::fetch::FetchCachePolicy::Bypass);
    }
    let mut metadata_item = web_item(url);
    if let BatchFetchItem::Web {
        include_selectors: None,
        exclude_selectors: None,
        attributes: None,
        extract_mode,
        pdf,
        cache_policy,
        ..
    } = &mut metadata_item
    {
        *extract_mode = Some(ExtractMode::MetadataOnly);
        *pdf = Some(eggsearch::core::fetch::PdfFetchOptions {
            pages: Some("1".to_string()),
            pdf_password: None,
            include_media: None,
            pdf_ocr: None,
        });
        *cache_policy = Some(eggsearch::core::fetch::FetchCachePolicy::Bypass);
    }
    let batch = run_batch_fetch(state, batch_args(vec![html_item, metadata_item]))
        .await
        .expect("batch web items ignore irrelevant PDF options");
    let html = &batch["results"][0]["response"];
    assert!(html["text"].as_str().unwrap().contains("Tokio"));
    let metadata_only = &batch["results"][1]["response"];
    for key in ["title", "description", "text", "document", "warnings"] {
        assert_eq!(direct[key], metadata_only[key], "field {key} differs");
    }
}

#[cfg(feature = "pdf")]
#[tokio::test]
async fn batch_workspace_pdf_matches_repo_fetch() {
    let root = tempfile::tempdir().expect("workspace root");
    let path = "paper.pdf";
    std::fs::write(
        root.path().join(path),
        include_bytes!("fixtures/pdf/clean_text/single_column_notes.pdf"),
    )
    .expect("write workspace PDF");
    let root_name = root
        .path()
        .file_name()
        .and_then(|name| name.to_str())
        .expect("root name")
        .to_string();
    let mut config = AppConfig::default();
    config.local.enabled = true;
    config.local.roots = vec![root.path().to_path_buf()];
    let state = Arc::new(ServerState::build(config).expect("server state"));
    let args = RepoFetchArgs {
        host: Some("workspace".to_string()),
        target: eggsearch::core::repo_fetch::RepoTarget {
            owner: root_name.clone(),
            repo: path.to_string(),
            path: path.to_string(),
            max_chars: Some(5000),
            ..Default::default()
        },
        timeout_ms: None,
        test_fetch_url: None,
        response_detail: None,
    };
    let direct = run_repo_fetch(state.clone(), args)
        .await
        .expect("direct workspace PDF");
    let batch = run_batch_fetch(
        state,
        batch_args(vec![BatchFetchItem::Repo {
            host: Some("workspace".to_string()),
            target: eggsearch::core::repo_fetch::RepoTarget {
                owner: root_name,
                repo: path.to_string(),
                path: path.to_string(),
                max_chars: Some(5000),
                ..Default::default()
            },
            focus: None,
            focus_max_chunks: None,
            focus_max_chars: None,
        }]),
    )
    .await
    .expect("batch workspace PDF");
    let batched = &batch["results"][0]["response"];
    for key in ["content_type", "document", "text", "trust", "warnings"] {
        assert_eq!(direct[key], batched[key], "field {key} differs");
    }
}

#[tokio::test]
async fn batch_repo_span_options_match_workspace_repo_fetch() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root_name = workspace_root_name(dir.path());
    let source = "pub struct Router {\n    pub enabled: bool,\n}\n\npub fn unrelated() {}\n";
    std::fs::write(dir.path().join("lib.rs"), source).expect("write source");
    let engines = vec![MockEngine::success("mock_a", vec![])];
    let adapter =
        MetadataSearchAdapter::from_engines(mock_engines(engines), Duration::from_secs(5));
    let mut cfg = AppConfig::default();
    cfg.search.providers.insert("mock_a".to_string(), true);
    cfg.local.enabled = true;
    cfg.local.roots = vec![dir.path().to_path_buf()];
    let backend = eggsearch::meta::local_backend::LocalWorkspaceBackend::new(cfg.local.clone())
        .expect("backend");
    let mut state = ServerState::with_adapter(cfg, Arc::new(adapter));
    state.local_backend = Some(Arc::new(backend));
    let state = Arc::new(state);
    let direct = run_repo_fetch(
        state.clone(),
        RepoFetchArgs {
            host: Some("workspace".to_string()),
            target: eggsearch::core::repo_fetch::RepoTarget {
                owner: root_name.clone(),
                path: "lib.rs".to_string(),
                max_chars: Some(3000),
                symbol: Some("Router".to_string()),
                symbol_kind: Some("struct".to_string()),
                expand_to_block: Some(true),
                max_block_lines: Some(20),
                ..Default::default()
            },
            timeout_ms: None,
            test_fetch_url: None,
            response_detail: None,
        },
    )
    .await
    .expect("direct workspace repo fetch works");
    let batch = run_batch_fetch(
        state,
        batch_args(vec![BatchFetchItem::Repo {
            host: Some("workspace".to_string()),
            target: eggsearch::core::repo_fetch::RepoTarget {
                owner: root_name,
                path: "lib.rs".to_string(),
                max_chars: Some(3000),
                symbol: Some("Router".to_string()),
                symbol_kind: Some("struct".to_string()),
                expand_to_block: Some(true),
                max_block_lines: Some(20),
                ..Default::default()
            },
            focus: None,
            focus_max_chunks: None,
            focus_max_chars: None,
        }]),
    )
    .await
    .expect("batch workspace repo fetch works");
    let batched = &batch["results"][0]["response"];
    for key in [
        "fetched",
        "document",
        "text",
        "lines",
        "selected_span",
        "code_span",
        "trust",
        "trust_markers",
        "warnings",
        "structured_warnings",
    ] {
        assert_eq!(direct[key], batched[key], "field {key} differs");
    }
    assert_eq!(batched["trust"], "local_trusted");
}

#[test]
fn suggested_fetch_to_batch_round_trip() {
    use eggsearch::core::batch_fetch::BatchFetchItem;
    use eggsearch::core::repo_fetch::RepoFetchRequest;

    let req = RepoFetchRequest {
        host: Some(eggsearch::core::code_metadata::CodeHost::Github),
        target: eggsearch::core::repo_fetch::RepoTarget {
            owner: "tokio-rs".to_string(),
            repo: "axum".to_string(),
            ref_name: Some("main".to_string()),
            path: "src/lib.rs".to_string(),
            line_start: Some(1),
            line_end: Some(10),
            symbol: Some("Router".to_string()),
            ..Default::default()
        },
        timeout_ms: None,
    };
    let item = eggsearch::core::fetch_locator::structured_repo_fetch_to_batch_item(&req);
    match &item {
        BatchFetchItem::Repo { target, .. } => {
            assert_eq!(target.owner, "tokio-rs");
            assert_eq!(target.repo, "axum");
            assert_eq!(target.path, "src/lib.rs");
        }
        other => panic!("expected repo item, got {other:?}"),
    }

    let web = eggsearch::core::fetch_locator::url_to_batch_web_item(
        "https://example.com/docs",
        Some(ExtractMode::Markdown),
    );
    match &web {
        BatchFetchItem::Web {
            include_selectors: None,
            exclude_selectors: None,
            attributes: None,
            url,
            extract_mode,
            ..
        } => {
            assert_eq!(url, "https://example.com/docs");
            assert_eq!(*extract_mode, Some(ExtractMode::Markdown));
        }
        other => panic!("expected web item, got {other:?}"),
    }

    let repo_suggested = eggsearch::core::repo_search::RepoSuggestedFetch {
        url: "https://raw.githubusercontent.com/tokio-rs/axum/main/src/lib.rs".to_string(),
        reason: "source_evidence".to_string(),
        group: eggsearch::core::repo_search::RepoResultGroupKind::SourceFiles,
        expected_kind: eggsearch::core::source_card::SourceKind::SourceFile,
        recommended_extract_mode: None,
        priority: 1,
        structured_repo_fetch: Some(req.clone()),
        stable_id: None,
        source_id: None,
        score: None,
        reason_code: None,
        rank_reasons: Vec::new(),
        information_gain: None,
        stable: None,
        preferred_tool: Some("repo_fetch".to_string()),
        recommended_focus_query: Some("Router".to_string()),
        batch_item: None,
    };
    let round = repo_suggested.to_batch_item();
    match round {
        BatchFetchItem::Repo { focus, .. } => {
            assert_eq!(focus.as_deref(), Some("Router"));
        }
        other => panic!("expected repo handoff, got {other:?}"),
    }

    let research = eggsearch::core::research::ResearchSuggestedFetch {
        url: "https://example.com/paper".to_string(),
        group: eggsearch::core::research::ResearchResultGroupKind::PrimarySources,
        expected_kind: eggsearch::core::source_card::SourceKind::OfficialDocs,
        evidence_quality: eggsearch::core::research::EvidenceQuality::OfficialPrimary,
        reason: "primary".to_string(),
        recommended_extract_mode: Some(ExtractMode::Markdown),
        priority: 1,
        stable_id: None,
        source_id: None,
        score: None,
        rank_reasons: Vec::new(),
        information_gain: None,
        source_class: None,
        reason_code: None,
        recommended_focus_query: Some("axum router".to_string()),
        batch_item: None,
    };
    let round = research.to_batch_item();
    match round {
        BatchFetchItem::Web {
            include_selectors: None,
            exclude_selectors: None,
            attributes: None,
            url,
            focus,
            ..
        } => {
            assert_eq!(url, "https://example.com/paper");
            assert_eq!(focus.as_deref(), Some("axum router"));
        }
        other => panic!("expected web handoff, got {other:?}"),
    }

    let security = eggsearch::core::security::SecuritySuggestedFetch {
        url: "https://osv.dev/vulnerability/GHSA-xxxx".to_string(),
        reason: "primary_advisory".to_string(),
        group: eggsearch::core::security::SecurityResultGroupKind::AuthoritativeAdvisories,
        priority: 1,
        stable_id: None,
        source_id: None,
        score: None,
        rank_reasons: Vec::new(),
        information_gain: None,
        reason_code: None,
        advisory_ids: vec!["GHSA-xxxx".to_string()],
        package: None,
        version: None,
        recommended_extract_mode: None,
        recommended_focus_query: None,
        batch_item: None,
    };
    let round = security.to_batch_item();
    match round {
        BatchFetchItem::Web {
            include_selectors: None,
            exclude_selectors: None,
            attributes: None,
            url,
            ..
        } => {
            assert_eq!(url, "https://osv.dev/vulnerability/GHSA-xxxx");
        }
        other => panic!("expected web handoff, got {other:?}"),
    }
}

#[test]
fn focused_batch_next_action_is_bounded_and_typed() {
    use eggsearch::meta::recipe_catalog::{
        focused_batch_next_action, research_search_next_actions, security_search_next_actions,
        web_search_next_actions,
    };
    let ids: Vec<String> = (0..3).map(|i| format!("src_{i}")).collect();
    let action = focused_batch_next_action(&ids, "fetch_multiple_focused", 2);
    assert_eq!(action.tool, "fetch");
    assert_eq!(action.reason_code, "fetch_multiple_focused");
    assert!(action.input_template.get("items").is_some());

    let web = web_search_next_actions(&ids, true);
    assert!(web.iter().any(|a| a.tool == "fetch"));
    let sec = security_search_next_actions(&ids, None);
    assert!(sec.iter().any(|a| a.tool == "fetch"));
    let res = research_search_next_actions(&ids, true);
    assert!(res.iter().any(|a| a.tool == "fetch"));
    for actions in [web, sec, res] {
        assert!(actions.len() <= eggsearch::core::workflow::MAX_NEXT_ACTIONS);
    }
}

#[test]
fn locator_helpers_preserve_safety() {
    assert!(eggsearch::core::fetch_locator::validate_web_url("https://example.com").is_ok());
    assert!(eggsearch::core::fetch_locator::validate_web_url("ftp://example.com").is_err());
    assert!(eggsearch::core::fetch_locator::validate_repo_path("src/lib.rs").is_ok());
    assert!(eggsearch::core::fetch_locator::validate_repo_path("../x").is_err());
    assert!(eggsearch::core::fetch_locator::validate_repo_path("/abs").is_err());
    let loc = eggsearch::core::fetch_locator::batch_repo_item_to_locator(
        Some("workspace"),
        "root",
        "ignored",
        None,
        None,
        "a/b.rs",
    )
    .expect("workspace locator");
    assert!(matches!(
        loc,
        eggsearch::core::fetch_locator::FetchLocator::Local(_)
    ));
}

#[tokio::test]
async fn batch_web_budget_uses_projected_payload_and_shortens_content() {
    use httpmock::prelude::*;

    let server = MockServer::start();
    let requested_text =
        "The requested passage stays intact across a response projection. ".repeat(24);
    let html = format!(
        r#"<!doctype html><html><head><title>Projection page</title><meta name="description" content="A projected batch fixture"></head><body><main><p>{requested_text}</p></main></body></html>"#
    );
    let page = server.mock(|when, then| {
        when.method(GET).path("/");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(html.clone());
    });

    let mut diagnostic_args = batch_args(vec![web_item(server.url("/"))]);
    diagnostic_args.max_chars_per_item = Some(10_000);
    diagnostic_args.max_total_chars = Some(50_000);
    diagnostic_args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic);
    let diagnostic = run_batch_fetch(localhost_state(), diagnostic_args)
        .await
        .expect("diagnostic batch");
    let original = diagnostic["results"][0]["response"].clone();
    assert!(original["document"]["blocks"].is_array());
    assert!(original["document"]["chunks"].is_array());

    let diagnostic_projection = eggsearch::mcp::projection::project(
        "web_fetch",
        original.clone(),
        eggsearch::mcp::projection::ResponseDetail::Diagnostic,
    );
    let diagnostic_full_chars = serde_json::to_string(&diagnostic_projection)
        .unwrap()
        .chars()
        .count();
    let mut diagnostic_after_structure = diagnostic_projection.clone();
    let diagnostic_document = diagnostic_after_structure["document"]
        .as_object_mut()
        .expect("diagnostic document");
    assert!(diagnostic_document.remove("blocks").is_some());
    assert!(diagnostic_document.remove("chunks").is_some());
    let diagnostic_fitted_chars = serde_json::to_string(&diagnostic_after_structure)
        .unwrap()
        .chars()
        .count();
    let diagnostic_cap = diagnostic_fitted_chars + 128;
    assert!(diagnostic_full_chars > diagnostic_cap);

    let mut diagnostic_budget_args = batch_args(vec![web_item(server.url("/"))]);
    diagnostic_budget_args.max_chars_per_item = Some(10_000);
    diagnostic_budget_args.max_total_chars = Some(diagnostic_cap);
    diagnostic_budget_args.response_detail =
        Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic);
    let diagnostic_batch = run_batch_fetch(localhost_state(), diagnostic_budget_args)
        .await
        .expect("diagnostic batch");
    page.assert_calls(2);
    let diagnostic_result = &diagnostic_batch["results"][0];
    assert_eq!(diagnostic_result["ok"], true);
    assert_ne!(diagnostic_result["response"]["text"], original["text"]);
    let original_body = original["text"]
        .as_str()
        .unwrap()
        .split_once('\n')
        .unwrap()
        .1
        .strip_suffix("\n<<<END>>>")
        .unwrap();
    let returned_body = diagnostic_result["response"]["text"]
        .as_str()
        .unwrap()
        .split_once('\n')
        .unwrap()
        .1
        .strip_suffix("\n<<<END>>>")
        .unwrap();
    assert!(original_body.starts_with(returned_body));
    assert!(returned_body.chars().count() < original_body.chars().count());
    assert!(diagnostic_result["response"]["document"]
        .get("blocks")
        .is_none());
    assert!(diagnostic_result["response"]["document"]
        .get("chunks")
        .is_some());
    assert_eq!(diagnostic_result["truncated"], true);
    assert_eq!(
        diagnostic_result["degraded_fields"],
        serde_json::json!(["document.blocks", "content_truncated_to_budget"])
    );

    let standard = eggsearch::mcp::projection::project(
        "web_fetch",
        original.clone(),
        eggsearch::mcp::projection::ResponseDetail::Standard,
    );
    assert!(
        standard["document"].get("blocks").is_none(),
        "the standard detail carries one canonical representation"
    );
    let standard_cap = serde_json::to_string(&standard).unwrap().chars().count() + 128;
    let mut standard_args = batch_args(vec![web_item(server.url("/"))]);
    standard_args.max_chars_per_item = Some(10_000);
    standard_args.max_total_chars = Some(standard_cap);
    standard_args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Standard);
    let standard_batch = run_batch_fetch(localhost_state(), standard_args)
        .await
        .expect("standard batch");
    let standard_result = &standard_batch["results"][0];
    assert_eq!(standard_result["ok"], true);
    assert_eq!(standard_result["response"]["text"], original["text"]);
    assert!(standard_result["response"]["document"]
        .get("blocks")
        .is_none());
    assert!(standard_result["degraded_fields"]
        .as_array()
        .is_none_or(|fields| fields.is_empty()));
    let standard_payload_chars = serde_json::to_string(&standard_result["response"])
        .unwrap()
        .chars()
        .count() as u64;
    assert_eq!(
        standard_result["payload_chars"].as_u64(),
        Some(standard_payload_chars)
    );
    assert_eq!(
        standard_batch["total_payload_chars"].as_u64(),
        Some(standard_payload_chars)
    );
    assert!(standard_payload_chars as usize <= standard_cap);

    let compact = eggsearch::mcp::projection::project(
        "web_fetch",
        original.clone(),
        eggsearch::mcp::projection::ResponseDetail::Compact,
    );
    let compact_chars = serde_json::to_string(&compact).unwrap().chars().count();
    let compact_cap = compact_chars + 128;
    assert!(serde_json::to_string(&original).unwrap().chars().count() > compact_cap);

    let mut compact_args = batch_args(vec![web_item(server.url("/"))]);
    compact_args.max_chars_per_item = Some(10_000);
    compact_args.max_total_chars = Some(compact_cap);
    compact_args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Compact);
    let compact_batch = run_batch_fetch(localhost_state(), compact_args)
        .await
        .expect("compact batch");
    let compact_result = &compact_batch["results"][0];
    assert_eq!(compact_result["ok"], true);
    assert_eq!(compact_result["response"]["text"], original["text"]);
    assert!(compact_result["response"]["document"]
        .get("blocks")
        .is_none());
    assert!(compact_result["degraded_fields"]
        .as_array()
        .is_none_or(|fields| fields.is_empty()));
    let compact_payload_chars = serde_json::to_string(&compact_result["response"])
        .unwrap()
        .chars()
        .count() as u64;
    assert_eq!(
        compact_result["payload_chars"].as_u64(),
        Some(compact_payload_chars)
    );
    assert_eq!(
        compact_batch["total_payload_chars"].as_u64(),
        Some(compact_payload_chars)
    );
    assert!(compact_payload_chars as usize <= compact_cap);
}

#[tokio::test]
async fn brief_batch_budget_waits_for_final_projection() {
    use httpmock::prelude::*;

    let server = MockServer::start();
    let text =
        "A requested passage whose final brief response is intentionally bounded. ".repeat(100);
    let html = format!(
        r#"<!doctype html><html><head><title>Brief budget fixture</title></head><body><main><p>{text}</p></main></body></html>"#
    );
    let first = server.mock(|when, then| {
        when.method(GET).path("/first");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(html.clone());
    });
    let second = server.mock(|when, then| {
        when.method(GET).path("/second");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(html.clone());
    });

    let mut args = batch_args(vec![
        web_item(server.url("/first")),
        web_item(server.url("/second")),
    ]);
    args.max_chars_per_item = Some(10_000);
    args.max_total_chars = Some(1_800);
    args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Brief);
    let result = run_batch_fetch(localhost_state_with_brief_limits(32_000, 1), args)
        .await
        .expect("brief batch");

    first.assert_calls(1);
    second.assert_calls(1);
    assert!(
        result["total_payload_chars"].as_u64().unwrap() <= 1_800,
        "{result}"
    );
    assert!(
        !result["results"].as_array().unwrap().is_empty(),
        "brief projection removed every item: {result}"
    );
    assert!(result["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .all(|warning| !warning.contains("was skipped")));
}

#[tokio::test]
async fn brief_batch_omission_warning_survives_between_projections_without_raw_warning_arrays() {
    use httpmock::prelude::*;

    let server = MockServer::start();
    let text =
        "A requested passage whose final brief response is intentionally bounded. ".repeat(100);
    let html = format!(
        r#"<!doctype html><html><head><title>Brief budget fixture</title></head><body><main><p>{text}</p></main></body></html>"#
    );
    let first = server.mock(|when, then| {
        when.method(GET).path("/first");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(html.clone());
    });
    let second = server.mock(|when, then| {
        when.method(GET).path("/second");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(html.clone());
    });

    let mut args = batch_args(vec![
        web_item(server.url("/first")),
        web_item(server.url("/second")),
    ]);
    args.max_chars_per_item = Some(10_000);
    args.max_total_chars = Some(1_800);
    args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Brief);
    let result = run_batch_fetch(localhost_state_with_brief_limits(1_200, 1), args)
        .await
        .expect("brief batch");

    first.assert_calls(1);
    second.assert_calls(1);
    assert!(
        result["omitted_count"].as_u64().unwrap_or(0) > 0,
        "{result}"
    );
    let warnings = result["warnings"].as_array().expect("warnings array");
    let budget_warning = warnings
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| warning.starts_with("brief budget "))
        .unwrap_or_else(|| panic!("missing brief omission warning: {result}"));
    let typed = result["structured_warnings"]
        .as_array()
        .expect("structured warnings")
        .iter()
        .find(|warning| {
            warning["code"] == "fetch_content_truncated"
                && warning["message"].as_str() == Some(budget_warning)
        })
        .unwrap_or_else(|| panic!("missing matching typed warning: {result}"));
    assert_eq!(typed["message"], budget_warning, "{result}");
}

#[tokio::test]
async fn batch_repo_degradation_shortens_content_before_dropping_structure() {
    let dir = tempfile::tempdir().expect("workspace root");
    let root_name = workspace_root_name(dir.path());
    let content = "pub fn routine() { let value = 1; }\n".repeat(900);
    std::fs::write(dir.path().join("structured.rs"), &content).expect("write structured file");
    let mut args = batch_args(vec![workspace_repo_item(&root_name, "structured.rs", None)]);
    args.max_total_chars = Some(25_000);
    args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic);
    let batch = run_batch_fetch(workspace_state(dir.path()), args)
        .await
        .expect("structured batch");
    let result = &batch["results"][0];
    assert_eq!(result["ok"], true);
    let returned_text = result["response"]["text"].as_str().unwrap_or_default();
    assert!(!returned_text.is_empty());
    assert!(content.starts_with(returned_text));
    let degraded: Vec<&str> = result["degraded_fields"]
        .as_array()
        .expect("degraded markers")
        .iter()
        .filter_map(|value| value.as_str())
        .collect();
    assert_eq!(degraded, vec!["content_truncated_to_budget"]);
    let payload_chars = result["payload_chars"].as_u64().expect("payload chars");
    assert!(payload_chars > 0 && payload_chars <= 25_000);
    assert_eq!(batch["total_payload_chars"].as_u64(), Some(payload_chars));
    let warning = batch["warnings"]
        .as_array()
        .expect("warnings")
        .iter()
        .filter_map(|value| value.as_str())
        .find(|warning| warning.starts_with("batch_payload_budget_degraded"))
        .expect("degradation warning");
    assert!(warning.contains("structured.rs"));
    assert!(warning.contains("content_truncated_to_budget"));
    assert!(warning.contains("payload_chars="));
    let structured = batch["structured_warnings"]
        .as_array()
        .expect("structured warnings")
        .iter()
        .find(|warning| {
            warning["message"]
                .as_str()
                .is_some_and(|message| message.contains("content_truncated_to_budget"))
        })
        .expect("structured degradation warning");
    assert_eq!(structured["code"], "fetch_content_truncated");
}

#[tokio::test]
async fn batch_structural_budget_degradation_emits_only_payload_warning() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    let mut html = String::from(
        "<!doctype html><html><head><title>Structural budget page</title></head><body><main>",
    );
    for index in 0..80usize {
        html.push_str(&format!(
            "<p>Block {index}: structural budget fixture paragraph.</p>"
        ));
    }
    html.push_str("</main></body></html>");
    server.mock(|when, then| {
        when.method(GET).path("/page");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(html.clone());
    });

    let mut original_args = batch_args(vec![web_item(server.url("/page"))]);
    original_args.max_chars_per_item = Some(50_000);
    original_args.max_total_chars = Some(50_000);
    original_args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic);
    let original_batch = run_batch_fetch(localhost_state(), original_args)
        .await
        .expect("diagnostic batch");
    let original = original_batch["results"][0]["response"].clone();
    assert!(
        original["document"]["blocks"]
            .as_array()
            .is_some_and(|blocks| !blocks.is_empty()),
        "fixture needs document blocks: {original}"
    );
    let full_chars = serde_json::to_string(&original).unwrap().chars().count();
    let mut without_blocks = original.clone();
    assert!(without_blocks["document"]
        .as_object_mut()
        .expect("document object")
        .remove("blocks")
        .is_some());
    let without_blocks_chars = serde_json::to_string(&without_blocks)
        .unwrap()
        .chars()
        .count();
    assert!(
        full_chars > without_blocks_chars + 128,
        "fixture must exceed the cap only through blocks: {full_chars} vs {without_blocks_chars}"
    );
    let cap = without_blocks_chars + 128;

    let mut budgeted_args = batch_args(vec![web_item(server.url("/page"))]);
    budgeted_args.max_chars_per_item = Some(50_000);
    budgeted_args.max_total_chars = Some(cap);
    budgeted_args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic);
    let batch = run_batch_fetch(localhost_state(), budgeted_args)
        .await
        .expect("structurally degraded batch");
    let result = &batch["results"][0];
    assert_eq!(result["ok"], true, "{batch}");
    assert_eq!(
        result["truncated"], false,
        "a structural drop must not claim text truncation: {batch}"
    );
    let degraded: Vec<&str> = result["degraded_fields"]
        .as_array()
        .expect("degraded markers")
        .iter()
        .filter_map(|value| value.as_str())
        .collect();
    assert_eq!(degraded, vec!["document.blocks"], "{batch}");
    assert!(
        result["response"]["document"].get("blocks").is_none(),
        "{batch}"
    );
    assert_eq!(
        result["response"]["text"].as_str(),
        original["text"].as_str(),
        "structural drops keep the full text: {batch}"
    );
    let payload_chars = result["payload_chars"].as_u64().expect("payload chars");
    assert!(
        payload_chars > 0 && payload_chars as usize <= cap,
        "{batch}"
    );
    assert_eq!(batch["total_payload_chars"].as_u64(), Some(payload_chars));

    let warnings: Vec<&str> = batch["warnings"]
        .as_array()
        .expect("warnings")
        .iter()
        .filter_map(|value| value.as_str())
        .collect();
    assert_eq!(
        warnings
            .iter()
            .filter(|warning| warning.starts_with("batch_payload_budget_degraded"))
            .count(),
        1,
        "{warnings:?}"
    );
    let degraded_warning = warnings
        .iter()
        .find(|warning| warning.starts_with("batch_payload_budget_degraded"))
        .expect("degradation warning");
    assert!(
        degraded_warning.contains(&format!("item allowance={cap}")),
        "{degraded_warning}"
    );
    assert!(
        degraded_warning.contains(&format!("max_total_chars={cap}")),
        "{degraded_warning}"
    );
    assert!(degraded_warning.contains("payload_chars="));
    assert!(!degraded_warning.contains("remaining budget="));
    assert!(
        warnings
            .iter()
            .all(|warning| !warning.contains("batch_total_budget_exhausted")),
        "a degraded success must not emit a batch total notice: {warnings:?}"
    );
    let structured = batch["structured_warnings"]
        .as_array()
        .expect("structured warnings");
    let entry = structured
        .iter()
        .find(|warning| {
            warning["code"] == "fetch_content_truncated"
                && warning["message"]
                    .as_str()
                    .is_some_and(|message| message.contains("document.blocks"))
        })
        .expect("structured degradation warning");
    assert_eq!(
        entry["message"].as_str(),
        degraded_warning.strip_prefix("batch_payload_budget_degraded: "),
        "{batch}"
    );
}

#[tokio::test]
async fn batch_repo_item_detail_controls_the_lines_array() {
    let dir = tempfile::tempdir().expect("workspace root");
    let root_name = workspace_root_name(dir.path());
    std::fs::write(
        dir.path().join("whole.rs"),
        "pub fn routine() { let value = 1; }\n".repeat(4),
    )
    .expect("write whole file");

    let default_batch = run_batch_fetch(
        workspace_state(dir.path()),
        batch_args(vec![workspace_repo_item(&root_name, "whole.rs", None)]),
    )
    .await
    .expect("default batch");
    let default_response = &default_batch["results"][0]["response"];
    assert!(
        default_response["text"]
            .as_str()
            .is_some_and(|text| !text.is_empty()),
        "the default detail keeps the readable text: {default_response}"
    );
    assert!(
        default_response.get("lines").is_none(),
        "the default detail omits the duplicated whole-file lines: {default_response}"
    );

    let mut diagnostic_args = batch_args(vec![workspace_repo_item(&root_name, "whole.rs", None)]);
    diagnostic_args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic);
    let diagnostic_batch = run_batch_fetch(workspace_state(dir.path()), diagnostic_args)
        .await
        .expect("diagnostic batch");
    let diagnostic_response = &diagnostic_batch["results"][0]["response"];
    assert!(
        diagnostic_response["lines"].is_array(),
        "the diagnostic detail keeps the fetch-layer lines: {diagnostic_response}"
    );
    assert_eq!(
        diagnostic_response["text"], default_response["text"],
        "the detail level changes the structure, not the readable text"
    );
}

#[tokio::test]
async fn batch_total_payload_chars_bounds_three_item_batch() {
    let dir = tempfile::tempdir().expect("workspace root");
    let root_name = workspace_root_name(dir.path());
    for name in ["alpha.rs", "beta.rs", "gamma.rs"] {
        let content = "pub fn routine() { let value = 1; }\n".repeat(200);
        std::fs::write(dir.path().join(name), content).expect("write workspace file");
    }
    let items = ["alpha.rs", "beta.rs", "gamma.rs"]
        .iter()
        .map(|name| workspace_repo_item(&root_name, name, None))
        .collect();
    let args = batch_args(items);
    let batch = run_batch_fetch(workspace_state(dir.path()), args)
        .await
        .expect("three item batch");
    let mut summed = 0u64;
    for result in batch["results"].as_array().expect("results") {
        assert_eq!(result["ok"], true);
        assert!(!result["response"]["text"]
            .as_str()
            .unwrap_or_default()
            .is_empty());
        summed += result["payload_chars"]
            .as_u64()
            .expect("item payload chars");
    }
    assert_eq!(batch["total_payload_chars"].as_u64(), Some(summed));
    assert!(summed <= 50_000);
}

#[test]
fn focus_policy_utf8_safe() {
    let s = "a🦀b🦀c";
    assert_eq!(
        eggsearch::core::fetch_policy::truncate_utf8_safe(s, 2),
        "a🦀"
    );
}

#[tokio::test]
async fn a_web_item_payload_stays_within_the_canonical_representation_ratio() {
    use httpmock::prelude::*;

    let server = MockServer::start();
    let body_text = "The canonical representation keeps the readable body once. ".repeat(60);
    let html = format!(
        r#"<!doctype html><html><head><title>Ratio page</title></head><body><main><p>{body_text}</p></main></body></html>"#
    );
    server.mock(|when, then| {
        when.method(GET).path("/");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(html);
    });

    let mut args = batch_args(vec![web_item(server.url("/"))]);
    args.max_chars_per_item = Some(20_000);
    args.max_total_chars = Some(50_000);
    args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Standard);
    let batch = run_batch_fetch(localhost_state(), args)
        .await
        .expect("ratio batch");

    let result = &batch["results"][0];
    assert_eq!(result["ok"], true);
    let chars_returned = result["chars_returned"].as_u64().expect("chars returned");
    let payload_chars = result["payload_chars"].as_u64().expect("payload chars");
    assert!(
        payload_chars as f64 <= 1.5 * chars_returned as f64,
        "the web item payload {payload_chars} exceeds 1.5x the returned text {chars_returned}"
    );
    assert!(
        result["response"]["document"].get("blocks").is_none(),
        "the body is published once, in the text"
    );
}

#[tokio::test]
async fn the_fetch_envelope_publishes_only_advertised_top_level_keys() {
    use httpmock::prelude::*;
    let server = MockServer::start();
    server.mock(|when, then| {
        when.method(GET).path("/page");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(article_body());
    });

    let state = localhost_state();
    let response = run_batch_fetch(
        state.clone(),
        batch_args(vec![web_item(server.url("/page"))]),
    )
    .await
    .expect("batch fetch succeeds");

    let advertised = EggsearchServer::new(state).tool_definitions();
    let fetch = advertised
        .iter()
        .find(|tool| tool.name.as_ref() == "fetch")
        .expect("fetch is advertised");
    let schema = serde_json::to_value(fetch.output_schema.as_ref().expect("fetch output schema"))
        .expect("schema serializes");
    let advertised_keys: Vec<String> = schema
        .get("properties")
        .and_then(serde_json::Value::as_object)
        .map(|properties| properties.keys().cloned().collect())
        .unwrap_or_default();

    let emitted: Vec<String> = response
        .as_object()
        .expect("fetch envelope is an object")
        .keys()
        .cloned()
        .collect();
    let unadvertised: Vec<&String> = emitted
        .iter()
        .filter(|key| !advertised_keys.contains(key))
        .collect();
    assert!(
        unadvertised.is_empty(),
        "fetch published keys the output schema does not name: {unadvertised:?}"
    );
}

fn budget_html_body() -> Vec<u8> {
    let mut html = String::from("<html><head><title>Budget page</title></head><body>");
    for index in 0..14usize {
        html.push_str(&format!(
            "<p>Paragraph {index} carries one deliberately plain sentence of visible body text.</p>"
        ));
    }
    html.push_str("</body></html>");
    html.into_bytes()
}

fn budget_csv_body() -> Vec<u8> {
    let mut csv = String::from("name,note\n");
    for index in 0..14usize {
        csv.push_str(&format!(
            "row{index},carries one deliberately plain sentence of visible body text\n"
        ));
    }
    csv.into_bytes()
}

fn unframed_localhost_state() -> Arc<ServerState> {
    let engines = vec![MockEngine::success("mock_a", vec![])];
    let adapter =
        MetadataSearchAdapter::from_engines(mock_engines(engines), Duration::from_secs(5));
    let mut cfg = AppConfig::default();
    cfg.search.providers.insert("mock_a".to_string(), true);
    cfg.fetch.allow_localhost = true;
    cfg.fetch.allow_private_network = true;
    cfg.fetch.sanitize_output = false;
    Arc::new(ServerState::with_adapter(cfg, Arc::new(adapter)))
}

fn item_text(result: &serde_json::Value) -> String {
    result
        .pointer("/response/text")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string()
}

#[tokio::test]
async fn max_chars_per_item_budgets_requested_links() {
    use httpmock::prelude::*;

    let server = MockServer::start();
    let links_html = (0..eggsearch::fetch::extract::MAX_LINKS + 3)
        .map(|index| format!("<a href='/item/{index}'>Link {index}</a>"))
        .collect::<String>();
    let body = format!(
        "<!DOCTYPE html><html><body><h1>Batch budget</h1><p>{}</p>{links_html}</body></html>",
        "Readable page content. ".repeat(20)
    );
    let mock = server.mock(|when, then| {
        when.method(GET).path("/links");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(body.clone());
    });
    let mut item = web_item(server.url("/links"));
    if let BatchFetchItem::Web { include_links, .. } = &mut item {
        *include_links = Some(true);
    }
    let mut args = batch_args(vec![item]);
    args.max_chars_per_item = Some(800);
    args.max_total_chars = Some(50_000);
    args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic);
    let batch = run_batch_fetch(unframed_localhost_state(), args)
        .await
        .expect("batch fetch with per-item links budget");
    let response = &batch["results"][0]["response"];
    let mut content = serde_json::Map::new();
    if let Some(text) = response.get("text") {
        content.insert("text".into(), text.clone());
    }
    if let Some(outline) = response.pointer("/document/outline") {
        content.insert("document".into(), serde_json::json!({"outline": outline}));
    }
    if let Some(links) = response.get("links") {
        content.insert("links".into(), links.clone());
    }
    let content_chars = serde_json::to_string(&serde_json::Value::Object(content))
        .unwrap()
        .chars()
        .count();
    assert!(content_chars <= 800, "{response}");
    assert_eq!(response["links_truncated"], true);
    assert_eq!(response["links_truncated_reason"], "budget");
    assert!(response["links"].as_array().unwrap().len() < eggsearch::fetch::extract::MAX_LINKS);
    assert_eq!(batch["results"][0]["ok"], true);
    mock.assert_calls(1);
}

#[tokio::test]
async fn batch_document_text_chars_returned_counts_body_after_budget_clip() {
    use httpmock::prelude::*;

    let server = MockServer::start();
    let original = "body text ".repeat(1_000);
    server.mock(|when, then| {
        when.method(GET).path("/framed");
        then.status(200)
            .header("content-type", "text/plain; charset=utf-8")
            .body(original.clone());
    });

    let mut args = batch_args(vec![web_item(server.url("/framed"))]);
    args.max_chars_per_item = Some(10_000);
    args.max_total_chars = Some(3_000);
    args.response_detail = Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic);
    let batch = run_batch_fetch(localhost_state(), args)
        .await
        .expect("framed text batch");
    let result = &batch["results"][0];
    assert_eq!(result["ok"], true);
    let response = &result["response"];
    let text = response["text"].as_str().expect("framed returned text");
    let (header, framed_body) = text.split_once(">>>\n").expect("untrusted frame header");
    assert!(header.starts_with("<<<EXTERNAL_UNTRUSTED"));
    let body = framed_body
        .strip_suffix("\n<<<END>>>")
        .expect("untrusted frame footer");
    let body_chars = body.chars().count();
    assert!(body_chars > 0 && body_chars < original.chars().count());
    assert_eq!(
        response["document"]["text_chars_returned"].as_u64(),
        Some(body_chars as u64)
    );
    assert_ne!(body_chars, text.chars().count());
    assert!(batch["total_payload_chars"].as_u64().unwrap_or(u64::MAX) <= 3_000);
}

#[tokio::test]
async fn max_chars_per_item_binds_every_item_readable_text() {
    use httpmock::prelude::*;

    let server = MockServer::start();
    server.mock(|when, then| {
        when.method(GET).path("/page");
        then.status(200)
            .header("content-type", "text/html; charset=utf-8")
            .body(budget_html_body());
    });
    server.mock(|when, then| {
        when.method(GET).path("/table.csv");
        then.status(200)
            .header("content-type", "text/csv; charset=utf-8")
            .body(budget_csv_body());
    });

    let unbounded = run_batch_fetch(
        unframed_localhost_state(),
        batch_args(vec![web_item(server.url("/page"))]),
    )
    .await
    .expect("unbounded batch");
    let whole_chars = item_text(&unbounded["results"][0]).chars().count();
    assert!(
        whole_chars > 183,
        "the fixture must exceed the per-item budget, got {whole_chars} characters"
    );

    for detail in [
        Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic),
        None,
    ] {
        let mut args = batch_args(vec![
            web_item(server.url("/page")),
            web_item(server.url("/table.csv")),
        ]);
        args.max_chars_per_item = Some(183);
        args.response_detail = detail;
        let batch = run_batch_fetch(unframed_localhost_state(), args)
            .await
            .expect("budget batch");
        let results = batch["results"].as_array().expect("results").clone();
        assert_eq!(results.len(), 2, "both items must be reported");
        for result in results {
            assert_eq!(result["ok"], true, "every item must succeed: {result}");
            let text = item_text(&result);
            let chars = text.chars().count();
            assert!(
                chars <= 183,
                "an item returned {chars} characters for a 183-character per-item budget at {detail:?}"
            );
            assert!(
                result["chars_returned"].as_u64().unwrap_or(0) >= chars as u64,
                "the item must count the text it returned"
            );
            if let Some(reported) = result
                .pointer("/response/document/text_chars_returned")
                .and_then(serde_json::Value::as_u64)
            {
                let body = text
                    .split_once(">>>\n")
                    .and_then(|(_, body)| body.strip_suffix("\n<<<END>>>"))
                    .unwrap_or(text.as_str());
                assert_eq!(
                    reported,
                    body.chars().count() as u64,
                    "the item must report body characters at {detail:?}"
                );
                assert_eq!(
                    result
                        .pointer("/response/document/text_truncated")
                        .and_then(serde_json::Value::as_bool),
                    Some(true),
                    "the item must report the cut it made at {detail:?}"
                );
            }
        }
    }

    let narrower = serde_json::from_value(serde_json::json!({
        "type": "web",
        "url": server.url("/page"),
        "max_chars": 60,
    }))
    .expect("web item with a narrower budget");
    let mut args = batch_args(vec![narrower]);
    args.max_chars_per_item = Some(183);
    let batch = run_batch_fetch(unframed_localhost_state(), args)
        .await
        .expect("narrower batch");
    let chars = item_text(&batch["results"][0]).chars().count();
    assert!(
        chars <= 60,
        "an item budget narrower than max_chars_per_item must win, got {chars} characters"
    );
}

#[tokio::test]
async fn max_items_reports_the_processed_item_window() {
    use httpmock::prelude::*;

    let server = MockServer::start();
    for path in ["/a", "/b", "/c"] {
        let path = path.to_string();
        server.mock(move |when, then| {
            when.method(GET).path(path.as_str());
            then.status(200)
                .header("content-type", "text/html; charset=utf-8")
                .body(article_body());
        });
    }

    let items = vec![
        web_item(server.url("/a")),
        web_item(server.url("/b")),
        web_item(server.url("/c")),
    ];
    let mut args = batch_args(items);
    args.max_items = Some(2);

    let v = run_batch_fetch(localhost_state(), args)
        .await
        .expect("batch works");

    assert_eq!(v["item_total"], 3);
    assert_eq!(v["item_from"], 0);
    assert_eq!(v["item_to"], 2);
    assert_eq!(v["next_offset"], 2);
    assert_eq!(v["telemetry"]["items_requested"], 2);
}
