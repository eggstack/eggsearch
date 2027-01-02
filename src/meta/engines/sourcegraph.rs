use std::time::Duration;

use eggfetch_core::Client;
use serde::Deserialize;

use super::error::EngineError;
use super::models::{CodeSearchMetadata, ResultMetadata, SearchResult};

const ENGINE: &str = "sourcegraph";
const DEFAULT_ORIGIN: &str = "https://sourcegraph.com";
const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug, Deserialize)]
struct SourcegraphResult {
    #[serde(default)]
    repository: Option<String>,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    language: Option<String>,
    #[serde(default, rename = "lineMatches")]
    line_matches: Vec<SourcegraphLineMatch>,
}

#[derive(Debug, Deserialize)]
struct SourcegraphLineMatch {
    #[serde(default)]
    line: Option<String>,
}

pub async fn search(
    client: &Client,
    api_key: Option<&str>,
    base_url: Option<&str>,
    query: &str,
    max_results: usize,
    timeout: Duration,
) -> Result<Vec<SearchResult>, EngineError> {
    if max_results == 0 {
        return Ok(Vec::new());
    }

    let effective_base = base_url.filter(|s| !s.is_empty());
    let count = max_results.clamp(1, 100);
    let url = format!(
        "{}?q={}&v=V3&display={}",
        stream_endpoint(effective_base),
        urlencoding::encode(query),
        count,
    );

    let mut req = client
        .get(url.as_str())
        .map_err(|e| EngineError::Http {
            engine: ENGINE,
            source: e,
        })?
        .header("Accept", "text/event-stream")
        .timeout(super::engine_timeout(timeout));
    if let Some(key) = api_key {
        req = req.header("Authorization", format!("token {key}").as_str());
    }
    let resp = req
        .send()
        .await
        .map_err(|e| super::map_request_error(ENGINE, e))?;
    let status = resp.status();
    if !status.is_success() {
        return Err(EngineError::BadStatus {
            engine: ENGINE,
            status: status.as_u16(),
        });
    }
    let bytes = super::read_bounded_body(resp, ENGINE, MAX_BODY_BYTES).await?;
    let body = std::str::from_utf8(&bytes).map_err(|e| EngineError::ParseFailed {
        engine: ENGINE,
        reason: format!("invalid JSON: SSE stream is not valid UTF-8: {e}"),
    })?;
    let results = parse_sse_results(body)?;

    Ok(convert_with_base(results, max_results, effective_base))
}

fn stream_endpoint(base_url: Option<&str>) -> String {
    format!("{}/.api/search/stream", stream_origin(base_url))
}

fn stream_origin(base_url: Option<&str>) -> String {
    let raw = base_url
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_ORIGIN);
    let trimmed = raw.trim_end_matches('/');
    for suffix in ["/.api/search/stream", "/.api/search", "/.api"] {
        if let Some(origin) = trimmed.strip_suffix(suffix) {
            let origin = origin.trim_end_matches('/');
            if !origin.is_empty() {
                return origin.to_string();
            }
        }
    }
    if trimmed.is_empty() {
        DEFAULT_ORIGIN.to_string()
    } else {
        trimmed.to_string()
    }
}

fn parse_sse_results(body: &str) -> Result<Vec<SourcegraphResult>, EngineError> {
    let mut results = Vec::new();
    let mut event_name: Option<String> = None;
    let mut data_lines: Vec<String> = Vec::new();
    let mut saw_event = false;

    for raw_line in body.lines() {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if line.is_empty() {
            flush_sse_event(&mut event_name, &mut data_lines, &mut results)?;
            continue;
        }
        if line.starts_with(':') {
            saw_event = true;
            continue;
        }
        if let Some(rest) = line.strip_prefix("event:") {
            saw_event = true;
            event_name = Some(rest.strip_prefix(' ').unwrap_or(rest).trim().to_string());
            continue;
        }
        if let Some(rest) = line.strip_prefix("data:") {
            saw_event = true;
            data_lines.push(rest.strip_prefix(' ').unwrap_or(rest).to_string());
        }
    }
    flush_sse_event(&mut event_name, &mut data_lines, &mut results)?;

    if !saw_event && !body.trim().is_empty() {
        return Err(EngineError::ParseFailed {
            engine: ENGINE,
            reason: "invalid JSON: response is not an SSE stream".to_string(),
        });
    }
    Ok(results)
}

fn flush_sse_event(
    event_name: &mut Option<String>,
    data_lines: &mut Vec<String>,
    results: &mut Vec<SourcegraphResult>,
) -> Result<(), EngineError> {
    if event_name.is_none() && data_lines.is_empty() {
        return Ok(());
    }
    let is_matches = event_name.as_deref() == Some("matches");
    let data = data_lines.join("\n");
    *event_name = None;
    data_lines.clear();
    if !is_matches {
        return Ok(());
    }
    let trimmed = data.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    let parsed: Vec<SourcegraphResult> =
        serde_json::from_str(trimmed).map_err(|e| EngineError::ParseFailed {
            engine: ENGINE,
            reason: format!("invalid JSON: SSE matches payload: {e}"),
        })?;
    results.extend(parsed);
    Ok(())
}

#[allow(dead_code)]
fn convert(results: Vec<SourcegraphResult>, max_results: usize) -> Vec<SearchResult> {
    convert_with_base(results, max_results, None)
}

fn convert_with_base(
    results: Vec<SourcegraphResult>,
    max_results: usize,
    base_url: Option<&str>,
) -> Vec<SearchResult> {
    let mut out = Vec::with_capacity(max_results.min(results.len()));
    for result in results {
        if out.len() >= max_results {
            break;
        }
        if let Some(card) = convert_result_with_base(result, base_url) {
            out.push(card);
        }
    }
    out
}

#[allow(dead_code)]
fn convert_result(result: SourcegraphResult) -> Option<SearchResult> {
    convert_result_with_base(result, None)
}

fn web_base_from_api_base(base_url: Option<&str>) -> Option<String> {
    let base = base_url?.trim();
    if base.is_empty() {
        return None;
    }
    if let Some(idx) = base.find("/.api") {
        let origin = base[..idx].trim_end_matches('/');
        if origin.is_empty() {
            return None;
        }
        return Some(origin.to_string());
    }
    Some(base.trim_end_matches('/').to_string())
}

fn convert_result_with_base(
    result: SourcegraphResult,
    base_url: Option<&str>,
) -> Option<SearchResult> {
    let repo_name = result.repository?.trim().to_string();
    if repo_name.is_empty() {
        return None;
    }

    let path = result.path?.trim().to_string();
    if path.is_empty() {
        return None;
    }

    let web_base = web_base_from_api_base(base_url).unwrap_or_else(|| DEFAULT_ORIGIN.to_string());
    let url = format!("{web_base}/{repo_name}/-/blob/{path}");

    let title = format!("{path} - {repo_name}");

    let snippet = result
        .line_matches
        .first()
        .and_then(|lm| lm.line.as_deref())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let matched_symbol = result.line_matches.iter().find_map(|lm| {
        lm.line.as_deref().and_then(|line| {
            let line = line.trim();
            if line.starts_with("fn ")
                || line.starts_with("pub fn ")
                || line.starts_with("pub(crate) fn ")
                || line.starts_with("struct ")
                || line.starts_with("pub struct ")
                || line.starts_with("enum ")
                || line.starts_with("pub enum ")
                || line.starts_with("trait ")
                || line.starts_with("pub trait ")
                || line.starts_with("type ")
                || line.starts_with("pub type ")
                || line.starts_with("impl ")
            {
                extract_symbol_name(line)
            } else {
                None
            }
        })
    });

    let text_fragment = result
        .line_matches
        .first()
        .and_then(|lm| lm.line.as_ref().map(|l| l.trim().to_string()));

    let metadata = if matched_symbol.is_some() || text_fragment.is_some() {
        ResultMetadata::CodeSearch(CodeSearchMetadata {
            matched_symbol,
            text_fragment,
        })
    } else {
        ResultMetadata::None
    };

    Some(SearchResult {
        title,
        url,
        snippet,
        source_engine: ENGINE.to_string(),
        excerpts: Vec::new(),
        published_at: None,
        metadata,
    })
}

fn extract_symbol_name(line: &str) -> Option<String> {
    let line = line.trim();
    for prefix in &[
        "pub(crate) fn ",
        "pub fn ",
        "fn ",
        "pub struct ",
        "struct ",
        "pub enum ",
        "enum ",
        "pub trait ",
        "trait ",
        "pub type ",
        "type ",
        "impl ",
    ] {
        if let Some(rest) = line.strip_prefix(prefix) {
            let name = rest
                .split(['(', '{', '<', ':', ' '])
                .next()
                .unwrap_or("")
                .trim();
            if !name.is_empty() {
                return Some(name.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(repo: Option<&str>, path: Option<&str>, line: Option<&str>) -> SourcegraphResult {
        SourcegraphResult {
            repository: repo.map(str::to_string),
            path: path.map(str::to_string),
            language: Some("Rust".to_string()),
            line_matches: line
                .map(|line| {
                    vec![SourcegraphLineMatch {
                        line: Some(line.to_string()),
                    }]
                })
                .unwrap_or_default(),
        }
    }

    #[test]
    fn test_convert_result_returns_none_for_missing_repo() {
        assert!(convert_result(result(None, Some("src/lib.rs"), None)).is_none());
    }

    #[test]
    fn test_convert_result_returns_none_for_missing_path() {
        assert!(convert_result(result(Some("test/repo"), None, None)).is_none());
    }

    #[test]
    fn test_convert_result_returns_none_for_empty_repo_name() {
        assert!(convert_result(result(Some(""), Some("src/lib.rs"), None)).is_none());
    }

    #[test]
    fn test_convert_result_returns_none_for_empty_path() {
        assert!(convert_result(result(Some("test/repo"), Some(""), None)).is_none());
    }

    #[test]
    fn test_convert_result_with_valid_data() {
        let card = convert_result(result(Some("tokio-rs/axum"), Some("src/lib.rs"), None)).unwrap();
        assert_eq!(card.title, "src/lib.rs - tokio-rs/axum");
        assert_eq!(
            card.url,
            "https://sourcegraph.com/tokio-rs/axum/-/blob/src/lib.rs"
        );
        assert!(card.snippet.is_none());
        assert_eq!(card.source_engine, "sourcegraph");
    }

    #[test]
    fn test_convert_result_with_line_match() {
        let card = convert_result(result(
            Some("test/repo"),
            Some("src/lib.rs"),
            Some("pub fn main() {}"),
        ))
        .unwrap();
        assert_eq!(card.snippet.as_deref(), Some("pub fn main() {}"));
    }

    #[test]
    fn test_convert_result_with_symbol_extraction() {
        let card = convert_result(result(
            Some("test/repo"),
            Some("src/lib.rs"),
            Some("pub fn my_function(arg: u32) -> bool {}"),
        ))
        .unwrap();
        match &card.metadata {
            ResultMetadata::CodeSearch(m) => {
                assert_eq!(m.matched_symbol.as_deref(), Some("my_function"));
            }
            other => panic!("expected CodeSearch metadata, got {other:?}"),
        }
    }

    #[test]
    fn test_extract_symbol_name_fn() {
        assert_eq!(
            extract_symbol_name("pub fn main() {}"),
            Some("main".to_string())
        );
    }

    #[test]
    fn test_extract_symbol_name_struct() {
        assert_eq!(
            extract_symbol_name("pub struct Foo {}"),
            Some("Foo".to_string())
        );
    }

    #[test]
    fn test_extract_symbol_name_enum() {
        assert_eq!(
            extract_symbol_name("enum Bar { A, B }"),
            Some("Bar".to_string())
        );
    }

    #[test]
    fn test_extract_symbol_name_trait() {
        assert_eq!(
            extract_symbol_name("pub trait MyTrait {}"),
            Some("MyTrait".to_string())
        );
    }

    #[test]
    fn test_extract_symbol_name_impl() {
        assert_eq!(extract_symbol_name("impl Foo {}"), Some("Foo".to_string()));
    }

    #[test]
    fn test_extract_symbol_name_type() {
        assert_eq!(
            extract_symbol_name("type MyType = u32;"),
            Some("MyType".to_string())
        );
    }

    #[test]
    fn test_extract_symbol_name_crate_fn() {
        assert_eq!(
            extract_symbol_name("pub(crate) fn helper() {}"),
            Some("helper".to_string())
        );
    }

    #[test]
    fn test_extract_symbol_name_no_match() {
        assert_eq!(extract_symbol_name("let x = 5;"), None);
    }

    #[test]
    fn test_convert_respects_max_results() {
        let results: Vec<SourcegraphResult> = (0..5)
            .map(|i| result(Some("test/repo"), Some(&format!("src/f{i}.rs")), None))
            .collect();
        let out = convert(results, 2);
        assert_eq!(out.len(), 2);
    }

    #[test]
    fn test_max_results_zero_returns_empty() {
        let out = convert(vec![], 0);
        assert!(out.is_empty());
    }

    #[test]
    fn stream_endpoint_normalizes_base_url_variants() {
        assert_eq!(
            stream_endpoint(None),
            "https://sourcegraph.com/.api/search/stream"
        );
        assert_eq!(
            stream_endpoint(Some("https://sourcegraph.com")),
            "https://sourcegraph.com/.api/search/stream"
        );
        assert_eq!(
            stream_endpoint(Some("https://sourcegraph.com/.api")),
            "https://sourcegraph.com/.api/search/stream"
        );
        assert_eq!(
            stream_endpoint(Some("https://sourcegraph.com/.api/search")),
            "https://sourcegraph.com/.api/search/stream"
        );
        assert_eq!(
            stream_endpoint(Some("https://sourcegraph.com/.api/search/stream/")),
            "https://sourcegraph.com/.api/search/stream"
        );
    }

    #[test]
    fn parse_sse_collects_matches_and_ignores_other_events() {
        let body = concat!(
            "event: progress\n",
            "data: {\"done\":false}\n\n",
            "event: matches\n",
            "data: [{\"type\":\"content\",\"path\":\"src/lib.rs\",\"repository\":\"github.com/o/r\",\"lineMatches\":[{\"line\":\"pub fn f() {}\"}],\"language\":\"Rust\"}]\n\n",
            "event: done\n",
            "data: {}\n\n",
        );
        let parsed = parse_sse_results(body).expect("valid SSE stream");
        assert_eq!(parsed.len(), 1);
        let card = convert_result(parsed.into_iter().next().unwrap()).unwrap();
        assert_eq!(card.title, "src/lib.rs - github.com/o/r");
        assert_eq!(card.snippet.as_deref(), Some("pub fn f() {}"));
    }

    #[test]
    fn parse_sse_accepts_explicit_empty_matches_event() {
        let body = "event: matches\ndata: []\n\nevent: done\ndata: {}\n\n";
        let parsed = parse_sse_results(body).expect("explicit empty matches");
        assert!(parsed.is_empty());
    }

    #[test]
    fn parse_sse_rejects_non_sse_body() {
        let error = parse_sse_results("{\"results\":[]}").expect_err("JSON is not SSE");
        match error {
            EngineError::ParseFailed { engine, reason } => {
                assert_eq!(engine, "sourcegraph");
                assert!(reason.contains("SSE"), "reason: {reason}");
            }
            other => panic!("expected ParseFailed, got: {other:?}"),
        }
    }

    #[test]
    fn parse_sse_rejects_malformed_matches_payload() {
        let error = parse_sse_results("event: matches\ndata: not-json\n\n")
            .expect_err("malformed matches data must fail");
        assert!(matches!(error, EngineError::ParseFailed { .. }));
    }

    #[tokio::test]
    async fn search_uses_sse_stream_endpoint_and_decodes_matches() {
        use httpmock::prelude::*;

        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/.api/search/stream")
                .query_param("q", "Router")
                .query_param("v", "V3")
                .query_param("display", "10")
                .header("Accept", "text/event-stream")
                .header("Authorization", "token test-token");
            then.status(200)
                .header("content-type", "text/event-stream")
                .body(concat!(
                    "event: matches\n",
                    "data: [{\"type\":\"content\",\"path\":\"src/lib.rs\",\"repository\":\"github.com/o/r\",\"lineMatches\":[{\"line\":\"pub fn f() {}\"}],\"language\":\"Rust\"}]\n\n",
                    "event: done\n",
                    "data: {}\n\n",
                ));
        });

        let client = crate::meta::engines::build_http_client(None).expect("test client");
        let results = search(
            &client,
            Some("test-token"),
            Some(&server.url("/.api/search")),
            "Router",
            10,
            Duration::from_secs(5),
        )
        .await
        .expect("SSE search should succeed");

        mock.assert_calls(1);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "src/lib.rs - github.com/o/r");
        assert_eq!(
            results[0].url,
            server.url("/github.com/o/r/-/blob/src/lib.rs")
        );
        assert_eq!(results[0].snippet.as_deref(), Some("pub fn f() {}"));
        match &results[0].metadata {
            ResultMetadata::CodeSearch(m) => {
                assert_eq!(m.matched_symbol.as_deref(), Some("f"));
            }
            other => panic!("expected CodeSearch metadata, got: {other:?}"),
        }
    }

    #[test]
    fn test_provider_descriptor_for_sourcegraph() {
        use crate::core::provider::built_in_provider_descriptor;

        let desc =
            built_in_provider_descriptor("sourcegraph", true, false, true, false, None, None)
                .unwrap();
        assert_eq!(desc.id, "sourcegraph");
        assert_eq!(desc.display_name, "Sourcegraph");
        assert_eq!(desc.kind, crate::core::provider::ProviderKind::ApiKey);
        assert!(desc.requires_api_key);
        assert!(desc.configured);
        assert!(desc.enabled);
        assert!(!desc.default);
        assert!(desc.capabilities.supports_code_search);
        assert!(desc.capabilities.supports_repo_indexing);
        assert!(desc.capabilities.supports_path_filter);
        assert!(desc.capabilities.supports_language_filter);
        assert!(!desc.capabilities.supports_structured_changelog);
    }
}
