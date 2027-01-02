use super::*;
use crate::core::result::SearchWarning;
use crate::meta::response::{ProviderFailure, WebSearchResponse};

fn ledger_less_response(message: &str) -> WebSearchResponse {
    WebSearchResponse {
        query: "rust async runtimes".to_string(),
        mode: "live_metasearch",
        results: Vec::new(),
        providers_queried: vec!["slow".to_string()],
        providers_failed: vec![ProviderFailure {
            id: "slow".to_string(),
            error_class: "timeout".to_string(),
            message: "provider timed out".to_string(),
        }],
        warnings: vec![SearchWarning::new("slow", message)],
        trust_markers: Default::default(),
        evidence_postprocess: None,
        capability_enforcement: None,
        derived_intent: None,
        derived_intent_reasons: None,
    }
}

fn classification(warning_message: &str) -> RetrievalAttemptOutcome {
    let response = ledger_less_response(warning_message);
    let cut = cut_provider_ids(&response);
    assert!(
        cut.is_none(),
        "a response with no attempt ledger must publish no cut-provider set"
    );
    let deadline_interrupted_by_call = response
        .warnings
        .iter()
        .any(|warning| warning.message.starts_with("request_deadline_exceeded:"));
    let mut attempts = RetrievalAttemptSet::new();
    record_attempts(
        &mut attempts,
        0,
        &response.providers_queried,
        &response.providers_failed,
        &response.results,
        cut.as_ref(),
        deadline_interrupted_by_call,
    );
    assert_eq!(attempts.len(), 1);
    attempts.as_slice()[0].outcome.clone()
}

#[test]
fn the_deadline_warning_prefix_classifies_a_ledger_less_cut_as_an_interruption() {
    assert_eq!(
        classification("request_deadline_exceeded: aggregate budget of 15000 ms expired"),
        RetrievalAttemptOutcome::InterruptedByDeadline,
        "a request_deadline_exceeded warning is the disclosed fallback and must classify the row as an interruption"
    );
    assert_eq!(
        classification("[timeout] provider timed out"),
        RetrievalAttemptOutcome::TimedOut,
        "the same timeout row without the request_deadline_exceeded prefix stays a provider failure"
    );
}
