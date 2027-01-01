use std::time::Duration;

use eggfetch_core::Client;
use scraper::Html;

use super::error::EngineError;
use super::models::SearchResult;
use super::{PageMarker, ScrapeShape};

const ENGINE: &str = "duckduckgo";
const DDG_URL: &str = "https://html.duckduckgo.com/html/";
const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;

const SHAPE: ScrapeShape = ScrapeShape {
    result_container: "div.result",
    empty_markers: &[
        PageMarker::Selector("div.no-results"),
        PageMarker::Text("No results."),
    ],
    blocked_markers: &[
        PageMarker::Selector("#challenge-form"),
        PageMarker::Selector("div.anomaly-modal"),
        PageMarker::Text("Unfortunately, bots use DuckDuckGo too."),
    ],
};

pub async fn search(
    client: &Client,
    query: &str,
    max_results: usize,
    timeout: Duration,
) -> Result<Vec<SearchResult>, EngineError> {
    search_at(client, DDG_URL, query, max_results, timeout).await
}

async fn search_at(
    client: &Client,
    url: &str,
    query: &str,
    max_results: usize,
    timeout: Duration,
) -> Result<Vec<SearchResult>, EngineError> {
    let resp = client
        .get(url)
        .map_err(|e| EngineError::Http {
            engine: ENGINE,
            source: e,
        })?
        .query("q", query)
        .timeout(super::engine_timeout(timeout))
        .send()
        .await
        .map_err(|e| super::map_request_error(ENGINE, e))?;
    let body = super::read_search_body(resp, ENGINE, &SHAPE, MAX_BODY_BYTES, &[]).await?;
    parse(&body, query, max_results)
}

pub(super) fn parse(
    html: &str,
    query: &str,
    max_results: usize,
) -> Result<Vec<SearchResult>, EngineError> {
    let document = Html::parse_document(html);

    let result_sel = super::sel(ENGINE, SHAPE.result_container)?;
    let title_sel = super::sel(ENGINE, "a.result__a")?;
    let snippet_sel = super::sel(ENGINE, "a.result__snippet")?;

    let mut results = Vec::new();

    for element in document.select(&result_sel) {
        if results.len() >= max_results {
            break;
        }

        if element.value().classes().any(|class| class == "result--ad") {
            continue;
        }

        let Some(title_el) = element.select(&title_sel).next() else {
            continue;
        };

        let title = title_el.text().collect::<String>().trim().to_string();
        if title.is_empty() {
            continue;
        }

        let href = title_el.value().attr("href").unwrap_or("");
        let Some(url) = extract_destination_url(href) else {
            continue;
        };
        if url.is_empty() {
            continue;
        }

        let snippet = element
            .select(&snippet_sel)
            .next()
            .map(|el| el.text().collect::<String>().trim().to_string())
            .filter(|s| !s.is_empty());

        results.push(SearchResult {
            title,
            url,
            snippet,
            source_engine: ENGINE.to_string(),
            excerpts: Vec::new(),
            published_at: None,
            metadata: Default::default(),
        });
    }

    super::finalize_scrape(ENGINE, &document, &SHAPE, results, query)
}

fn extract_destination_url(href: &str) -> Option<String> {
    let full = format!("https://html.duckduckgo.com{href}");
    let parsed = url::Url::parse(&full).ok()?;
    parsed
        .query_pairs()
        .find(|(k, _)| k == "uddg")
        .map(|(_, v)| v.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_destination_url() {
        let href = "/l/?uddg=https%3A%2F%2Fwww.rust-lang.org%2F&rut=abc123";
        assert_eq!(
            extract_destination_url(href),
            Some("https://www.rust-lang.org/".to_string())
        );
    }

    #[test]
    fn test_parse_extracts_results() {
        let html = r#"
            <div class="result">
                <a class="result__a" href="/l/?uddg=https%3A%2F%2Fexample.com">Example Site</a>
                <a class="result__snippet">An example website for testing.</a>
            </div>
            <div class="result">
                <a class="result__a" href="/l/?uddg=https%3A%2F%2Frust-lang.org">Rust</a>
                <a class="result__snippet">Systems programming language.</a>
            </div>
        "#;

        let results = parse(html, "rust", 10).unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].title, "Example Site");
        assert_eq!(results[0].url, "https://example.com");
        assert_eq!(results[1].url, "https://rust-lang.org");
        assert!(results[0].snippet.is_some());
    }

    #[test]
    fn test_parse_respects_max_results() {
        let result_html = r#"<div class="result"><a class="result__a" href="/l/?uddg=https%3A%2F%2Fexample.com">T</a></div>"#;
        let html = result_html.repeat(5);
        let results = parse(&html, "rust", 2).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_parse_skips_missing_snippet() {
        let html = r#"
            <div class="result">
                <a class="result__a" href="/l/?uddg=https%3A%2F%2Fexample.com">Title</a>
            </div>
        "#;
        let results = parse(html, "rust", 10).unwrap();
        assert_eq!(results.len(), 1);
        assert!(results[0].snippet.is_none());
    }

    #[test]
    fn test_parse_skips_invalid_url() {
        let html = r#"
            <div class="result">
                <a class="result__a" href="/relative/path">Title</a>
                <a class="result__snippet">Snippet text.</a>
            </div>
            <div class="result">
                <a class="result__a" href="/l/?uddg=https%3A%2F%2Fvalid.com">Valid</a>
                <a class="result__snippet">Valid snippet.</a>
            </div>
        "#;
        let results = parse(html, "rust", 10).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].url, "https://valid.com");
    }

    #[tokio::test]
    async fn test_search_classifies_rate_limit_with_retry_after() {
        use httpmock::prelude::*;

        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/html/");
            then.status(429)
                .header("retry-after", "5")
                .body("slow down");
        });
        let client = crate::meta::engines::build_http_client(None).expect("test client");
        let err = search_at(
            &client,
            &server.url("/html/"),
            "rust",
            10,
            Duration::from_secs(5),
        )
        .await
        .expect_err("429 must be classified");
        match err {
            EngineError::RateLimited {
                engine,
                retry_after_ms,
            } => {
                assert_eq!(engine, "duckduckgo");
                assert_eq!(retry_after_ms, Some(5_000));
            }
            other => panic!("expected RateLimited, got: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_search_classifies_challenge_page_as_blocked() {
        use httpmock::prelude::*;

        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/html/");
            then.status(403)
                .body(r#"<html><body><form id="challenge-form"></form></body></html>"#);
        });
        let client = crate::meta::engines::build_http_client(None).expect("test client");
        let err = search_at(
            &client,
            &server.url("/html/"),
            "rust",
            10,
            Duration::from_secs(5),
        )
        .await
        .expect_err("403 challenge must be classified");
        match err {
            EngineError::Blocked { engine, reason } => {
                assert_eq!(engine, "duckduckgo");
                assert!(
                    reason.contains("challenge page detected"),
                    "reason: {reason}"
                );
            }
            other => panic!("expected Blocked, got: {other:?}"),
        }
    }

    #[test]
    fn test_parse_skips_sponsored_results() {
        let html = r#"
            <div class="result results_links results_links_deep result--ad ">
                <h2 class="result__title">
                    <a rel="nofollow" class="result__a" href="//duckduckgo.com/l/?uddg=https%3A%2F%2Fduckduckgo.com%2Fy.js%3Fad_domain%3Dexample.com">Sponsored</a>
                </h2>
                <a class="result__snippet">Paid placement.</a>
            </div>
            <div class="result results_links results_links_deep web-result">
                <h2 class="result__title">
                    <a class="result__a" href="/l/?uddg=https%3A%2F%2Forganic.com">Organic</a>
                </h2>
                <a class="result__snippet">Editorial result.</a>
            </div>
        "#;
        let results = parse(html, "rust", 10).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].url, "https://organic.com");
    }
}
