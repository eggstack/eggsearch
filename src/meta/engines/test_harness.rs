//! Test-only parse entry point for the captured-fixture conformance suite.

use super::*;

/// Parse captured provider HTML by scraper ID; unsupported IDs return [`EngineError::Unsupported`].
/// The request query determines whether a result-container-free body is recognized as that engine's page.
pub fn parse_html(
    provider_id: &str,
    html: &str,
    query: &str,
    max_results: usize,
) -> Result<Vec<SearchResult>, EngineError> {
    match provider_id {
        "brave" => brave::parse(html, query, max_results),
        "duckduckgo" => duckduckgo::parse(html, query, max_results),
        "mojeek" => mojeek::parse(html, query, max_results),
        "startpage" => startpage::parse(html, query, max_results),
        "yahoo" => yahoo::parse(html, query, max_results),
        other => Err(EngineError::Unsupported {
            engine: "test_harness",
            reason: format!("unknown HTML scraper '{other}'"),
        }),
    }
}
