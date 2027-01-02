//! Gitea/Forgejo Issues Search API provider; Gitea uses `Authorization: token`, not `Bearer`.

use std::time::Duration;

use eggfetch_core::Client;
use serde::Deserialize;

use super::error::EngineError;
use super::models::{ResultMetadata, SearchResult};
use super::truncate_body;
use crate::core::code_metadata::CodeHost;
use crate::core::source_card::IssueMetadata;

const ENGINE: &str = "gitea_issues";
const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;
const SNIPPET_MAX_CHARS: usize = 500;

#[derive(Debug, Deserialize)]
struct GiteaIssueItem {
    number: Option<u64>,
    title: Option<String>,
    html_url: Option<String>,
    body: Option<String>,
    state: Option<String>,
    #[serde(default)]
    labels: Vec<GiteaLabel>,
    created_at: Option<String>,
    updated_at: Option<String>,
    closed_at: Option<String>,
    repository: Option<GiteaRepo>,
    pull_request: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct GiteaLabel {
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GiteaRepo {
    full_name: Option<String>,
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

/// Search issues and retain only results belonging to `repo_scope` when provided.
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
            reason: "base_url is required for gitea_issues (no default)".to_string(),
        });
    };

    let url = format!("{base}/api/v1/repos/issues/search");
    let limit = max_results.clamp(1, 50);

    let limit = limit.to_string();
    let authorization = format!("token {api_key}");
    let query_params = [("q", query), ("limit", limit.as_str())];
    let headers = [("Authorization", authorization.as_str())];
    let parsed: Vec<GiteaIssueItem> = super::get_json_bounded(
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
            .into_iter()
            .filter(|item| item_matches_scope(item, base, scope))
            .collect(),
        None => parsed,
    };
    Ok(convert(items, max_results))
}

fn item_owner_repo(item: &GiteaIssueItem, base_url: &str) -> Option<(String, String)> {
    if let Some((owner, repo)) = item
        .repository
        .as_ref()
        .and_then(|r| r.full_name.as_deref())
        .and_then(|full_name| full_name.split_once('/'))
        .filter(|(owner, repo)| !owner.is_empty() && !repo.is_empty())
    {
        return Some((owner.to_string(), repo.to_string()));
    }
    let raw_url = item.html_url.as_deref().filter(|url| !url.is_empty())?;
    let absolute = if super::is_http_url(raw_url) {
        raw_url.to_string()
    } else {
        format!("{base_url}{raw_url}")
    };
    parse_owner_repo(&absolute)
}

fn item_matches_scope(
    item: &GiteaIssueItem,
    base_url: &str,
    scope: &super::request::RepoScope,
) -> bool {
    item_owner_repo(item, base_url).is_some_and(|(owner, repo)| {
        owner.eq_ignore_ascii_case(&scope.owner) && repo.eq_ignore_ascii_case(&scope.repo)
    })
}

fn parse_owner_repo(html_url: &str) -> Option<(String, String)> {
    let parsed = url::Url::parse(html_url).ok()?;
    let segments: Vec<&str> = parsed
        .path()
        .trim_start_matches('/')
        .trim_end_matches('/')
        .split('/')
        .collect();
    if segments.len() >= 2 {
        Some((segments[0].to_string(), segments[1].to_string()))
    } else {
        None
    }
}

fn owner_repo(item: &GiteaIssueItem) -> (Option<String>, Option<String>) {
    if let Some((owner, repo)) = item
        .repository
        .as_ref()
        .and_then(|r| r.full_name.as_deref())
        .and_then(|full_name| full_name.split_once('/'))
    {
        return (Some(owner.to_string()), Some(repo.to_string()));
    }
    match item.html_url.as_deref().and_then(parse_owner_repo) {
        Some((owner, repo)) => (Some(owner), Some(repo)),
        None => (None, None),
    }
}

fn convert(items: Vec<GiteaIssueItem>, max_results: usize) -> Vec<SearchResult> {
    let mut out = Vec::with_capacity(max_results.min(items.len()));
    for item in items {
        if out.len() >= max_results {
            break;
        }
        let Some(title) = item.title.as_deref().filter(|title| !title.is_empty()) else {
            continue;
        };
        let Some(raw_url) = item.html_url.as_deref().filter(|url| !url.is_empty()) else {
            continue;
        };
        if !super::is_http_url(raw_url) {
            continue;
        }

        let snippet = item
            .body
            .as_deref()
            .map(|b| truncate_body(b, SNIPPET_MAX_CHARS))
            .map(|s| crate::core::sanitize::normalize_whitespace(&s))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let (owner, repo) = owner_repo(&item);
        let labels: Vec<String> = item
            .labels
            .iter()
            .filter_map(|label| label.name.clone())
            .collect();
        let is_pull_request = item.pull_request.is_some();

        let metadata = ResultMetadata::Issue(IssueMetadata {
            host: Some(CodeHost::Unknown),
            owner,
            repo,
            number: item.number,
            state: item.state.clone(),
            is_pull_request: Some(is_pull_request),
            labels,
            created_at: item.created_at.clone(),
            updated_at: item.updated_at.clone(),
            closed_at: item.closed_at.clone(),
        });

        out.push(SearchResult {
            title: title.to_string(),
            url: raw_url.to_string(),
            snippet,
            source_engine: ENGINE.to_string(),
            excerpts: Vec::new(),
            published_at: None,
            metadata,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> Vec<GiteaIssueItem> {
        serde_json::from_str(json).expect("valid Gitea issue fixture")
    }

    #[test]
    fn test_convert_extracts_issues() {
        let items = parse(
            r#"[{"number":42,"title":"Bug in parser","html_url":"https://gitea.example.com/owner/repo/issues/42","body":"Parser crashes on empty input","state":"open","labels":[{"name":"bug"}],"created_at":"2024-01-15T10:30:00Z","updated_at":"2024-01-20T14:22:00Z","closed_at":null,"repository":{"full_name":"owner/repo"}},{"number":43,"title":"Add feature X","html_url":"https://gitea.example.com/owner/repo/issues/43","body":null,"state":"closed","labels":[{"name":"enhancement"}],"repository":{"full_name":"owner/repo"}}]"#,
        );
        let out = convert(items, 10);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].title, "Bug in parser");
        assert_eq!(out[0].url, "https://gitea.example.com/owner/repo/issues/42");
        assert_eq!(
            out[0].snippet.as_deref(),
            Some("Parser crashes on empty input")
        );
        assert_eq!(out[0].source_engine, "gitea_issues");
        match &out[0].metadata {
            ResultMetadata::Issue(m) => {
                assert_eq!(m.host, Some(CodeHost::Unknown));
                assert_eq!(m.owner.as_deref(), Some("owner"));
                assert_eq!(m.repo.as_deref(), Some("repo"));
                assert_eq!(m.number, Some(42));
                assert_eq!(m.state.as_deref(), Some("open"));
                assert_eq!(m.labels, vec!["bug"]);
                assert_eq!(m.is_pull_request, Some(false));
                assert!(m.closed_at.is_none());
            }
            other => panic!("expected Issue metadata, got: {other:?}"),
        }
        assert_eq!(out[1].title, "Add feature X");
        match &out[1].metadata {
            ResultMetadata::Issue(m) => {
                assert_eq!(m.number, Some(43));
                assert_eq!(m.labels, vec!["enhancement"]);
            }
            other => panic!("expected Issue metadata, got: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_search_scoped_filters_issues_to_repository() {
        use httpmock::prelude::*;

        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET)
                .path("/api/v1/repos/issues/search")
                .query_param("q", "parser");
            then.status(200)
                .header("content-type", "application/json")
                .body(
                    r#"[
                        {"number":1,"title":"Keep full name","html_url":"https://gitea.example.com/owner/repo/issues/1","repository":{"full_name":"owner/repo"}},
                        {"number":2,"title":"Keep case insensitive","html_url":"https://gitea.example.com/OWNER/REPO/issues/2","repository":{"full_name":"OWNER/REPO"}},
                        {"number":3,"title":"Reject mismatched full name","html_url":"https://gitea.example.com/owner/repo/issues/3","repository":{"full_name":"other/repo"}},
                        {"number":4,"title":"Keep from URL","html_url":"https://gitea.example.com/owner/repo/issues/4"},
                        {"number":6,"title":"Reject other URL","html_url":"https://gitea.example.com/other/repo/issues/6"},
                        {"number":7,"title":"Reject unresolved URL","html_url":"https://gitea.example.com/owner/issues/7"}
                    ]"#,
                );
        });
        let client = crate::meta::engines::build_http_client(None).expect("test client");
        let scope = crate::meta::engines::request::RepoScope::new("owner", "repo").expect("scope");
        let results = search_scoped(
            &client,
            "test-token",
            Some(&server.url("")),
            "parser",
            10,
            Duration::from_secs(5),
            Some(&scope),
        )
        .await
        .expect("scoped search succeeds");
        let titles: Vec<&str> = results.iter().map(|r| r.title.as_str()).collect();
        assert_eq!(
            titles,
            vec!["Keep full name", "Keep case insensitive", "Keep from URL"]
        );
    }

    #[test]
    fn test_scope_filter_resolves_relative_item_urls() {
        let items = parse(
            r#"[{"number":5,"title":"Relative","html_url":"/owner/repo/issues/5","state":"open","labels":[]},{"number":6,"title":"Other","html_url":"/other/repo/issues/6","state":"open","labels":[]}]"#,
        );
        let scope = crate::meta::engines::request::RepoScope::new("owner", "repo").expect("scope");
        assert!(item_matches_scope(
            &items[0],
            "https://gitea.example.com",
            &scope
        ));
        assert!(!item_matches_scope(
            &items[1],
            "https://gitea.example.com",
            &scope
        ));
    }

    #[test]
    fn test_convert_derives_owner_repo_from_html_url_when_repository_missing() {
        let items = parse(
            r#"[{"number":7,"title":"Fallback","html_url":"https://gitea.example.com/owner/repo/issues/7","state":"open","labels":[]}]"#,
        );
        let out = convert(items, 10);
        assert_eq!(out.len(), 1);
        match &out[0].metadata {
            ResultMetadata::Issue(m) => {
                assert_eq!(m.owner.as_deref(), Some("owner"));
                assert_eq!(m.repo.as_deref(), Some("repo"));
                assert_eq!(m.number, Some(7));
            }
            other => panic!("expected Issue metadata, got: {other:?}"),
        }
    }

    #[test]
    fn test_convert_marks_pull_request_from_pull_request_field() {
        let items = parse(
            r#"[{"number":8,"title":"Refactor","html_url":"https://gitea.example.com/owner/repo/pulls/8","state":"open","labels":[],"pull_request":{"merged":false},"repository":{"full_name":"owner/repo"}}]"#,
        );
        let out = convert(items, 10);
        assert_eq!(out.len(), 1);
        match &out[0].metadata {
            ResultMetadata::Issue(m) => {
                assert_eq!(m.is_pull_request, Some(true));
                assert_eq!(m.number, Some(8));
            }
            other => panic!("expected Issue metadata, got: {other:?}"),
        }
    }

    #[test]
    fn test_convert_skips_non_object_labels_safely() {
        let items = parse(
            r#"[{"number":9,"title":"Labels","html_url":"https://gitea.example.com/owner/repo/issues/9","state":"open","labels":[{"name":"bug"},{}],"repository":{"full_name":"owner/repo"}}]"#,
        );
        let out = convert(items, 10);
        assert_eq!(out.len(), 1);
        match &out[0].metadata {
            ResultMetadata::Issue(m) => assert_eq!(m.labels, vec!["bug"]),
            other => panic!("expected Issue metadata, got: {other:?}"),
        }
    }

    #[test]
    fn test_convert_skips_missing_and_empty_title() {
        let items = parse(
            r#"[{"number":1,"html_url":"https://gitea.example.com/test/repo/issues/1","labels":[]},{"number":2,"title":"","html_url":"https://gitea.example.com/test/repo/issues/2","labels":[]}]"#,
        );
        assert!(convert(items, 10).is_empty());
    }

    #[test]
    fn test_convert_skips_missing_and_non_http_url() {
        let items = parse(
            r#"[{"number":1,"title":"Missing URL","labels":[]},{"number":2,"title":"Relative","html_url":"/test/repo/issues/2","labels":[]}]"#,
        );
        assert!(convert(items, 10).is_empty());
    }

    #[test]
    fn test_convert_drops_empty_snippet() {
        let items = parse(
            r#"[{"number":1,"title":"Title","html_url":"https://gitea.example.com/test/repo/issues/1","body":"","state":"open","labels":[]}]"#,
        );
        let out = convert(items, 10);
        assert_eq!(out.len(), 1);
        assert!(out[0].snippet.is_none());
    }

    #[test]
    fn test_convert_respects_max_results() {
        let items = parse(
            r#"[{"number":1,"title":"One","html_url":"https://gitea.example.com/test/repo/issues/1","labels":[]},{"number":2,"title":"Two","html_url":"https://gitea.example.com/test/repo/issues/2","labels":[]}]"#,
        );
        let out = convert(items, 1);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].title, "One");
    }

    use crate::meta::engines::error::EngineError;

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
                assert_eq!(engine, "gitea_issues");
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
                assert_eq!(engine, "gitea_issues");
                assert!(reason.contains("base_url is required"), "reason: {reason}");
            }
            other => panic!("expected NetworkError, got: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_timeout() {
        use httpmock::prelude::*;

        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/api/v1/repos/issues/search");
            then.status(200)
                .header("content-type", "application/json")
                .delay(std::time::Duration::from_secs(10))
                .body("[]");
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
                assert_eq!(engine, "gitea_issues");
            }
            other => panic!("expected Timeout, got: {other:?}"),
        }
    }

    #[test]
    fn test_provider_descriptor_for_gitea_issues() {
        use crate::core::provider::built_in_provider_descriptor;

        let desc =
            built_in_provider_descriptor("gitea_issues", true, false, true, false, None, None)
                .unwrap();
        assert_eq!(desc.id, "gitea_issues");
        assert_eq!(desc.display_name, "Gitea/Forgejo Issues");
        assert_eq!(desc.kind, crate::core::provider::ProviderKind::ApiKey);
        assert!(desc.requires_api_key);
        assert!(desc.configured);
        assert!(desc.enabled);
        assert!(!desc.default);
        assert!(desc.capabilities.supports_issue_search);
        assert!(desc.capabilities.supports_result_timestamps);
        assert!(!desc.capabilities.supports_code_search);
        assert!(!desc.capabilities.supports_release_search);
    }
}
