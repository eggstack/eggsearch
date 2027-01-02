//! Deterministic post-dispatch result selection.
//! See `architecture/evidence-workflow.md`.

use crate::core::query::{Freshness, SearchIntent};
use crate::core::sanitize::TrustMarkers;
use crate::core::zero_card::SelectionCounts;
use crate::core::SourceCard;
use crate::meta::engines::models::SearchResult;

use super::normalization::{
    aggregate_rrf_with, apply_domain_filters, apply_intent_reranking, convert_aggregated, RRF_K,
};

/// Selector parameters for post-dispatch selection.
/// Production reranks the enlarged candidate pool before truncation; tests can vary these selectors.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SelectionParams {
    pub(crate) rrf_k: f64,
    pub(crate) dedup: bool,
    pub(crate) truncate_before_rerank: bool,
}

impl SelectionParams {
    /// The constants production uses.
    pub(crate) const fn production() -> Self {
        Self {
            rrf_k: RRF_K,
            dedup: true,
            truncate_before_rerank: false,
        }
    }
}

impl Default for SelectionParams {
    fn default() -> Self {
        Self::production()
    }
}

/// Query-scoped inputs for the selection sequence.
pub(crate) struct SelectionInputs<'a> {
    pub(crate) intent: SearchIntent,
    pub(crate) freshness: Freshness,
    pub(crate) include_domains: &'a [String],
    pub(crate) exclude_domains: &'a [String],
    pub(crate) sanitize: bool,
}

/// The retained cards plus the merged trust markers of that set.
pub(crate) struct SelectionOutcome {
    pub(crate) results: Vec<SourceCard>,
    pub(crate) trust_markers: TrustMarkers,
    pub(crate) counts: SelectionCounts,
    pub(crate) filters_applied: bool,
}

/// Apply RRF, card conversion, local filtering, reranking, then truncation to provider candidates.
pub(crate) fn select(
    raw_results: Vec<(String, Vec<SearchResult>)>,
    candidate_limit: usize,
    final_max_results: usize,
    inputs: SelectionInputs<'_>,
    params: SelectionParams,
) -> SelectionOutcome {
    let aggregated = aggregate_rrf_with(raw_results, candidate_limit, params.rrf_k, params.dedup);

    let mut results: Vec<SourceCard> = Vec::with_capacity(aggregated.len());
    let mut trust_markers = TrustMarkers::default();
    for a in aggregated {
        if let Some(card) = convert_aggregated(a, inputs.sanitize) {
            trust_markers.merge(&card.trust_markers);
            results.push(card);
        }
    }

    let filters_applied = !inputs.include_domains.is_empty() || !inputs.exclude_domains.is_empty();
    let candidates_before_filters = results.len();
    if filters_applied {
        results = apply_domain_filters(results, inputs.include_domains, inputs.exclude_domains);
        let mut filtered_markers = TrustMarkers::default();
        for card in &results {
            filtered_markers.merge(&card.trust_markers);
        }
        trust_markers = filtered_markers;
    }
    let counts = SelectionCounts::new(candidates_before_filters, results.len());

    if params.truncate_before_rerank {
        results.truncate(final_max_results);
    }

    apply_intent_reranking(&mut results, inputs.intent, inputs.freshness);

    results.truncate(final_max_results);

    SelectionOutcome {
        results,
        trust_markers,
        counts,
        filters_applied,
    }
}
