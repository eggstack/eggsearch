use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use eggfetch_core::Client;
use futures::StreamExt;
use serde::Deserialize;

use crate::core::security::KevMetadata;

const KEV_CATALOG_URL: &str =
    "https://www.cisa.gov/sites/default/files/feeds/known_exploited_vulnerabilities.json";
const MAX_BODY_BYTES: usize = 100 * 1024 * 1024;
const DEFAULT_CACHE_TTL: Duration = Duration::from_secs(3600);
const KEV_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Deserialize)]
struct KeCatalog {
    #[serde(default)]
    vulnerabilities: Vec<KeVulnerability>,
    #[serde(rename = "dateReleased")]
    #[serde(default)]
    date_released: Option<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct KeVulnerability {
    #[serde(rename = "cveID")]
    cve_id: String,
    #[serde(rename = "vendorProject")]
    vendor_project: Option<String>,
    #[serde(rename = "product")]
    product: Option<String>,
    #[serde(rename = "vulnerabilityName")]
    vulnerability_name: Option<String>,
    #[serde(rename = "dateAdded")]
    date_added: Option<String>,
    #[serde(rename = "shortDescription")]
    short_description: Option<String>,
    #[serde(rename = "requiredAction")]
    required_action: Option<String>,
    #[serde(rename = "dueDate")]
    due_date: Option<String>,
    #[serde(rename = "knownRansomwareCampaignUse")]
    known_ransomware_campaign_use: Option<String>,
    #[serde(rename = "notes")]
    notes: Option<String>,
}

/// Error from a bounded KEV catalog lookup.
#[derive(Debug)]
pub enum KevLookupError {
    /// The caller budget or catalog request timeout elapsed.
    Deadline,
    /// The catalog request or decode failed.
    Failed(anyhow::Error),
}

impl std::fmt::Display for KevLookupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Deadline => f.write_str("KEV catalog fetch timed out"),
            Self::Failed(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for KevLookupError {}

pub struct KevClient {
    client: Client,
    cache: Arc<tokio::sync::RwLock<KevCache>>,
    cache_ttl: Duration,
    catalog_url: String,
}

struct KevCache {
    entries: HashMap<String, KevEntry>,
    catalog_date: Option<String>,
    fetched_at: Option<Instant>,
}

struct KevEntry {
    metadata: KevMetadata,
    #[allow(dead_code)]
    cve_id: String,
}

impl KevClient {
    pub fn new(client: Client) -> Self {
        Self {
            client,
            cache: Arc::new(tokio::sync::RwLock::new(KevCache {
                entries: HashMap::new(),
                catalog_date: None,
                fetched_at: None,
            })),
            cache_ttl: DEFAULT_CACHE_TTL,
            catalog_url: KEV_CATALOG_URL.to_string(),
        }
    }

    pub fn with_cache_ttl(client: Client, ttl: Duration) -> Self {
        Self {
            client,
            cache: Arc::new(tokio::sync::RwLock::new(KevCache {
                entries: HashMap::new(),
                catalog_date: None,
                fetched_at: None,
            })),
            cache_ttl: ttl,
            catalog_url: KEV_CATALOG_URL.to_string(),
        }
    }

    /// Point catalog fetches at a test server.
    #[cfg(test)]
    pub(crate) fn with_catalog_url(client: Client, catalog_url: String) -> Self {
        let mut kev = Self::new(client);
        kev.catalog_url = catalog_url;
        kev
    }

    /// Look up a CVE in the KEV catalog.
    pub async fn lookup(&self, cve_id: &str) -> Result<Option<KevMetadata>, anyhow::Error> {
        self.lookup_with_timeout(cve_id, KEV_TIMEOUT)
            .await
            .map_err(|error| match error {
                KevLookupError::Deadline => anyhow::anyhow!("KEV catalog fetch timed out"),
                KevLookupError::Failed(error) => error,
            })
    }

    /// Look up a CVE in the KEV catalog within `timeout`; a fresh cache answers without waiting.
    pub async fn lookup_with_timeout(
        &self,
        cve_id: &str,
        timeout: Duration,
    ) -> Result<Option<KevMetadata>, KevLookupError> {
        let normalized = cve_id.to_uppercase();

        // Freshness belongs to the catalog, so cached misses are valid too.
        {
            let cache = self.cache.read().await;
            if cache
                .fetched_at
                .is_some_and(|t| t.elapsed() < self.cache_ttl)
            {
                return Ok(cache
                    .entries
                    .get(&normalized)
                    .map(|entry| entry.metadata.clone()));
            }
        }

        let budget = timeout.min(KEV_TIMEOUT);
        if budget.is_zero() {
            return Err(KevLookupError::Deadline);
        }
        match tokio::time::timeout(budget, self.fetch_catalog(budget)).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => return Err(error),
            Err(_) => return Err(KevLookupError::Deadline),
        }

        let cache = self.cache.read().await;
        Ok(cache
            .entries
            .get(&normalized)
            .map(|entry| entry.metadata.clone()))
    }

    async fn fetch_catalog(&self, timeout: Duration) -> Result<(), KevLookupError> {
        let mut resp = self
            .client
            .get(&self.catalog_url)
            .map_err(|e| KevLookupError::Failed(anyhow::anyhow!("KEV catalog fetch error: {e}")))?
            .timeout(super::engine_timeout(timeout))
            .send()
            .await
            .map_err(|e| {
                if super::is_timeout_error(&e) {
                    KevLookupError::Deadline
                } else {
                    KevLookupError::Failed(anyhow::anyhow!("KEV catalog fetch error: {e}"))
                }
            })?;
        let status = resp.status();
        if !status.is_success() {
            return Err(KevLookupError::Failed(anyhow::anyhow!(
                "KEV catalog fetch failed with status: {status}"
            )));
        }
        if let Some(content_length) = resp.content_length() {
            if content_length > MAX_BODY_BYTES as u64 {
                return Err(KevLookupError::Failed(anyhow::anyhow!(
                    "KEV catalog too large (Content-Length: {content_length} bytes)",
                )));
            }
        }
        let mut body = Vec::with_capacity(MAX_BODY_BYTES.min(64 * 1024));
        let mut stream = resp.bytes_stream().map_err(|e| {
            KevLookupError::Failed(anyhow::anyhow!("KEV catalog stream read error: {e}"))
        })?;
        while let Some(chunk_result) = stream.next().await {
            let chunk = chunk_result.map_err(|e| {
                KevLookupError::Failed(anyhow::anyhow!("KEV catalog stream read error: {e}"))
            })?;
            let remaining = MAX_BODY_BYTES.saturating_sub(body.len());
            if chunk.len() > remaining {
                return Err(KevLookupError::Failed(anyhow::anyhow!(
                    "KEV catalog too large: read {} bytes, limit is {MAX_BODY_BYTES} bytes",
                    body.len().max(chunk.len())
                )));
            }
            body.extend_from_slice(&chunk);
        }

        let catalog: KeCatalog = serde_json::from_slice(&body).map_err(|e| {
            KevLookupError::Failed(anyhow::anyhow!("Failed to parse KEV catalog: {e}"))
        })?;

        let mut entries = HashMap::new();
        for vuln in &catalog.vulnerabilities {
            let cve_id_upper = vuln.cve_id.to_uppercase();
            entries.insert(
                cve_id_upper.clone(),
                KevEntry {
                    cve_id: cve_id_upper,
                    metadata: KevMetadata {
                        vendor: vuln.vendor_project.clone(),
                        product: vuln.product.clone(),
                        required_action: vuln.required_action.clone(),
                        due_date: vuln.due_date.clone(),
                        known_ransomware_usage: vuln
                            .known_ransomware_campaign_use
                            .as_deref()
                            .map(|s| s.eq_ignore_ascii_case("Known"))
                            .unwrap_or(false),
                        catalog_date: vuln.date_added.clone(),
                    },
                },
            );
        }

        let mut cache = self.cache.write().await;
        cache.entries = entries;
        cache.catalog_date = catalog.date_released.clone();
        cache.fetched_at = Some(Instant::now());

        Ok(())
    }

    /// Check if the cache is populated and fresh.
    pub async fn is_cache_fresh(&self) -> bool {
        let cache = self.cache.read().await;
        cache
            .fetched_at
            .is_some_and(|t| t.elapsed() < self.cache_ttl)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kev_metadata_fields() {
        let meta = KevMetadata {
            vendor: Some("TestVendor".to_string()),
            product: Some("TestProduct".to_string()),
            required_action: Some("Apply patch".to_string()),
            due_date: Some("2024-01-15".to_string()),
            known_ransomware_usage: true,
            catalog_date: Some("2024-01-01".to_string()),
        };
        assert_eq!(meta.vendor.as_deref(), Some("TestVendor"));
        assert_eq!(meta.product.as_deref(), Some("TestProduct"));
        assert!(meta.known_ransomware_usage);
    }

    #[test]
    fn kev_client_creation() {
        let client = crate::meta::engines::build_http_client(None).expect("test client");
        let kev = KevClient::new(client);
        assert_eq!(kev.cache_ttl, DEFAULT_CACHE_TTL);
    }

    #[test]
    fn kev_client_custom_ttl() {
        let client = crate::meta::engines::build_http_client(None).expect("test client");
        let kev = KevClient::with_cache_ttl(client, Duration::from_secs(300));
        assert_eq!(kev.cache_ttl, Duration::from_secs(300));
    }

    #[tokio::test]
    async fn kev_cache_starts_stale() {
        let client = crate::meta::engines::build_http_client(None).expect("test client");
        let kev = KevClient::new(client);
        assert!(!kev.is_cache_fresh().await);
    }

    #[tokio::test]
    async fn negative_lookup_against_a_warm_cache_does_not_refetch() {
        let client = crate::meta::engines::build_http_client(None).expect("test client");
        let kev = KevClient::new(client);
        {
            let mut cache = kev.cache.write().await;
            cache.entries.insert(
                "CVE-2021-0001".to_string(),
                KevEntry {
                    metadata: KevMetadata {
                        vendor: Some("TestVendor".to_string()),
                        product: Some("TestProduct".to_string()),
                        required_action: None,
                        due_date: None,
                        known_ransomware_usage: false,
                        catalog_date: None,
                    },
                    cve_id: "CVE-2021-0001".to_string(),
                },
            );
            cache.fetched_at = Some(Instant::now());
        }

        // A fresh catalog must answer non-KEV CVEs without refetching CISA.
        assert!(kev.lookup("CVE-1999-9999").await.unwrap().is_none());
        assert!(kev.is_cache_fresh().await);

        let hits = kev.cache.read().await.entries.len();
        assert_eq!(hits, 1, "a negative lookup must not mutate the catalog");
    }

    #[tokio::test]
    async fn positive_lookup_against_a_warm_cache_does_not_refetch() {
        let client = crate::meta::engines::build_http_client(None).expect("test client");
        let kev = KevClient::new(client);
        {
            let mut cache = kev.cache.write().await;
            cache.entries.insert(
                "CVE-2021-0001".to_string(),
                KevEntry {
                    metadata: KevMetadata {
                        vendor: Some("TestVendor".to_string()),
                        product: Some("TestProduct".to_string()),
                        required_action: None,
                        due_date: None,
                        known_ransomware_usage: false,
                        catalog_date: None,
                    },
                    cve_id: "CVE-2021-0001".to_string(),
                },
            );
            cache.fetched_at = Some(Instant::now());
        }

        let hit = kev.lookup("cve-2021-0001").await.unwrap();
        assert_eq!(hit.and_then(|m| m.vendor).as_deref(), Some("TestVendor"));
    }

    #[tokio::test]
    async fn lookup_with_timeout_bounds_a_delayed_catalog_fetch() {
        let server = httpmock::MockServer::start();
        let _mock = server.mock(|when, then| {
            when.method(httpmock::Method::GET)
                .path("/known_exploited_vulnerabilities.json");
            then.status(200)
                .header("content-type", "application/json")
                .delay(Duration::from_millis(1000))
                .body(r#"{"vulnerabilities":[]}"#);
        });
        let client = crate::meta::engines::build_http_client(None).expect("test client");
        let kev = KevClient::with_catalog_url(
            client,
            format!("{}/known_exploited_vulnerabilities.json", server.base_url()),
        );

        let start = Instant::now();
        let error = kev
            .lookup_with_timeout("CVE-2024-0001", Duration::from_millis(50))
            .await
            .expect_err("delayed catalog must exceed the lookup budget");
        assert!(matches!(error, KevLookupError::Deadline));
        assert!(start.elapsed() < Duration::from_millis(800));
        assert!(!kev.is_cache_fresh().await);
    }

    #[tokio::test]
    async fn warm_cache_answers_lookup_with_zero_budget() {
        let client = crate::meta::engines::build_http_client(None).expect("test client");
        let kev = KevClient::new(client);
        {
            let mut cache = kev.cache.write().await;
            cache.entries.insert(
                "CVE-2021-0001".to_string(),
                KevEntry {
                    metadata: KevMetadata {
                        vendor: Some("TestVendor".to_string()),
                        ..Default::default()
                    },
                    cve_id: "CVE-2021-0001".to_string(),
                },
            );
            cache.fetched_at = Some(Instant::now());
        }

        let hit = kev
            .lookup_with_timeout("cve-2021-0001", Duration::ZERO)
            .await
            .expect("warm cache must answer without waiting");
        assert_eq!(hit.and_then(|m| m.vendor).as_deref(), Some("TestVendor"));
    }
}
