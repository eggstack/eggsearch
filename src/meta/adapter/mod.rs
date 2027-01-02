//! Metasearch orchestration with provider execution and response handling split into submodules.

use crate::core::config::ApiProviderConfig;
use crate::meta::engines::SearchEngine;
use crate::meta::provider_diagnostics::ProviderHealthRegistry;
use crate::meta::search_cache::{SearchCache, SearchCacheSettings, SearchCacheStats};
use std::sync::Arc;
use std::time::Duration;
use tracing::warn;

/// A provider omitted during engine construction and the reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkippedProvider {
    /// The provider id that was skipped.
    pub id: String,
    /// Human-readable reason the provider was skipped.
    pub reason: String,
}

pub(crate) type EngineList = Vec<Arc<dyn SearchEngine>>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RepoRemoteExecution {
    Allowed,
    Denied,
}

pub(crate) type PackageResolutionFuture = std::pin::Pin<
    Box<dyn std::future::Future<Output = crate::core::package::PackageResolution> + Send>,
>;
pub(crate) type PackageResolver = Arc<
    dyn Fn(crate::core::package::PackageCoordinate, Duration) -> PackageResolutionFuture
        + Send
        + Sync,
>;

fn default_package_resolver() -> PackageResolver {
    Arc::new(|coordinate, timeout| {
        Box::pin(async move {
            if let Ok(client) = crate::meta::engines::build_http_client(None) {
                crate::meta::package_resolver::resolve_package(&client, &coordinate, Some(timeout))
                    .await
            } else {
                let mut resolution = crate::core::package::PackageResolution {
                    coordinate,
                    ..Default::default()
                };
                resolution
                    .warnings
                    .push("failed to build HTTP client for package resolution".to_string());
                resolution
            }
        })
    })
}

#[derive(Debug)]
struct PlannedSubquery {
    label: String,
    query: String,
    /// Lower numbers have higher priority; ties preserve order.
    priority: i32,
    /// Precomputed roles bypass provider-role mapping when non-empty.
    intended_roles: Vec<crate::core::evidence_role::EvidenceRole>,
    /// Provider-neutral repository scope for native repo filtering.
    repo_scope: Option<crate::meta::engines::request::RepoScope>,
    /// Bounded excerpt demand for this subquery.
    excerpt_count: usize,
    intent: crate::core::query::SearchIntent,
    freshness: crate::core::query::Freshness,
}

/// Metasearch adapter holding the effective provider set and runtime state.
pub struct MetadataSearchAdapter {
    engines: EngineList,
    provider_ids: Vec<String>,
    package_resolver: PackageResolver,
    /// Hard timeout for the whole `web_search` call, including fan-out.
    global_timeout: Duration,
    /// Enables framing and injection-marker scans; control-character stripping and length bounds remain always on.
    sanitize_output: bool,
    /// Configured default provider IDs exposed by provider status.
    default_providers: Vec<String>,
    /// Whether SearXNG has a non-empty base URL.
    searxng_configured: bool,
    /// Runtime configured state of API-key providers.
    api_configured: std::collections::BTreeMap<String, bool>,
    /// Maximum in-flight subquery/provider jobs.
    multiquery_concurrency: usize,
    /// Per-provider concurrent-job limit.
    multiquery_provider_concurrency: usize,
    /// Process-local provider health registry for cooldown and diagnostics.
    health: Arc<ProviderHealthRegistry>,
    /// Process-local fan-out cache, absent when disabled.
    search_cache: Option<Arc<SearchCache>>,
}

impl std::fmt::Debug for MetadataSearchAdapter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MetadataSearchAdapter")
            .field("providers", &self.provider_ids)
            .field("global_timeout_ms", &self.global_timeout.as_millis())
            .field("sanitize_output", &self.sanitize_output)
            .field("health", &self.health)
            .field("search_cache", &self.search_cache.is_some())
            .finish()
    }
}

impl MetadataSearchAdapter {
    /// Build an adapter from enabled provider IDs and operator configuration.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        enabled_providers: Vec<String>,
        global_timeout: Duration,
        user_agent: Option<String>,
        searxng_base_url: Option<String>,
        sanitize_output: bool,
        default_providers: Vec<String>,
        api_providers: &std::collections::BTreeMap<String, ApiProviderConfig>,
        multiquery_concurrency: usize,
        multiquery_provider_concurrency: usize,
        search_cache: SearchCacheSettings,
    ) -> anyhow::Result<Self> {
        Self::new_with_egress(
            enabled_providers,
            global_timeout,
            user_agent,
            searxng_base_url,
            sanitize_output,
            default_providers,
            api_providers,
            multiquery_concurrency,
            multiquery_provider_concurrency,
            &crate::core::config::EgressSection::default(),
            &crate::core::config::ChallengeSection::default(),
            search_cache,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    /// Build an adapter with an optional egress route for eligible fixed upstreams.
    pub fn new_with_egress(
        enabled_providers: Vec<String>,
        global_timeout: Duration,
        user_agent: Option<String>,
        searxng_base_url: Option<String>,
        sanitize_output: bool,
        default_providers: Vec<String>,
        api_providers: &std::collections::BTreeMap<String, ApiProviderConfig>,
        multiquery_concurrency: usize,
        multiquery_provider_concurrency: usize,
        egress: &crate::core::config::EgressSection,
        challenge: &crate::core::config::ChallengeSection,
        search_cache: SearchCacheSettings,
        serp_renderer: Option<std::sync::Arc<dyn crate::meta::engines::render::SerpRenderer>>,
    ) -> anyhow::Result<Self> {
        let searxng_configured = searxng_base_url.as_deref().is_some_and(|s| !s.is_empty());
        let (engines, skipped) = builders::build_default_engines_with_egress(
            &enabled_providers,
            user_agent,
            searxng_base_url,
            api_providers,
            egress,
            challenge,
            serp_renderer,
        )?;
        if !skipped.is_empty() {
            let skipped_ids: Vec<String> = skipped.iter().map(|s| s.id.clone()).collect();
            warn!(?skipped_ids, "skipped provider ids in config");
        }
        if engines.is_empty() {
            return Err(anyhow::anyhow!(
                "no engines could be built; check the [search].providers config"
            ));
        }

        let mut api_configured = std::collections::BTreeMap::new();
        for (id, cfg) in api_providers {
            let configured = cfg.enabled
                && cfg
                    .api_key_env
                    .as_deref()
                    .is_some_and(crate::core::config::api_env_value_set);
            api_configured.insert(id.clone(), configured);
        }

        let provider_ids = engines.iter().map(|e| e.name().to_string()).collect();
        Ok(Self {
            engines,
            provider_ids,
            package_resolver: default_package_resolver(),
            global_timeout,
            sanitize_output,
            default_providers,
            searxng_configured,
            api_configured,
            multiquery_concurrency,
            multiquery_provider_concurrency,
            health: Arc::new(ProviderHealthRegistry::new()),
            search_cache: search_cache
                .is_enabled()
                .then(|| Arc::new(SearchCache::new(search_cache))),
        })
    }

    /// Build a mock adapter from explicit engines; output sanitization defaults off.
    pub fn from_engines(engines: Vec<Arc<dyn SearchEngine>>, global_timeout: Duration) -> Self {
        let provider_ids = engines.iter().map(|e| e.name().to_string()).collect();
        Self {
            engines,
            provider_ids,
            package_resolver: default_package_resolver(),
            global_timeout,
            sanitize_output: false,
            default_providers: Vec::new(),
            searxng_configured: false,
            api_configured: std::collections::BTreeMap::new(),
            multiquery_concurrency: 8,
            multiquery_provider_concurrency: 2,
            health: Arc::new(ProviderHealthRegistry::new()),
            search_cache: None,
        }
    }

    /// Build a mock adapter with explicit output sanitization.
    #[cfg(feature = "mock")]
    pub fn from_engines_with_sanitize(
        engines: Vec<Arc<dyn SearchEngine>>,
        global_timeout: Duration,
        sanitize_output: bool,
    ) -> Self {
        let provider_ids = engines.iter().map(|e| e.name().to_string()).collect();
        Self {
            engines,
            provider_ids,
            package_resolver: default_package_resolver(),
            global_timeout,
            sanitize_output,
            default_providers: Vec::new(),
            searxng_configured: false,
            api_configured: std::collections::BTreeMap::new(),
            multiquery_concurrency: 8,
            multiquery_provider_concurrency: 2,
            health: Arc::new(ProviderHealthRegistry::new()),
            search_cache: None,
        }
    }

    /// Build a mock adapter with a process-local fan-out cache.
    #[cfg(feature = "mock")]
    pub fn from_engines_with_cache(
        engines: Vec<Arc<dyn SearchEngine>>,
        global_timeout: Duration,
        search_cache: SearchCacheSettings,
    ) -> Self {
        let mut adapter = Self::from_engines(engines, global_timeout);
        adapter.search_cache = search_cache
            .is_enabled()
            .then(|| Arc::new(SearchCache::new(search_cache)));
        adapter
    }

    #[cfg(test)]
    pub(crate) fn from_engines_with_package_resolver(
        engines: Vec<Arc<dyn SearchEngine>>,
        global_timeout: Duration,
        package_resolver: PackageResolver,
    ) -> Self {
        let mut adapter = Self::from_engines(engines, global_timeout);
        adapter.package_resolver = package_resolver;
        adapter
    }

    /// Select engines by ID and return unknown IDs separately.
    pub fn select_engines(
        &self,
        provider_ids: &[String],
    ) -> (Vec<Arc<dyn SearchEngine>>, Vec<String>) {
        if provider_ids.is_empty() {
            return (Vec::new(), Vec::new());
        }
        let mut out = Vec::new();
        let mut unknown = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for id in provider_ids {
            if !seen.insert(id.clone()) {
                continue;
            }
            match self.engines.iter().find(|e| e.name() == id.as_str()) {
                Some(e) => out.push(e.clone()),
                None => unknown.push(id.clone()),
            }
        }
        (out, unknown)
    }

    /// List the provider ids that this adapter will query.
    pub fn provider_ids(&self) -> &[String] {
        &self.provider_ids
    }

    /// Access the process-local provider health registry.
    pub fn health(&self) -> &Arc<ProviderHealthRegistry> {
        &self.health
    }

    /// Process-local fan-out cache counters, or `None` when disabled.
    pub(crate) fn search_cache_stats(&self) -> Option<SearchCacheStats> {
        self.search_cache.as_ref().map(|cache| cache.stats())
    }

    /// Whether the SearXNG provider has a valid base URL.
    pub fn searxng_configured(&self) -> bool {
        self.searxng_configured
    }

    /// Runtime configured state for API-key providers.
    pub fn api_configured(&self) -> &std::collections::BTreeMap<String, bool> {
        &self.api_configured
    }

    pub(crate) fn effective_timeout(&self, timeout_ms: Option<u64>) -> Duration {
        match timeout_ms {
            Some(ms) => Duration::from_millis(ms).min(self.global_timeout),
            None => self.global_timeout,
        }
    }

    fn selected_engines(&self, provider_ids: &[String]) -> (EngineList, Vec<String>) {
        if provider_ids.is_empty() {
            return (self.engines.clone(), self.provider_ids.clone());
        }

        let (subset, unknown) = self.select_engines(provider_ids);
        if !unknown.is_empty() {
            warn!(
                ?unknown,
                "select_engines returned unknown ids; caller should have rejected these"
            );
        }
        let ids = subset.iter().map(|e| e.name().to_string()).collect();
        (subset, ids)
    }
}
mod advisory;
mod builders;
mod error;
mod execution;
pub(crate) mod normalization;
mod repo;
mod research;
mod security;
mod selection;
#[cfg(feature = "mock")]
pub mod selection_test_harness;
mod status;
mod web;

pub use advisory::{NativeAdvisoryOperation, ProviderAdvisoryOutcome, ProviderAdvisoryStatus};
pub use builders::{build_default_engines, build_default_engines_with_egress};
pub(crate) use error::classify;
pub use error::ErrorClass;
pub(crate) use normalization::build_retrieval_failures;

#[cfg(test)]
mod tests;
