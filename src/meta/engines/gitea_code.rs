//! Gitea/Forgejo code search; Gitea authenticates with `Authorization: token`, not `Bearer`.

use std::time::Duration;

use eggfetch_core::Client;
use serde::Deserialize;

use super::error::EngineError;
use super::models::{CodeSearchMetadata, ResultMetadata, SearchResult};

const ENGINE: &str = "gitea_code";
const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug, Deserialize)]
struct GiteaCodeSearchResponse {
    #[serde(default)]
    items: Vec<GiteaCodeItem>,
}

#[derive(Debug, Deserialize)]
struct GiteaCodeItem {
    #[allow(dead_code)]
    name: Option<String>,
    path: Option<String>,
    html_url: Option<String>,
    url: Option<String>,
    #[allow(dead_code)]
    language: Option<String>,
    repository: Option<GiteaRepo>,
}

#[derive(Debug, Deserialize)]
struct GiteaRepo {
    full_name: Option<String>,
    description: Option<String>,
}

pub async fn search(
    client: &Client,
    api_key: &str,
    base_url: Option<&str>,
    query: &str,
    max_results: usize,
    timeout: Duration,
) -> Result<Vec<SearchResult>, EngineError> {
    search_scoped(client, api_key, base_url, query, max_results, timeout, None).await
}

/// Search code and retain only results belonging to `repo_scope` when provided.
pub async fn search_scoped(
    client: &Client,
    api_key: &str,
    base_url: Option<&str>,
    query: &str,
    max_results: usize,
    timeout: Duration,
    repo_scope: Option<&super::request::RepoScope>,
) -> Result<Vec<SearchResult>, EngineError> {
    if max_results == 0 {
        return Ok(Vec::new());
    }

    let Some(base) = base_url.filter(|s| !s.is_empty()) else {
        return Err(EngineError::NetworkError {
            engine: ENGINE,
            reason: "base_url is required for gitea_code (no default)".to_string(),
        });
    };

    let url = format!("{base}/api/v1/search/code");
    let limit = max_results.clamp(1, 50);

    let limit = limit.to_string();
    let authorization = format!("token {api_key}");
    let query_params = [("q", query), ("limit", limit.as_str())];
    let headers = [("Authorization", authorization.as_str())];
    let parsed: GiteaCodeSearchResponse = super::get_json_bounded(
        client,
        ENGINE,
        url.as_str(),
        &query_params,
        &headers,
        MAX_BODY_BYTES,
        timeout,
    )
    .await?;

    let items = match repo_scope {
        Some(scope) => parsed
            .items
            .into_iter()
            .filter(|item| item_matches_scope(item, base, scope))
            .collect(),
        None => parsed.items,
    };
    Ok(convert(items, base, max_results))
}

fn item_owner_repo(item: &GiteaCodeItem, base_url: &str) -> Option<(String, String)> {
    if let Some((owner, repo)) = item
        .repository
        .as_ref()
        .and_then(|r| r.full_name.as_deref())
        .and_then(|full_name| full_name.split_once('/'))
        .filter(|(owner, repo)| !owner.is_empty() && !repo.is_empty())
    {
        return Some((owner.to_string(), repo.to_string()));
    }
    let raw_url = item
        .html_url
        .as_deref()
        .filter(|url| !url.is_empty())
        .or_else(|| item.url.as_deref().filter(|url| !url.is_empty()))?;
    let absolute = if super::is_http_url(raw_url) {
        raw_url.to_string()
    } else {
        format!("{base_url}{raw_url}")
    };
    let parsed = url::Url::parse(&absolute).ok()?;
    let mut segments = parsed
        .path()
        .trim_start_matches('/')
        .trim_end_matches('/')
        .split('/');
    let owner = segments.next()?;
    let repo = segments.next()?;
    if owner.is_empty() || repo.is_empty() {
        return None;
    }
    Some((owner.to_string(), repo.to_string()))
}

fn item_matches_scope(
    item: &GiteaCodeItem,
    base_url: &str,
    scope: &super::request::RepoScope,
) -> bool {
    item_owner_repo(item, base_url).is_some_and(|(owner, repo)| {
        owner.eq_ignore_ascii_case(&scope.owner) && repo.eq_ignore_ascii_case(&scope.repo)
    })
}

fn convert(items: Vec<GiteaCodeItem>, base_url: &str, max_results: usize) -> Vec<SearchResult> {
    let mut out = Vec::with_capacity(max_results.min(items.len()));
    for item in items {
        if out.len() >= max_results {
            break;
        }
        let Some(path) = item.path.as_deref().filter(|path| !path.is_empty()) else {
            continue;
        };
        let raw_url = item
            .html_url
            .as_deref()
            .filter(|url| !url.is_empty())
            .or_else(|| item.url.as_deref().filter(|url| !url.is_empty()));
        let Some(raw_url) = raw_url else {
            continue;
        };

        let url = if super::is_http_url(raw_url) {
            raw_url.to_string()
        } else {
            format!("{base_url}{raw_url}")
        };

        let title = build_title(path, item.repository.as_ref());

        let snippet = item
            .repository
            .as_ref()
            .and_then(|r| r.description.as_deref())
            .map(crate::core::sanitize::normalize_whitespace)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let metadata = ResultMetadata::CodeSearch(CodeSearchMetadata {
            matched_symbol: None,
            text_fragment: snippet.clone(),
        });

        out.push(SearchResult {
            title,
            url,
            snippet,
            source_engine: ENGINE.to_string(),
            excerpts: Vec::new(),
            published_at: None,
            metadata,
        });
    }
    out
}

fn build_title(path: &str, repo: Option<&GiteaRepo>) -> String {
    let repo_name = repo
        .and_then(|r| r.full_name.as_deref())
        .unwrap_or("unknown");
    format!("{path} - {repo_name}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> GiteaCodeSearchResponse {
        serde_json::from_str(json).expect("valid Gitea code search fixture")
    }

    fn item(
        path: Option<&str>,
        html_url: Option<&str>,
        url: Option<&str>,
        description: Option<&str>,
    ) -> GiteaCodeItem {
        GiteaCodeItem {
            name: None,
            path: path.map(str::to_string),
            html_url: html_url.map(str::to_string),
            url: url.map(str::to_string),
            language: Some("Rust".to_string()),
            repository: Some(GiteaRepo {
                full_name: Some("owner/repo".to_string()),
                description: description.map(str::to_string),
            }),
        }
    }

    #[test]
    fn test_convert_extracts_results() {
        let response = parse(
            r#"{"items":[{"name":"lib.rs","path":"src/lib.rs","html_url":"https://gitea.example.com/owner/repo/src/branch/main/src/lib.rs","language":"Rust","repository":{"full_name":"owner/repo","description":"A test repo"}},{"name":"main.rs","path":"src/main.rs","html_url":"https://gitea.example.com/owner/repo/src/branch/main/src/main.rs","repository":{"full_name":"owner/repo"}}]}"#,
        );
        let out = convert(response.items, "https://gitea.example.com", 10);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].title, "src/lib.rs - owner/repo");
        assert_eq!(
            out[0].url,
            "https://gitea.example.com/owner/repo/src/branch/main/src/lib.rs"
        );
        assert_eq!(out[0].snippet.as_deref(), Some("A test repo"));
        assert_eq!(out[0].source_engine, "gitea_code");
        match &out[0].metadata {
            ResultMetadata::CodeSearch(m) => {
                assert_eq!(m.text_fragment.as_deref(), Some("A test repo"));
            }
            other => panic!("expected CodeSearch metadata, got: {other:?}"),
        }
        assert_eq!(out[1].title, "src/main.rs - owner/repo");
        assert!(out[1].snippet.is_none());
    }

    #[test]
    fn test_convert_skips_missing_path() {
        let response = parse(
            r#"{"items":[{"path":null,"html_url":"/owner/repo/src/branch/main/lib.rs","repository":{"full_name":"owner/repo"}}]}"#,
        );
        assert!(convert(response.items, "https://gitea.example.com", 10).is_empty());
    }

    #[test]
    fn test_convert_skips_missing_or_empty_urls() {
        let response = parse(
            r#"{"items":[{"path":"src/lib.rs","repository":{"full_name":"owner/repo"}},{"path":"src/lib.rs","html_url":"","url":"","repository":{"full_name":"owner/repo"}}]}"#,
        );
        assert!(convert(response.items, "https://gitea.example.com", 10).is_empty());
    }

    #[test]
    fn test_convert_prepends_base_url_to_relative_url() {
        let response = parse(
            r#"{"items":[{"path":"src/lib.rs","html_url":"/owner/repo/src/branch/main/src/lib.rs","repository":{"full_name":"owner/repo"}}]}"#,
        );
        let out = convert(response.items, "https://gitea.example.com", 10);
        assert_eq!(
            out[0].url,
            "https://gitea.example.com/owner/repo/src/branch/main/src/lib.rs"
        );
    }

    #[test]
    fn test_convert_prefers_html_url_and_accepts_legacy_url() {
        let response = GiteaCodeSearchResponse {
            items: vec![
                item(
                    Some("src/lib.rs"),
                    Some("https://gitea.example.com/owner/repo/src/branch/main/src/lib.rs"),
                    Some("/legacy"),
                    None,
                ),
                item(
                    Some("src/main.rs"),
                    None,
                    Some("/owner/repo/raw/main.rs"),
                    None,
                ),
            ],
        };
        let out = convert(response.items, "https://gitea.example.com", 10);
        assert_eq!(
            out[0].url,
            "https://gitea.example.com/owner/repo/src/branch/main/src/lib.rs"
        );
        assert_eq!(
            out[1].url,
            "https://gitea.example.com/owner/repo/raw/main.rs"
        );
    }

    #[test]
    fn test_convert_drops_empty_snippet() {
        let response = GiteaCodeSearchResponse {
            items: vec![item(
                Some("src/lib.rs"),
                Some("https://gitea.example.com/owner/repo/src/branch/main/src/lib.rs"),
                None,
                Some(""),
            )],
        };
        let out = convert(response.items, "https://gitea.example.com", 10);
        assert_eq!(out.len(), 1);
        assert!(out[0].snippet.is_none());
    }

    #[test]
    fn test_convert_respects_max_results() {
        let response = GiteaCodeSearchResponse {
            items: (0..3)
                .map(|i| {
                    item(
                        Some(&format!("src/f{i}.rs")),
                        Some(&format!(
                            "https://gitea.example.com/owner/repo/src/branch/main/src/f{i}.rs"
                        )),
                        None,
                        None,
                    )
                })
                .collect(),
        };
        let out = convert(response.items, "https://gitea.example.com", 2);
        assert_eq!(out.len(), 2);
    }

    #[test]
    fn test_build_title_with_path_and_repo() {
        let repo = GiteaRepo {
            full_name: Some("owner/repo".to_string()),
            description: None,
        };
        assert_eq!(
            build_title("src/lib.rs", Some(&repo)),
            "src/lib.rs - owner/repo"
        );
    }

    #[test]
    fn test_build_title_fallback_when_no_repo() {
        assert_eq!(build_title("lib.rs", None), "lib.rs - unknown");
    }

    use crate::meta::engines::error::EngineError;

    #[tokio::test]
    async fn test_timeout() {
        use httpmock::prelude::*;

        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/api/v1/search/code");
            then.status(200)
                .header("content-type", "application/json")
                .delay(std::time::Duration::from_secs(10))
                .body(r#"{"items":[]}"#);
        });

        let client = crate::meta::engines::build_http_client(None).expect("test client");
        let err = search(
            &client,
            "test-token",
            Some(&server.url("")),
            "rust",
            10,
            Duration::from_millis(50),
        )
        .await
        .expect_err("should fail with timeout");

        match err {
            EngineError::Timeout { engine } => {
                assert_eq!(engine, "gitea_code");
            }
            other => panic!("expected Timeout, got: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_empty_base_url_returns_error() {
        let client = crate::meta::engines::build_http_client(None).expect("test client");
        let err = search(
            &client,
            "test-token",
            None,
            "rust",
            10,
            Duration::from_secs(5),
        )
        .await
        .expect_err("should fail with missing base_url");

        match err {
            EngineError::NetworkError { engine, reason } => {
                assert_eq!(engine, "gitea_code");
                assert!(reason.contains("base_url is required"), "reason: {reason}");
            }
            other => panic!("expected NetworkError, got: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_empty_string_base_url_returns_error() {
        let client = crate::meta::engines::build_http_client(None).expect("test client");
        let err = search(
            &client,
            "test-token",
            Some(""),
            "rust",
            10,
            Duration::from_secs(5),
        )
        .await
        .expect_err("should fail with empty base_url");

        match err {
            EngineError::NetworkError { engine, reason } => {
                assert_eq!(engine, "gitea_code");
                assert!(reason.contains("base_url is required"), "reason: {reason}");
            }
            other => panic!("expected NetworkError, got: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_search_scoped_filters_results_to_repository() {
        use httpmock::prelude::*;

        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET)
                .path("/api/v1/search/code")
                .query_param("q", "router");
            then.status(200)
                .header("content-type", "application/json")
                .body(
                    r#"{"items":[
                        {"path":"a.rs","html_url":"https://gitea.example.com/owner/repo/src/branch/main/a.rs","repository":{"full_name":"owner/repo"}},
                        {"path":"b.rs","html_url":"https://gitea.example.com/OWNER/REPO/src/branch/main/b.rs","repository":{"full_name":"OWNER/REPO"}},
                        {"path":"c.rs","html_url":"https://gitea.example.com/owner/repo/src/branch/main/c.rs","repository":{"full_name":"other/repo"}},
                        {"path":"d.rs","html_url":"https://gitea.example.com/owner/repo/src/branch/main/d.rs"},
                        {"path":"e.rs","html_url":"/owner/repo/src/branch/main/e.rs"},
                        {"path":"f.rs","html_url":"/other/repo/src/branch/main/f.rs"},
                        {"path":"g.rs","html_url":"/owner/src/branch/main/g.rs"}
                    ]}"#,
                );
        });
        let client = crate::meta::engines::build_http_client(None).expect("test client");
        let scope = crate::meta::engines::request::RepoScope::new("owner", "repo").expect("scope");
        let results = search_scoped(
            &client,
            "test-token",
            Some(&server.url("")),
            "router",
            10,
            Duration::from_secs(5),
            Some(&scope),
        )
        .await
        .expect("scoped search succeeds");
        let paths: Vec<&str> = results
            .iter()
            .map(|r| r.title.split(" - ").next().unwrap_or(""))
            .collect();
        assert_eq!(paths, vec!["a.rs", "b.rs", "d.rs", "e.rs"]);
    }

    #[test]
    fn test_provider_descriptor_for_gitea_code() {
        use crate::core::provider::built_in_provider_descriptor;

        let desc = built_in_provider_descriptor("gitea_code", true, false, true, false, None, None)
            .unwrap();
        assert_eq!(desc.id, "gitea_code");
        assert_eq!(desc.display_name, "Gitea/Forgejo Code Search");
        assert_eq!(desc.kind, crate::core::provider::ProviderKind::ApiKey);
        assert!(desc.requires_api_key);
        assert!(desc.configured);
        assert!(desc.enabled);
        assert!(!desc.default);
        assert!(desc.capabilities.supports_code_search);
        assert!(!desc.capabilities.supports_repo_filter);
        assert!(!desc.capabilities.supports_path_filter);
    }

    #[test]
    fn test_provider_descriptor_gitea_code_unconfigured_when_disabled() {
        use crate::core::provider::built_in_provider_descriptor;

        let desc =
            built_in_provider_descriptor("gitea_code", false, false, true, false, None, None)
                .unwrap();
        assert!(!desc.configured);
        assert!(!desc.enabled);
    }
}
