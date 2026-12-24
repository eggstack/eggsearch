use crate::core::provider::{
    built_in_provider_descriptor, provider_configured_state, CapabilityOption, ProviderDescriptor,
    ProviderSkipCode, KNOWN_PROVIDER_IDS,
};
use crate::meta::engines::error::EngineError;
use crate::meta::engines::models::SearchResult;
use crate::meta::provider_diagnostics::FailureClass;
use tracing::warn;

use super::error::*;
use super::MetadataSearchAdapter;

impl MetadataSearchAdapter {
    /// Record dispatch health before `provider_failures()`; unanswered providers receive timeout failures at `deadline_ms`.
    pub(crate) fn record_provider_health(
        &self,
        queried_ids: &[String],
        raw_results: &[(String, Vec<SearchResult>)],
        result_latencies_ms: &[u64],
        raw_failures: &[(String, EngineError)],
        failure_latencies_ms: &[u64],
        deadline_ms: u64,
    ) {
        if raw_results.len() != result_latencies_ms.len() {
            warn!(
                results_len = raw_results.len(),
                latencies_len = result_latencies_ms.len(),
                "raw_results and result_latencies_ms must be aligned; skipping health record"
            );
            return;
        }
        if raw_failures.len() != failure_latencies_ms.len() {
            warn!(
                failures_len = raw_failures.len(),
                latencies_len = failure_latencies_ms.len(),
                "raw_failures and failure_latencies_ms must be aligned; skipping health record"
            );
            return;
        }
        debug_assert_eq!(
            raw_results.len(),
            result_latencies_ms.len(),
            "raw_results and result_latencies_ms must be aligned"
        );
        debug_assert_eq!(
            raw_failures.len(),
            failure_latencies_ms.len(),
            "raw_failures and failure_latencies_ms must be aligned"
        );
        let mut responded: std::collections::HashSet<&str> = std::collections::HashSet::new();

        for (index, (id, results)) in raw_results.iter().enumerate() {
            self.health
                .record_success(id, result_latencies_ms[index], results.len());
            responded.insert(id.as_str());
        }

        for (index, (id, err)) in raw_failures.iter().enumerate() {
            let class = classify(err);
            self.health.record_failure_with_retry_after(
                id,
                class.into(),
                &err.to_string(),
                failure_latencies_ms[index],
                err.retry_after(),
            );
            responded.insert(id.as_str());
        }

        for id in queried_ids {
            if !responded.contains(id.as_str()) {
                self.health.record_failure(
                    id,
                    FailureClass::Timeout,
                    "provider timed out",
                    deadline_ms,
                );
            }
        }
    }

    /// Return queried providers without the capability, or check all enabled providers when the ID list is empty.
    pub fn unsupported_providers(
        &self,
        provider_ids: &[String],
        option: &CapabilityOption,
    ) -> Vec<String> {
        let to_check: Vec<&str> = if provider_ids.is_empty() {
            self.provider_ids.iter().map(|s| s.as_str()).collect()
        } else {
            provider_ids.iter().map(|s| s.as_str()).collect()
        };

        let mut unsupported = Vec::new();
        for id in &to_check {
            let configured = if *id == "searxng" {
                self.searxng_configured
            } else if let Some(&configured) = self.api_configured.get(*id) {
                configured
            } else {
                true
            };
            if let Some(desc) =
                built_in_provider_descriptor(id, true, false, configured, false, None, None)
            {
                if !desc.capabilities.supports(option) {
                    unsupported.push(id.to_string());
                }
            } else {
                unsupported.push(id.to_string());
            }
        }
        unsupported
    }

    /// Report known and enabled providers; API-key configuration reflects the runtime environment check.
    pub fn provider_status(&self) -> Vec<ProviderDescriptor> {
        let enabled: std::collections::BTreeSet<&str> =
            self.provider_ids.iter().map(|s| s.as_str()).collect();
        let defaults: std::collections::BTreeSet<&str> =
            self.default_providers.iter().map(|s| s.as_str()).collect();
        let mut descriptors: Vec<ProviderDescriptor> = KNOWN_PROVIDER_IDS
            .iter()
            .filter_map(|id| {
                let is_enabled = enabled.contains(id);
                let is_default = defaults.contains(id);
                let configured = provider_configured_state(
                    id,
                    self.searxng_configured,
                    self.api_configured.get(*id).copied().unwrap_or(false),
                    false,
                );
                let routable = is_enabled && configured;
                let skip_code =
                    known_provider_skip_code(id, is_enabled, configured, self.searxng_configured);
                let skip_reason = provider_skip_reason(skip_code);
                built_in_provider_descriptor(
                    id,
                    is_enabled,
                    is_default,
                    configured,
                    routable,
                    skip_reason,
                    skip_code,
                )
            })
            .collect();

        for (id, &configured) in &self.api_configured {
            if KNOWN_PROVIDER_IDS.contains(&id.as_str()) {
                continue;
            }
            let is_enabled = enabled.contains(id.as_str());
            let is_default = defaults.contains(id.as_str());
            let routable = is_enabled && configured;
            let skip_code = if routable {
                None
            } else if !is_enabled {
                Some(ProviderSkipCode::NotBuilt)
            } else {
                Some(ProviderSkipCode::MissingApiKey)
            };
            let skip_reason = provider_skip_reason(skip_code);
            if let Some(desc) = built_in_provider_descriptor(
                id,
                is_enabled,
                is_default,
                configured,
                routable,
                skip_reason,
                skip_code,
            ) {
                descriptors.push(desc);
            }
        }

        descriptors
    }
}
