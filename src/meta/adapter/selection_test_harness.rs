//! Mock-gated facade over production selection and routing for snapshot replay tests.

use crate::core::config::AppConfig;
use crate::core::query::{Freshness, SearchIntent};
use crate::meta::engines::models::SearchResult;

use super::normalization::candidate_pool_size;
use super::selection::{select as run_selection, SelectionInputs, SelectionParams};

/// The intent production derives for a query the caller omitted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DerivedIntentView {
    /// Classified intent.
    pub intent: SearchIntent,
    /// Stable reason codes, in precedence order.
    pub reasons: Vec<&'static str>,
    /// `high`, `medium`, or `low`.
    pub confidence: &'static str,
}

/// Derive the same intent as `web_search_with_intent` when `intent` is omitted.
pub fn derive_intent(query: &str) -> DerivedIntentView {
    let bounded: String = query
        .chars()
        .take(crate::meta::intent::MAX_INTENT_QUERY_CHARS)
        .collect();
    let hints = crate::core::repo_query::RepoQueryHints::parse(&bounded);
    let derived = crate::meta::intent::derive_intent(&bounded, &hints);
    DerivedIntentView {
        intent: derived.intent,
        reasons: derived.reasons,
        confidence: derived.confidence.as_str(),
    }
}

/// Whether production reranking consumes the derived intent.
pub const fn reranking_uses_derived_intent() -> bool {
    crate::meta::intent::APPLY_DERIVED_INTENT_TO_RERANKING
}

/// Maximum query prefix the classifier scans.
pub const fn max_classified_query_chars() -> usize {
    crate::meta::intent::MAX_INTENT_QUERY_CHARS
}

/// One selected candidate row after the production selection sequence.
#[derive(Clone, Debug, PartialEq)]
pub struct SelectedRow {
    /// Content-derived stable id (`src_<16hex>`).
    pub stable_id: String,
    /// URL of the first provider that returned this document.
    pub url: String,
    /// Selected title, sanitized with the same policy as production.
    pub title: String,
    /// Providers that contributed to this row, in ascending id order.
    pub providers: Vec<String>,
    /// Final score after aggregation, domain filtering, and reranking.
    pub score: Option<f64>,
}

/// Selector settings for production and seeded negative-control comparisons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelectionKnobs {
    /// RRF constant applied to every provider rank.
    pub rrf_k: f64,
    /// Whether rows that normalize to the same URL collapse into one slot.
    pub dedup: bool,
    /// Whether the candidate pool is cut to `max_results` before reranking.
    pub truncate_before_rerank: bool,
}

impl SelectionKnobs {
    /// The production selector settings.
    pub fn production() -> Self {
        let params = SelectionParams::production();
        Self {
            rrf_k: params.rrf_k,
            dedup: params.dedup,
            truncate_before_rerank: params.truncate_before_rerank,
        }
    }
}

impl Default for SelectionKnobs {
    fn default() -> Self {
        Self::production()
    }
}

/// Run production selection over per-provider candidates using the configured pool cap.
pub fn select(
    provider_lists: Vec<(String, Vec<SearchResult>)>,
    max_results: usize,
    intent: SearchIntent,
) -> Vec<SelectedRow> {
    select_with_knobs(
        provider_lists,
        max_results,
        intent,
        SelectionKnobs::production(),
    )
}

/// Run selection with explicit knobs for seeded negative controls.
pub fn select_with_knobs(
    provider_lists: Vec<(String, Vec<SearchResult>)>,
    max_results: usize,
    intent: SearchIntent,
    knobs: SelectionKnobs,
) -> Vec<SelectedRow> {
    let config = AppConfig::default();
    let candidate_limit = candidate_pool_size(max_results, config.search.max_results_cap);
    let outcome = run_selection(
        provider_lists,
        candidate_limit,
        max_results,
        SelectionInputs {
            intent,
            freshness: Freshness::Any,
            include_domains: &[],
            exclude_domains: &[],
            sanitize: config.search.sanitize_output,
        },
        SelectionParams {
            rrf_k: knobs.rrf_k,
            dedup: knobs.dedup,
            truncate_before_rerank: knobs.truncate_before_rerank,
        },
    );
    outcome
        .results
        .into_iter()
        .map(|card| SelectedRow {
            stable_id: card.stable_id.unwrap_or_default(),
            url: card.url,
            title: card.title,
            providers: card.providers,
            score: card.score,
        })
        .collect()
}

/// One provider intent routing considered, with the disposition it chose.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoutingOutcome {
    /// The provider id under consideration.
    pub provider_id: String,
    /// Stable disposition code, for example `added` or `not_enabled`.
    pub disposition: String,
}

fn routing_outcomes(attempts: Vec<crate::meta::routing::RoutingAttempt>) -> Vec<RoutingOutcome> {
    attempts
        .into_iter()
        .map(|attempt| RoutingOutcome {
            provider_id: attempt.provider_id.to_string(),
            disposition: attempt.disposition.as_str().to_string(),
        })
        .collect()
}

/// Replay default-path routing; `built` models providers constructed by the adapter.
pub fn route_default(
    intent: SearchIntent,
    base: &[String],
    enabled: &[String],
    built: &[String],
    cooling: &[String],
    max_extra: usize,
) -> Vec<RoutingOutcome> {
    routing_outcomes(crate::meta::routing::select_intent_additions(
        intent, base, enabled, built, cooling, max_extra,
    ))
}

/// Replay default routing with an explicit preference order for negative controls.
pub fn route_with_order(
    intent: SearchIntent,
    providers: &'static [&'static str],
    base: &[String],
    enabled: &[String],
    built: &[String],
    cooling: &[String],
    max_extra: usize,
) -> Vec<RoutingOutcome> {
    routing_outcomes(crate::meta::routing::select_intent_additions_with_order(
        intent, providers, base, enabled, built, cooling, max_extra,
    ))
}

/// Return provider IDs appended by default-path intent routing.
pub fn intent_additions(
    intent: SearchIntent,
    base: &[String],
    enabled: &[String],
    built: &[String],
    cooling: &[String],
    max_extra: usize,
) -> Vec<String> {
    crate::meta::routing::added_ids(&crate::meta::routing::select_intent_additions(
        intent, base, enabled, built, cooling, max_extra,
    ))
}

/// Built providers with native support for `intent`, in preference-table order.
pub fn capable_providers(intent: SearchIntent, built: &[String]) -> Vec<String> {
    crate::meta::routing::capable_built_providers(intent, built)
}

/// Every intent preference and its ordered provider list, including empty lists.
pub fn intent_preferences() -> Vec<(SearchIntent, Vec<String>)> {
    crate::meta::routing::INTENT_PROVIDER_PREFERENCES
        .iter()
        .map(|preference| {
            (
                preference.intent,
                preference
                    .providers
                    .iter()
                    .map(|id| (*id).to_string())
                    .collect(),
            )
        })
        .collect()
}
