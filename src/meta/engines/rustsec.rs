use std::sync::LazyLock;
use std::time::Duration;

use eggfetch_core::Client;
use regex::Regex;

use super::error::EngineError;
use super::models::{ResultMetadata, SearchResult};
use crate::core::security::{VulnerabilityMetadata, VulnerabilitySource};

static RUSTSEC_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(RUSTSEC-\d{4}-\d{4,})\b").unwrap());

const ENGINE: &str = "rustsec";
const DEFAULT_BASE_URL: &str = "https://api.osv.dev/v1";
const MAX_BODY_BYTES: usize = 5 * 1024 * 1024;

pub struct RustSecEngine {
    pub client: Client,
}

fn parse_query_type(query: &str) -> QueryType {
    if let Some(cap) = RUSTSEC_RE.captures(query) {
        return QueryType::ById(cap[1].to_uppercase());
    }
    QueryType::ByKeyword(query.to_string())
}

enum QueryType {
    ById(String),
    ByKeyword(String),
}

impl super::SearchEngine for RustSecEngine {
    fn name(&self) -> &'static str {
        ENGINE
    }

    fn advisory_capabilities(&self) -> super::AdvisoryCapabilities {
        super::AdvisoryCapabilities {
            lookup_by_id: true,
            query_by_package: false,
        }
    }

    fn search<'a>(
        &'a self,
        request: &'a super::EngineSearchRequest,
    ) -> super::BoxFuture<'a, Result<Vec<SearchResult>, EngineError>> {
        Box::pin(async move {
            if request.max_results == 0 {
                return Ok(Vec::new());
            }
            match parse_query_type(&request.query) {
                QueryType::ById(id) => {
                    let results = lookup_by_id(&self.client, &id, request.timeout).await?;
                    Ok(results.into_iter().take(request.max_results).collect())
                }
                QueryType::ByKeyword(keyword) => {
                    let results =
                        search_by_keyword(&self.client, &keyword, request.timeout).await?;
                    Ok(results.into_iter().take(request.max_results).collect())
                }
            }
        })
    }

    fn lookup_advisory<'a>(
        &'a self,
        vuln_id: &'a str,
        timeout: Duration,
    ) -> super::BoxFuture<
        'a,
        Result<Option<crate::core::security::VulnerabilityMetadata>, EngineError>,
    > {
        Box::pin(async move {
            let upper = vuln_id.to_uppercase();
            if !upper.starts_with("RUSTSEC-") {
                return Ok(None);
            }
            let results = lookup_by_id(&self.client, &upper, timeout).await?;
            Ok(results.into_iter().next().map(|sr| match sr.metadata {
                ResultMetadata::Advisory(m) => *m,
                _ => VulnerabilityMetadata {
                    rustsec_ids: vec![upper],
                    source: VulnerabilitySource::Rustsec,
                    ..Default::default()
                },
            }))
        })
    }

    fn query_advisories_by_package<'a>(
        &'a self,
        _ecosystem: &'a str,
        package: &'a str,
        _version: Option<&'a str>,
        max_results: usize,
        timeout: Duration,
    ) -> super::BoxFuture<'a, Result<Vec<crate::core::security::VulnerabilityMetadata>, EngineError>>
    {
        Box::pin(async move {
            let results = search_by_keyword(&self.client, package, timeout).await?;
            Ok(results
                .into_iter()
                .take(max_results)
                .filter_map(|sr| match sr.metadata {
                    ResultMetadata::Advisory(m) => Some(*m),
                    _ => None,
                })
                .collect())
        })
    }
}

async fn fetch_json(
    client: &Client,
    url: &str,
    timeout: Duration,
) -> Result<Option<Vec<u8>>, EngineError> {
    let resp = client
        .get(url)
        .map_err(|e| EngineError::Http {
            engine: ENGINE,
            source: e,
        })?
        .timeout(super::engine_timeout(timeout))
        .send()
        .await
        .map_err(|e| super::map_request_error(ENGINE, e))?;
    let status = resp.status();
    if status.as_u16() == 404 {
        return Ok(None);
    }
    if !status.is_success() {
        return Err(EngineError::BadStatus {
            engine: ENGINE,
            status: status.as_u16(),
        });
    }
    let bytes = super::read_bounded_body(resp, ENGINE, MAX_BODY_BYTES).await?;

    Ok(Some(bytes))
}

fn lookup_url(id: &str) -> String {
    format!("{DEFAULT_BASE_URL}/vulns/{}", urlencoding::encode(id))
}

async fn lookup_by_id(
    client: &Client,
    id: &str,
    timeout: Duration,
) -> Result<Vec<SearchResult>, EngineError> {
    let url = lookup_url(id);
    let Some(bytes) = fetch_json(client, &url, timeout).await? else {
        return Ok(Vec::new());
    };
    let advisory: super::osv::OsvVulnerability =
        serde_json::from_slice(&bytes).map_err(|e| EngineError::ParseFailed {
            engine: ENGINE,
            reason: format!("invalid JSON: {e}"),
        })?;
    Ok(vec![convert_to_result(&advisory)])
}

async fn search_by_keyword(
    _client: &Client,
    _keyword: &str,
    _timeout: Duration,
) -> Result<Vec<SearchResult>, EngineError> {
    Err(EngineError::Unsupported {
        engine: ENGINE,
        reason: "keyword search not supported; use RUSTSEC-YYYY-NNNN ID lookup".to_string(),
    })
}

fn convert_to_result(advisory: &super::osv::OsvVulnerability) -> SearchResult {
    let metadata = convert_to_metadata(advisory);
    let id_display = if advisory.id.is_empty() {
        "unknown"
    } else {
        advisory.id.as_str()
    };
    let title_text = advisory.summary.as_deref().unwrap_or("RustSec Advisory");
    let title = format!("{id_display}: {title_text}");
    let url = format!("https://rustsec.org/advisories/{id_display}.html");
    let snippet = advisory.details.as_deref().map(|d| truncate(d, 500));

    SearchResult {
        title,
        url,
        snippet,
        source_engine: ENGINE.to_string(),
        excerpts: Vec::new(),
        published_at: None,
        metadata: ResultMetadata::Advisory(Box::new(metadata)),
    }
}

fn convert_to_metadata(advisory: &super::osv::OsvVulnerability) -> VulnerabilityMetadata {
    super::osv::convert_rustsec_vuln_metadata(advisory)
}

fn truncate(s: &str, max_chars: usize) -> String {
    crate::core::sanitize::truncate_at_word(s, max_chars)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_query_type_rustsec() {
        assert!(matches!(
            parse_query_type("RUSTSEC-2024-0001"),
            QueryType::ById(_)
        ));
    }

    #[test]
    fn test_parse_query_type_keyword() {
        assert!(matches!(
            parse_query_type("serde deserialization"),
            QueryType::ByKeyword(_)
        ));
    }

    #[tokio::test]
    async fn keyword_query_is_rejected_and_the_engine_is_not_routed() {
        use crate::meta::engines::SearchEngine;

        let engine = RustSecEngine {
            client: Client::new(),
        };
        let request = super::super::EngineSearchRequest::simple(
            "serde deserialization",
            5,
            Duration::from_secs(1),
        );
        let error = engine
            .search(&request)
            .await
            .expect_err("RustSec cannot answer a keyword query");
        match error {
            EngineError::Unsupported { reason, .. } => {
                assert!(
                    reason.contains("keyword search not supported"),
                    "got reason: {reason}"
                );
            }
            other => panic!("expected EngineError::Unsupported, got {other:?}"),
        }
        assert!(!crate::meta::routing::serves_keyword_query("rustsec"));
    }

    #[test]
    fn lookup_uses_the_osv_vuln_endpoint() {
        assert_eq!(
            lookup_url("RUSTSEC-2020-0071"),
            "https://api.osv.dev/v1/vulns/RUSTSEC-2020-0071"
        );
    }

    #[test]
    fn test_convert_to_metadata() {
        use crate::core::security::SeverityLevel;

        let advisory: crate::meta::engines::osv::OsvVulnerability = serde_json::from_str(
            r#"{
                "id": "RUSTSEC-2024-0001",
                "summary": "Deserialization vulnerability",
                "details": "A deserialization issue",
                "published": "2024-01-15T00:00:00Z",
                "aliases": ["CVE-2024-0001", "GHSA-test-1234-abcd"],
                "severity": [{"type": "CVSS_V3", "score": "CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:N/A:N"}],
                "affected": [{
                    "package": {"ecosystem": "crates.io", "name": "serde"},
                    "ranges": [{"type": "SEMVER", "events": [{"introduced": "0.0.0"}, {"fixed": "1.2.3"}]}]
                }],
                "references": [{"type": "ADVISORY", "url": "https://example.com/advisory"}]
            }"#,
        )
        .expect("OSV advisory fixture");
        let result = convert_to_result(&advisory);
        assert_eq!(
            result.title,
            "RUSTSEC-2024-0001: Deserialization vulnerability"
        );
        assert_eq!(
            result.url,
            "https://rustsec.org/advisories/RUSTSEC-2024-0001.html"
        );
        assert_eq!(result.snippet.as_deref(), Some("A deserialization issue"));
        let m = convert_to_metadata(&advisory);
        assert_eq!(m.rustsec_ids, vec!["RUSTSEC-2024-0001"]);
        assert_eq!(m.cve_ids, vec!["CVE-2024-0001"]);
        assert_eq!(m.ghsa_ids, vec!["GHSA-TEST-1234-ABCD"]);
        assert_eq!(m.cvss_score, Some(7.5));
        assert_eq!(m.severity, Some(SeverityLevel::High));
        assert_eq!(m.ecosystem.as_deref(), Some("crates.io"));
        assert_eq!(m.package.as_deref(), Some("serde"));
        assert_eq!(m.patched_versions, vec!["1.2.3"]);
        assert!(!m.affected_ranges.is_empty());
        assert!(m.osv_ids.is_empty());
        assert_eq!(m.source, VulnerabilitySource::Rustsec);
    }

    #[test]
    fn test_provider_descriptor() {
        use crate::core::provider::built_in_provider_descriptor;

        let desc =
            built_in_provider_descriptor("rustsec", true, false, true, false, None, None).unwrap();
        assert_eq!(desc.id, "rustsec");
        assert!(desc.capabilities.supports_security_search);
        assert!(desc.capabilities.supports_advisory_lookup_by_id);
        assert!(!desc.capabilities.supports_advisory_lookup_by_package);
    }
}
