//! Why a zero-card response has no evidence.
//!
//! A zero-card response must state whether the evidence is absent, a local
//! filter removed it, or the retrieval failed, so a host never reads one
//! silent zero as proof that evidence does not exist. The counters here
//! make a local domain filter checkable against the response.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::core::retrieval_status::{RetrievalAttempt, RetrievalAttemptOutcome};

/// Why a zero-card response carries no evidence.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ZeroCardEmptyStateReason {
    /// A completed provider returned no candidate.
    NoMatchingEvidenceFound,
    /// A local domain filter removed every candidate.
    FiltersExcludedAllCandidates,
    /// No provider completed.
    ProviderFailed,
    /// The deadline cut every attempt.
    DeadlinePreventedCompletion,
}

impl ZeroCardEmptyStateReason {
    /// Stable wire spelling of the reason.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoMatchingEvidenceFound => "no_matching_evidence_found",
            Self::FiltersExcludedAllCandidates => "filters_excluded_all_candidates",
            Self::ProviderFailed => "provider_failed",
            Self::DeadlinePreventedCompletion => "deadline_prevented_completion",
        }
    }
}

/// Candidate counts around the local domain filter.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SelectionCounts {
    /// Candidates the completed providers returned before any local filter.
    pub candidates_before_filters: usize,
    /// Candidates that survived the local filter.
    pub candidates_after_filters: usize,
    /// Candidates the local filter removed.
    pub filtered_out: usize,
}

impl SelectionCounts {
    /// Counts from a before/after pair. `filtered_out` is derived so the
    /// identity `before - after == filtered_out` cannot drift.
    pub fn new(candidates_before_filters: usize, candidates_after_filters: usize) -> Self {
        Self {
            candidates_before_filters,
            candidates_after_filters,
            filtered_out: candidates_before_filters.saturating_sub(candidates_after_filters),
        }
    }
}

/// Classify a zero-card response from its attempt ledger and selection
/// counters.
///
/// A completed provider is decisive: `filters_excluded_all_candidates` only
/// when a local filter ran and removed every candidate, otherwise
/// `no_matching_evidence_found`. Without a completed provider, only a
/// deadline that cut every attempt is `deadline_prevented_completion`;
/// anything else is `provider_failed`.
pub fn classify_zero_card_empty_state(
    attempts: &[RetrievalAttempt],
    filters_applied: bool,
    counts: SelectionCounts,
) -> ZeroCardEmptyStateReason {
    let mut attempted = 0usize;
    let mut completed = 0usize;
    let mut cut_by_deadline = 0usize;

    for attempt in attempts {
        attempted += 1;
        match attempt.outcome {
            RetrievalAttemptOutcome::SuccessWithResults
            | RetrievalAttemptOutcome::SuccessZeroResults
            | RetrievalAttemptOutcome::NotApplicable
            | RetrievalAttemptOutcome::TruncatedAfterPartialSuccess => completed += 1,
            RetrievalAttemptOutcome::TimedOut | RetrievalAttemptOutcome::InterruptedByDeadline => {
                cut_by_deadline += 1;
            }
            RetrievalAttemptOutcome::Failed
            | RetrievalAttemptOutcome::RateLimited
            | RetrievalAttemptOutcome::SkippedByPolicy
            | RetrievalAttemptOutcome::SkippedCapabilityUnavailable => {}
        }
    }

    if completed > 0 {
        if filters_applied
            && counts.candidates_before_filters > 0
            && counts.candidates_after_filters == 0
        {
            return ZeroCardEmptyStateReason::FiltersExcludedAllCandidates;
        }
        return ZeroCardEmptyStateReason::NoMatchingEvidenceFound;
    }

    if attempted > 0 && cut_by_deadline == attempted {
        return ZeroCardEmptyStateReason::DeadlinePreventedCompletion;
    }

    ZeroCardEmptyStateReason::ProviderFailed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attempt(outcome: RetrievalAttemptOutcome) -> RetrievalAttempt {
        let deadline_interrupted =
            matches!(outcome, RetrievalAttemptOutcome::InterruptedByDeadline);
        RetrievalAttempt {
            provider_id: "duckduckgo".to_string(),
            subquery_id: None,
            operation_id: None,
            intended_roles: Vec::new(),
            outcome,
            result_count: 0,
            error_class: None,
            deadline_interrupted,
            truncated: false,
            truncation_evidence: Default::default(),
            query_fingerprint: None,
            duration_ms: None,
        }
    }

    #[test]
    fn completed_zero_result_provider_is_evidence_absence() {
        let attempts = vec![attempt(RetrievalAttemptOutcome::SuccessZeroResults)];
        assert_eq!(
            classify_zero_card_empty_state(&attempts, false, SelectionCounts::default()),
            ZeroCardEmptyStateReason::NoMatchingEvidenceFound
        );
    }

    #[test]
    fn filter_that_removed_every_candidate_is_named() {
        let attempts = vec![attempt(RetrievalAttemptOutcome::SuccessWithResults)];
        let counts = SelectionCounts::new(3, 0);
        assert_eq!(
            classify_zero_card_empty_state(&attempts, true, counts),
            ZeroCardEmptyStateReason::FiltersExcludedAllCandidates
        );
    }

    #[test]
    fn filter_that_did_not_run_never_claims_the_filter_reason() {
        let attempts = vec![attempt(RetrievalAttemptOutcome::SuccessWithResults)];
        assert_eq!(
            classify_zero_card_empty_state(&attempts, false, SelectionCounts::new(3, 0)),
            ZeroCardEmptyStateReason::NoMatchingEvidenceFound
        );
    }

    #[test]
    fn no_completed_provider_is_provider_failure() {
        let attempts = vec![
            attempt(RetrievalAttemptOutcome::Failed),
            attempt(RetrievalAttemptOutcome::RateLimited),
        ];
        assert_eq!(
            classify_zero_card_empty_state(&attempts, false, SelectionCounts::default()),
            ZeroCardEmptyStateReason::ProviderFailed
        );
    }

    #[test]
    fn deadline_that_cut_every_attempt_is_named() {
        let attempts = vec![
            attempt(RetrievalAttemptOutcome::TimedOut),
            attempt(RetrievalAttemptOutcome::InterruptedByDeadline),
        ];
        assert_eq!(
            classify_zero_card_empty_state(&attempts, false, SelectionCounts::default()),
            ZeroCardEmptyStateReason::DeadlinePreventedCompletion
        );
    }

    #[test]
    fn one_completed_provider_beats_a_partial_deadline() {
        let attempts = vec![
            attempt(RetrievalAttemptOutcome::SuccessZeroResults),
            attempt(RetrievalAttemptOutcome::InterruptedByDeadline),
        ];
        assert_eq!(
            classify_zero_card_empty_state(&attempts, false, SelectionCounts::default()),
            ZeroCardEmptyStateReason::NoMatchingEvidenceFound
        );
    }

    #[test]
    fn empty_ledger_never_invents_evidence_absence() {
        assert_eq!(
            classify_zero_card_empty_state(&[], false, SelectionCounts::default()),
            ZeroCardEmptyStateReason::ProviderFailed
        );
    }

    #[test]
    fn filter_counts_keep_the_identity() {
        let counts = SelectionCounts::new(4, 1);
        assert_eq!(counts.filtered_out, 3);
        assert_eq!(
            counts.candidates_before_filters - counts.candidates_after_filters,
            counts.filtered_out
        );
    }

    #[test]
    fn reasons_serialize_to_the_documented_vocabulary() {
        let spellings: Vec<&str> = [
            ZeroCardEmptyStateReason::NoMatchingEvidenceFound,
            ZeroCardEmptyStateReason::FiltersExcludedAllCandidates,
            ZeroCardEmptyStateReason::ProviderFailed,
            ZeroCardEmptyStateReason::DeadlinePreventedCompletion,
        ]
        .iter()
        .map(|reason| reason.as_str())
        .collect();
        assert_eq!(
            spellings,
            [
                "no_matching_evidence_found",
                "filters_excluded_all_candidates",
                "provider_failed",
                "deadline_prevented_completion",
            ]
        );
        let json = serde_json::to_value(ZeroCardEmptyStateReason::FiltersExcludedAllCandidates)
            .expect("reason serializes");
        assert_eq!(json, serde_json::json!("filters_excluded_all_candidates"));
    }
}
