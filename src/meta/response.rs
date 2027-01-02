//! Response types for the metasearch adapter.

use crate::core::evidence_postprocess::EvidencePostprocessResult;
use crate::core::sanitize::TrustMarkers;
use crate::core::SearchWarning;
use crate::core::SourceCard;
use serde::{Deserialize, Serialize};

/// A failure record for a single provider, exposed to the MCP tool.
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ProviderFailure {
    /// Stable provider id, e.g. `"duckduckgo"`.
    pub id: String,
    /// Coarse error class such as `timeout`, `http_status`, or `network_error`.
    pub error_class: String,
    /// Human-readable provider failure detail; raw HTTP bodies are excluded.
    pub message: String,
}

/// Successful response from `MetadataSearchAdapter::web_search`.
#[derive(Clone, Debug, Default)]
pub struct WebSearchResponse {
    /// Echo of the original query.
    pub query: String,
    /// Mode the adapter ran in (always `"live_metasearch"`).
    pub mode: &'static str,
    /// Deduplicated, ranked source cards.
    pub results: Vec<SourceCard>,
    /// All provider ids that were queried.
    pub providers_queried: Vec<String>,
    /// Per-provider failures, if any.
    pub providers_failed: Vec<ProviderFailure>,
    /// Aggregated provider-failure and untrusted-content warnings.
    pub warnings: Vec<SearchWarning>,
    /// Aggregate sanitization markers across results (counts summed; booleans ORed).
    pub trust_markers: TrustMarkers,
    /// Evidence integration postprocessing result, when enabled.
    pub evidence_postprocess: Option<EvidencePostprocessResult>,
    /// Web-constraint enforcement telemetry, absent when no constrained fields were requested.
    pub capability_enforcement:
        Option<crate::meta::provider_diagnostics::CapabilityEnforcementTelemetry>,
    /// Query-derived intent, absent when the caller supplied `intent`.
    pub derived_intent: Option<String>,
    /// Stable reason codes for [`Self::derived_intent`], in precedence order.
    pub derived_intent_reasons: Option<Vec<String>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_failure_serde_roundtrip() {
        let failure = ProviderFailure {
            id: "brave".to_string(),
            error_class: "timeout".to_string(),
            message: "request timed out".to_string(),
        };
        let json = serde_json::to_string(&failure).unwrap();
        let parsed: ProviderFailure = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.id, failure.id);
        assert_eq!(parsed.error_class, failure.error_class);
        assert_eq!(parsed.message, failure.message);
    }
}
