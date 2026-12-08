use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::Pin;

use chrono::Utc;

use super::catalog::Catalog;
use super::discovery::extract_subjects;
use super::document_dating::{
    account_dates, conflicted_document_delta, document_dated_delta, judge_document_dates,
    DateAccounting, DocumentDating, DocumentDatingAccounting,
};
use super::index::{
    classify_index_freshness, database_path, EvidenceIndex, IndexFreshness, IndexHit, IndexRecord,
};
use super::plan::{day_search_window_padded, plan_subqueries, EmptyStateReason};
use super::snapshot::bundled_cutoff_snapshot;
use crate::core::config::AppConfig;
use crate::core::document::DeclaredPublicationDate;
use crate::core::evidence_postprocess::build_retrieval_summary_from_attempts;
use crate::core::identity::{canonicalize_url, knowledge_delta_id};
use crate::core::knowledge_delta::{
    calendar_date_from_provider_timestamp, classify, parse_calendar_date, reported_after_cutoff,
    resolve_cutoff_with_facts, CalendarDate, CutoffPolicy, DateBasis, DatePrecision, DatedEvidence,
    RefreshMode, ResolvedCutoff, DATE_SOURCE_DOCUMENT_METADATA, DATE_SOURCE_PROVIDER_INDEX,
    EXCERPT_CHAR_CAP, SEARCH_WINDOW_PAD_DAYS,
};
use crate::core::query::{Freshness, SearchDateRange, WebSearchRequest};
use crate::core::retrieval_status::{
    query_fingerprint_from_query, RetrievalAttempt, RetrievalAttemptOutcome, TruncationEvidence,
};
use crate::core::sanitize::{bound_text, strip_control_chars};
use crate::core::source_card::SourceCard;
use crate::meta::adapter::MetadataSearchAdapter;
use crate::meta::fetch_ranking::{
    rank_and_select, DiversityConfig, FetchCandidateBuilder, FetchRankMode, RankContext,
};
use crate::meta::workflow::RetrievalAttemptSet;

#[derive(Clone, Debug)]
pub struct BriefQuery {
    pub topic: String,
    pub model_id: Option<String>,
    pub caller_cutoff: Option<ResolvedCutoff>,
    pub max_items: usize,
    pub max_chars: usize,
    pub refresh: RefreshMode,
    pub retain: bool,
    pub related_topics: bool,
    pub language: Option<String>,
    pub partition: String,
    pub cutoff_policy: CutoffPolicy,
}

#[derive(Clone, Debug)]
pub struct SelectedDelta {
    pub id: String,
    pub excerpt: String,
    pub trust: String,
    pub source_ids: Vec<String>,
    pub urls: Vec<String>,
    pub date_basis: String,
    pub date_source: String,
    pub precision: String,
    pub temporal_relationship: String,
    pub cutoff_confidence: Option<String>,
    pub conflicted: bool,
    pub payload_chars: usize,
    pub provenance: String,
    pub edge_source_ids: Vec<String>,
    pub expanded: bool,
    pub normalized_date: Option<String>,
    pub excerpt_clipped: bool,
    pub source_truncated: bool,
    pub source_title: String,
    pub spans: Vec<serde_json::Value>,
    pub indexable: bool,
}

#[derive(Clone, Debug)]
pub struct FetchedEvidence {
    pub excerpt: String,
    pub source_title: Option<String>,
    pub spans: Vec<serde_json::Value>,
    pub cacheable: bool,
    pub source_truncated: bool,
    pub declared_dates: Vec<DeclaredPublicationDate>,
}

const MAX_REPORTED_PROVIDERS: usize = 64;
const FETCH_RESERVE_FLOOR_MS: u64 = 2_000;
const FETCH_RESERVE_CEILING_MS: u64 = 5_000;
const MIN_ATTEMPT_MS: u64 = 250;
const MAX_ATTEMPT_MS: u64 = 5_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct RetrievalBudget {
    retrieval_ms: u64,
    fetch_reserve_ms: u64,
}

impl RetrievalBudget {
    fn description(self, aggregate_ms: u64) -> String {
        if self.fetch_reserve_ms > 0 {
            format!(
                "aggregate budget of {aggregate_ms} ms was split into {} ms retrieval and {} ms dated-evidence fetch",
                self.retrieval_ms, self.fetch_reserve_ms
            )
        } else {
            format!(
                "aggregate budget of {aggregate_ms} ms was not split; the full budget remained available for retrieval"
            )
        }
    }
}

fn split_retrieval_budget(aggregate_ms: u64, eligible: bool) -> RetrievalBudget {
    if !eligible {
        return RetrievalBudget {
            retrieval_ms: aggregate_ms,
            fetch_reserve_ms: 0,
        };
    }
    let reserve_ceiling = FETCH_RESERVE_CEILING_MS.min(aggregate_ms / 2);
    if reserve_ceiling < FETCH_RESERVE_FLOOR_MS {
        return RetrievalBudget {
            retrieval_ms: aggregate_ms,
            fetch_reserve_ms: 0,
        };
    }
    let reserve_ms = (aggregate_ms / 4).clamp(FETCH_RESERVE_FLOOR_MS, reserve_ceiling);
    let retrieval_ms = aggregate_ms.saturating_sub(reserve_ms);
    if retrieval_ms < MIN_ATTEMPT_MS {
        RetrievalBudget {
            retrieval_ms: aggregate_ms,
            fetch_reserve_ms: 0,
        }
    } else {
        RetrievalBudget {
            retrieval_ms,
            fetch_reserve_ms: reserve_ms,
        }
    }
}

pub type EvidenceFetchFuture<'a> =
    Pin<Box<dyn Future<Output = Result<FetchedEvidence, String>> + Send + 'a>>;

pub trait KnowledgeEvidenceFetcher: Send + Sync {
    fn fetch<'a>(&'a self, url: &'a str, topic: &'a str) -> EvidenceFetchFuture<'a>;
}

#[derive(Debug)]
pub enum BriefFailure {
    InvalidInput(String),
    RetrievalFailed {
        message: String,
        data: serde_json::Value,
    },
}

pub struct BriefRun<'a> {
    pub adapter: &'a MetadataSearchAdapter,
    pub config: &'a AppConfig,
    pub max_results_cap: usize,
    pub config_dir: std::path::PathBuf,
    pub evidence_fetcher: Option<&'a dyn KnowledgeEvidenceFetcher>,
}

pub async fn run_knowledge_brief(
    run: &BriefRun<'_>,
    query: &BriefQuery,
) -> Result<serde_json::Value, BriefFailure> {
    let planned = plan_subqueries(&query.topic, None, run.config.search.max_query_chars)
        .map_err(BriefFailure::InvalidInput)?;
    let cutoff = resolve_cutoff_with_facts(
        query.model_id.as_deref(),
        query.caller_cutoff.as_ref(),
        &run.config.knowledge_delta.cutoffs,
        bundled_cutoff_snapshot(),
        query.cutoff_policy,
        |candidate, folded| {
            if folded {
                Catalog::embedded().facts_folded(candidate)
            } else {
                Catalog::embedded().facts_exact(candidate)
            }
        },
    );
    let today = Utc::now().date_naive();
    let window_pad_days = match cutoff.as_ref().filter(|item| item.is_derived()) {
        Some(_) => SEARCH_WINDOW_PAD_DAYS,
        None => 0,
    };
    let window = cutoff
        .as_ref()
        .and_then(|item| day_search_window_padded(&item.date, today, window_pad_days));
    let mut attempts = RetrievalAttemptSet::new();
    let mut warnings = Vec::new();
    let mut cards = Vec::new();
    let mut selected_provider_ids = BTreeSet::new();
    let mut providers_ok = 0usize;
    let mut deadline_exhausted = false;
    let mut zero_provider_live = false;
    let aggregate_budget_ms = run.config.search.timeout_ms.max(1);
    let budget = split_retrieval_budget(
        aggregate_budget_ms,
        query.refresh.searches_live() && run.evidence_fetcher.is_some(),
    );
    let budget_description = budget.description(aggregate_budget_ms);
    let provider_descriptors = run.adapter.provider_status();
    let provider_count = provider_descriptors
        .iter()
        .filter(|provider| provider.enabled)
        .count();
    let started = tokio::time::Instant::now();
    let deadline = started + std::time::Duration::from_millis(aggregate_budget_ms);
    let retrieval_deadline = started + std::time::Duration::from_millis(budget.retrieval_ms);
    if query.refresh.searches_live() {
        for (index, planned_query) in planned.iter().enumerate() {
            let mut request = WebSearchRequest::new(planned_query.query.clone());
            request.max_results = Some(query.max_items);
            request.freshness = Freshness::Any;
            request.language = query.language.clone();
            if let Some((start, end)) = window {
                request.date_range = Some(SearchDateRange::new(
                    start.format("%Y-%m-%d").to_string(),
                    end.format("%Y-%m-%d").to_string(),
                ));
            }
            let remaining =
                retrieval_deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining < std::time::Duration::from_millis(MIN_ATTEMPT_MS) {
                warnings.push(format!(
                    "knowledge_brief aggregate deadline reached during live retrieval: {budget_description}"
                ));
                deadline_exhausted = true;
                record_deadline_interrupted_subquery(
                    &mut attempts,
                    index,
                    &planned_query.query,
                    interrupted_provider_id(run.adapter, &selected_provider_ids),
                );
                break;
            }
            let outstanding = provider_count
                .saturating_mul(planned.len().saturating_sub(index))
                .max(1);
            let per_attempt_ms = (remaining.as_millis() / outstanding as u128)
                .clamp(u128::from(MIN_ATTEMPT_MS), u128::from(MAX_ATTEMPT_MS))
                as u64;
            request.timeout_ms = Some(per_attempt_ms);
            let response = match tokio::time::timeout(
                remaining,
                run.adapter
                    .web_search(&request, query.max_items, run.max_results_cap),
            )
            .await
            {
                Ok(response) => response,
                Err(_) => {
                    warnings.push(format!(
                        "knowledge_brief aggregate deadline interrupted live retrieval: {budget_description}"
                    ));
                    deadline_exhausted = true;
                    record_deadline_interrupted_subquery(
                        &mut attempts,
                        index,
                        &planned_query.query,
                        interrupted_provider_id(run.adapter, &selected_provider_ids),
                    );
                    break;
                }
            };
            let attempt_deadline_interrupted = response
                .warnings
                .iter()
                .any(|warning| warning.message.starts_with("request_deadline_exceeded:"));
            let cut_providers = cut_provider_ids(&response);
            for warning in &response.warnings {
                let line = format!("{}: {}", warning.provider_id, warning.message);
                let line = if warning.message.starts_with("request_deadline_exceeded:")
                    || warning.message.starts_with("[timeout]")
                {
                    format!("{line}; {budget_description}")
                } else {
                    line
                };
                if !warnings.contains(&line) {
                    warnings.push(line);
                }
            }
            selected_provider_ids.extend(response.providers_queried.iter().cloned());
            record_attempts(
                &mut attempts,
                index,
                &response.providers_queried,
                &response.providers_failed,
                &response.results,
                cut_providers.as_ref(),
                attempt_deadline_interrupted,
            );
            providers_ok += response
                .providers_queried
                .len()
                .saturating_sub(response.providers_failed.len());
            cards.extend(response.results);
        }
        if providers_ok == 0 {
            zero_provider_live = true;
            cards.clear();
            warnings.push(retrieval_failure_message(deadline_exhausted).into());
        }
    }
    let selected = select_cards(&cards);
    let mut deltas = package_deltas(&selected, cutoff.as_ref(), query, "live_checked");
    let provider_descriptors = run.adapter.provider_status();
    let selected_providers: Vec<String> = selected_provider_ids
        .into_iter()
        .take(MAX_REPORTED_PROVIDERS)
        .collect();
    let timestamp_capable_providers: Vec<String> = selected_providers
        .iter()
        .filter(|provider_id| {
            provider_descriptors.iter().any(|descriptor| {
                descriptor.id.as_str() == provider_id.as_str()
                    && descriptor.capabilities.supports_result_timestamps
            })
        })
        .cloned()
        .collect();
    if let Some(warning) =
        cutoff_unverifiable_warning(cutoff.as_ref(), &timestamp_capable_providers)
    {
        warnings.push(warning);
    }
    if let Some(warning) = cutoff_derived_warning(cutoff.as_ref(), query.cutoff_policy) {
        warnings.push(warning);
    }
    let fetch_budget = query.max_items.min(3);
    let undated_candidates: Vec<SourceCard> = if cutoff.is_some() && query.refresh.searches_live() {
        selected
            .iter()
            .filter(|card| {
                card.metadata
                    .published_at
                    .as_deref()
                    .and_then(calendar_date_from_provider_timestamp)
                    .is_none()
            })
            .cloned()
            .collect()
    } else {
        Vec::new()
    };
    let fetch_candidates = deltas.len() + undated_candidates.len();
    let mut fetch_invoked = false;
    let mut fetch_attempted = 0usize;
    let mut fetch_completed = 0usize;
    let mut document_dates: BTreeMap<String, CalendarDate> = BTreeMap::new();
    let mut document_accounting = DocumentDatingAccounting::default();
    if query.refresh.searches_live() {
        if let Some(fetcher) = run.evidence_fetcher {
            for delta in deltas.iter_mut().take(fetch_budget) {
                let Some(url) = delta.urls.first() else {
                    continue;
                };
                fetch_invoked = true;
                fetch_attempted += 1;
                let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
                if remaining.is_zero() {
                    warnings.push(format!(
                        "knowledge_brief aggregate deadline reached before source fetch: {budget_description}"
                    ));
                    deadline_exhausted = true;
                    record_deadline_interrupted_source_fetch(
                        &mut attempts,
                        provider_id_for_url(&selected, url),
                        &delta.id,
                        &query.topic,
                    );
                    break;
                }
                match tokio::time::timeout(remaining, fetcher.fetch(url, &query.topic)).await {
                    Ok(Ok(evidence)) => {
                        fetch_completed += 1;
                        let (stripped, _) = strip_control_chars(&evidence.excerpt);
                        let (excerpt, clipped) = bound_text(&stripped, EXCERPT_CHAR_CAP);
                        if !excerpt.trim().is_empty() {
                            delta.excerpt = excerpt;
                            delta.spans = evidence.spans;
                            delta.excerpt_clipped |= clipped;
                        }
                        if let Some(title) = evidence.source_title {
                            let (title, _) = strip_control_chars(&title);
                            delta.source_title = bound_text(&title, 512).0;
                        }
                        delta.source_truncated = evidence.source_truncated;
                        delta.indexable = evidence.cacheable;
                        if evidence.source_truncated {
                            warnings.push(format!(
                                "source excerpt was fetched with truncation: {}",
                                delta.id
                            ));
                        }
                        measure(delta);
                    }
                    Ok(Err(_)) => {
                        warnings.push(format!("bounded source fetch failed: {}", delta.id))
                    }
                    Err(_) => {
                        warnings.push(format!("source fetch deadline interrupted: {}", delta.id));
                        deadline_exhausted = true;
                        record_deadline_interrupted_source_fetch(
                            &mut attempts,
                            provider_id_for_url(&selected, url),
                            &delta.id,
                            &query.topic,
                        );
                    }
                }
            }
        } else if !deltas.is_empty() || !undated_candidates.is_empty() {
            warnings.push("bounded source fetch path unavailable".into());
        }
        if let (Some(fetcher), Some(cutoff_ref)) = (run.evidence_fetcher, cutoff.as_ref()) {
            let mut remaining_slots = fetch_budget.saturating_sub(fetch_attempted);
            for card in &undated_candidates {
                if remaining_slots == 0 {
                    break;
                }
                let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
                if remaining.is_zero() {
                    warnings.push(format!(
                        "knowledge_brief aggregate deadline reached before source fetch: {budget_description}"
                    ));
                    deadline_exhausted = true;
                    record_deadline_interrupted_source_fetch(
                        &mut attempts,
                        provider_id_for_url(&selected, &card.url),
                        &card.id,
                        &query.topic,
                    );
                    break;
                }
                fetch_invoked = true;
                fetch_attempted += 1;
                remaining_slots -= 1;
                document_accounting.sampled += 1;
                match tokio::time::timeout(remaining, fetcher.fetch(&card.url, &query.topic)).await
                {
                    Ok(Ok(evidence)) => {
                        fetch_completed += 1;
                        if evidence.declared_dates.is_empty() {
                            continue;
                        }
                        document_accounting.declared += 1;
                        for declared in &evidence.declared_dates {
                            document_accounting.record_field(&declared.field);
                        }
                        match judge_document_dates(&evidence.declared_dates, today) {
                            DocumentDating::Dated(date) => {
                                document_dates.insert(canonicalize_url(&card.url), date);
                                match document_dated_delta(
                                    card,
                                    date,
                                    &evidence,
                                    cutoff_ref,
                                    query.cutoff_policy,
                                ) {
                                    Some(delta) => {
                                        document_accounting.used += 1;
                                        deltas.push(delta);
                                    }
                                    None => document_accounting.not_after_cutoff += 1,
                                }
                            }
                            DocumentDating::Conflicted(precision) => {
                                document_accounting.conflicted += 1;
                                warnings.push(format!(
                                    "knowledge_brief_document_date_conflicted: {} declares more than one publication date; the source stays conflicted and is not reported as a development after the cutoff",
                                    card.url
                                ));
                                deltas.push(conflicted_document_delta(card, precision, &evidence));
                            }
                            DocumentDating::Undated => document_accounting.rejected += 1,
                        }
                    }
                    Ok(Err(_)) => {
                        warnings.push(format!("bounded source fetch failed: {}", card.id))
                    }
                    Err(_) => {
                        warnings.push(format!("source fetch deadline interrupted: {}", card.id));
                        deadline_exhausted = true;
                        record_deadline_interrupted_source_fetch(
                            &mut attempts,
                            provider_id_for_url(&selected, &card.url),
                            &card.id,
                            &query.topic,
                        );
                    }
                }
            }
        }
    }
    deltas.sort_by(|left, right| left.id.cmp(&right.id));
    deltas.dedup_by(|left, right| left.id == right.id);
    let date_accounting = account_dates(&selected, cutoff.as_ref(), &document_dates);
    let mut index_status = "not_opened";
    let mut expanded_count = 0usize;
    let mut index_matches = 0usize;
    let mut index_freshness = None;
    let reads_index = (query.refresh.reads_index() || query.related_topics) && !zero_provider_live;
    let writes_index = query.retain && !zero_provider_live;
    let mut index_to_retain = None;
    if reads_index || writes_index {
        if !run.config.knowledge_delta.index.enabled {
            index_status = "disabled";
            warnings.push(
                "knowledge_brief_index_disabled: the local index is disabled; set [knowledge_delta.index].enabled = true to read or retain evidence".into(),
            );
            if query.refresh == RefreshMode::Index {
                warnings.push("index refresh did not search live; freshness is unverified".into());
            }
        } else {
            match open_index(run, &query.partition) {
                Ok(index) => {
                    index_status = "open";
                    if query.refresh.reads_index() {
                        match index.status(&query.partition) {
                            Ok(status) => {
                                index_freshness = Some(classify_index_freshness(
                                    &status,
                                    run.config.knowledge_delta.index.retention_days,
                                    Utc::now().timestamp(),
                                ));
                            }
                            Err(err) => {
                                index_status = "degraded";
                                warnings.push(err.message());
                            }
                        }
                        match index.lookup(&query.partition, &query.topic, query.max_items) {
                            Ok(hits) => {
                                index_matches += merge_index_hits(
                                    &mut deltas,
                                    hits,
                                    query.refresh,
                                    cutoff.as_ref(),
                                    query.cutoff_policy,
                                );
                            }
                            Err(err) => {
                                index_status = "degraded";
                                warnings.push(err.message());
                            }
                        }
                    }
                    if query.related_topics {
                        let from = expansion_subjects(&query.topic, &deltas);
                        match index.expand(&query.partition, &from, query.max_items) {
                            Ok(hits) => {
                                let before = deltas.len();
                                merge_expanded(
                                    &mut deltas,
                                    hits,
                                    cutoff.as_ref(),
                                    query.cutoff_policy,
                                );
                                expanded_count = deltas.len().saturating_sub(before);
                            }
                            Err(err) => warnings.push(err.message()),
                        }
                    }
                    if writes_index {
                        index_to_retain = Some(index);
                    }
                }
                Err(err) => {
                    index_status = "offline";
                    warnings.push(err.message());
                    if query.refresh == RefreshMode::Index {
                        warnings.push(
                            "index refresh did not search live; freshness is unverified".into(),
                        );
                    }
                }
            }
        }
    }
    let candidate_delta_count = deltas.len();
    let (emitted, budget_exhausted, truncated) =
        budget_deltas(deltas, query.max_items, query.max_chars);
    let empty_state_reason = if cutoff.is_none() {
        EmptyStateReason::NoCutoffResolved
    } else if zero_provider_live
        && query.refresh.searches_live()
        && attempts
            .as_slice()
            .iter()
            .any(|attempt| attempt.outcome == RetrievalAttemptOutcome::InterruptedByDeadline)
    {
        EmptyStateReason::RetrievalDeadlineExhausted
    } else if zero_provider_live && !deadline_exhausted && query.refresh.searches_live() {
        EmptyStateReason::RetrievalFailed
    } else if deadline_exhausted && query.refresh.searches_live() && candidate_delta_count == 0 {
        EmptyStateReason::RetrievalDeadlineExhausted
    } else {
        empty_state_reason(
            cutoff.as_ref(),
            &date_accounting,
            candidate_delta_count,
            index_matches,
            query.refresh,
            index_status,
            index_freshness,
        )
    };
    if empty_state_reason != EmptyStateReason::DeltasEmitted {
        warnings.push(empty_state_warning(
            empty_state_reason,
            index_status,
            &budget_description,
        ));
    } else if emitted.is_empty() && budget_exhausted {
        warnings.push(
            "knowledge_brief_deltas_emitted: matching delta candidates were omitted because the caller output budget was exhausted".into(),
        );
    }
    if query.retain {
        let not_retained = emitted
            .iter()
            .filter(|delta| delta.date_source == DATE_SOURCE_DOCUMENT_METADATA)
            .count();
        if not_retained > 0 {
            warnings.push(format!(
                "knowledge_brief_document_dates_not_retained: {not_retained} delta(s) dated from a page declaration were not written to the index because the index has no declaration-source field"
            ));
        }
    }
    if let Some(index) = index_to_retain {
        let records = index_records(&emitted, &query.partition);
        if let Err(err) = index.retain(&records) {
            warnings.push(err.message());
        }
    }
    let summary = build_retrieval_summary_from_attempts(attempts.as_slice());
    let date_range_applied = window.is_some() && query.refresh.searches_live();
    let date_range_reason = if cutoff
        .as_ref()
        .is_some_and(|item| item.date.precision != crate::core::knowledge_delta::DatePrecision::Day)
    {
        "coarser_than_day"
    } else if window.is_none() && cutoff.is_some() {
        "window_empty"
    } else if date_range_applied {
        "applied"
    } else {
        "not_requested"
    };
    let expansion = if !query.related_topics {
        "not_requested"
    } else if expanded_count > 0 {
        "added"
    } else {
        "no_new_evidence"
    };
    let mut value = serde_json::json!({
        "topic": query.topic,
        "model_resolution": model_resolution(
            query.model_id.as_deref(),
            cutoff.as_ref(),
            query.cutoff_policy,
        ),
        "deltas": emitted.iter().map(delta_json).collect::<Vec<_>>(),
        "total_payload_chars": emitted.iter().map(|item| item.payload_chars).sum::<usize>(),
        "retrieval_summary": summary,
        "coverage": {
            "subqueries": if query.refresh.searches_live() { planned.len() } else { 0 },
            "english_hints": true,
            "hints_are_not_translation": true,
            "date_range_applied": date_range_applied,
            "date_range_reason": date_range_reason,
            "freshness_unverified": query.refresh == RefreshMode::Index || index_status == "offline",
            "index_status": index_status,
            "direct_vs_expanded": { "direct": emitted.iter().filter(|item| !item.expanded).count(), "expanded": emitted.iter().filter(|item| item.expanded).count() },
            "expansion": expansion,
            "no_temporal_claim": cutoff.is_none(),
            "selected_cards": date_accounting.selected_cards,
            "dated": date_accounting.dated,
            "undated": date_accounting.undated,
            "at_or_before_cutoff": date_accounting.at_or_before_cutoff,
            "not_after_cutoff": date_accounting.not_after_cutoff,
            "empty_state_reason": empty_state_reason.as_str(),
            "selected_providers": selected_providers,
            "timestamp_capable_providers": timestamp_capable_providers,
            "fetch_invoked": fetch_invoked,
            "fetch_candidates": fetch_candidates,
            "fetch_attempted": fetch_attempted,
            "fetch_completed": fetch_completed,
            "document_dates": document_accounting.as_json(),
            "partition": query.partition,
        },
        "warnings": warnings,
        "truncated": truncated,
        "budget_exhausted": budget_exhausted || zero_provider_live,
        "next_actions": next_actions(&emitted, &query.topic),
    });
    if let Some(object) = value.as_object_mut() {
        if zero_provider_live || empty_state_reason == EmptyStateReason::RetrievalDeadlineExhausted
        {
            object.insert(
                "not_evidence_of_absence".into(),
                serde_json::Value::Bool(true),
            );
            if let Some(coverage) = object
                .get_mut("coverage")
                .and_then(|item| item.as_object_mut())
            {
                coverage.insert(
                    "not_evidence_of_absence".into(),
                    serde_json::Value::Bool(true),
                );
            }
        }
        if attempts.is_empty() && query.refresh == RefreshMode::Index {
            object.insert(
                "retrieval_summary".into(),
                serde_json::json!({"freshness": "unverified", "source": "index"}),
            );
        }
    }
    let _ = value;
    Ok(value)
}

fn open_index(
    run: &BriefRun<'_>,
    partition: &str,
) -> Result<EvidenceIndex, super::index::IndexError> {
    if !run.config.knowledge_delta.index.enabled {
        return Err(super::index::IndexError::Unavailable(
            "index is disabled; a live call does not open it unless retain or an index refresh was requested".into(),
        ));
    }
    let path = database_path(
        &run.config.knowledge_delta.index,
        &run.config_dir,
        partition,
    );
    EvidenceIndex::open(&path, &run.config.knowledge_delta.index)
}

fn interrupted_provider_id(
    adapter: &crate::meta::adapter::MetadataSearchAdapter,
    selected_provider_ids: &BTreeSet<String>,
) -> String {
    selected_provider_ids
        .iter()
        .next()
        .cloned()
        .or_else(|| {
            adapter
                .provider_status()
                .into_iter()
                .find(|provider| provider.enabled)
                .map(|provider| provider.id)
        })
        .unwrap_or_else(|| "aggregate".to_string())
}

fn record_deadline_interrupted_subquery(
    attempts: &mut RetrievalAttemptSet,
    index: usize,
    query: &str,
    provider_id: String,
) {
    record_deadline_interrupted_attempt(
        attempts,
        provider_id.clone(),
        Some(format!("q{index}")),
        format!("q{index}:{provider_id}:aggregate_deadline"),
        query,
    );
}

fn record_deadline_interrupted_source_fetch(
    attempts: &mut RetrievalAttemptSet,
    provider_id: String,
    source_id: &str,
    query: &str,
) {
    record_deadline_interrupted_attempt(
        attempts,
        provider_id,
        None,
        format!("source_fetch:{source_id}:aggregate_deadline"),
        query,
    );
}

fn record_deadline_interrupted_attempt(
    attempts: &mut RetrievalAttemptSet,
    provider_id: String,
    subquery_id: Option<String>,
    operation_id: String,
    query: &str,
) {
    attempts.record(RetrievalAttempt {
        provider_id,
        subquery_id,
        operation_id: Some(operation_id),
        intended_roles: Vec::new(),
        outcome: RetrievalAttemptOutcome::InterruptedByDeadline,
        result_count: 0,
        error_class: None,
        deadline_interrupted: true,
        truncated: false,
        truncation_evidence: TruncationEvidence::None,
        query_fingerprint: Some(query_fingerprint_from_query(query)),
        duration_ms: None,
    });
}

fn provider_id_for_url(cards: &[SourceCard], url: &str) -> String {
    cards
        .iter()
        .find(|card| card.url == url)
        .and_then(|card| card.providers.iter().min().cloned())
        .unwrap_or_else(|| "aggregate".to_string())
}

fn cut_provider_ids(
    response: &crate::meta::response::WebSearchResponse,
) -> Option<BTreeSet<String>> {
    let summary = response
        .evidence_postprocess
        .as_ref()?
        .retrieval_summary
        .as_ref()?;
    let mut attempt_derived = false;
    let mut cut = BTreeSet::new();
    for dimension in &summary.dimensions {
        let Some(outcome) = dimension.attempt_outcome.as_ref() else {
            continue;
        };
        attempt_derived = true;
        if *outcome == RetrievalAttemptOutcome::InterruptedByDeadline {
            if let Some(provider_id) = dimension.provider_id.as_ref() {
                cut.insert(provider_id.clone());
            }
        }
    }
    attempt_derived.then_some(cut)
}

fn record_attempts(
    attempts: &mut RetrievalAttemptSet,
    index: usize,
    queried: &[String],
    failed: &[crate::meta::response::ProviderFailure],
    results: &[SourceCard],
    cut_providers: Option<&BTreeSet<String>>,
    deadline_interrupted_by_call: bool,
) {
    for provider in queried {
        let failure = failed.iter().find(|item| item.id == *provider);
        let count = results
            .iter()
            .filter(|card| card.providers.iter().any(|id| id == provider))
            .count();
        let (outcome, error_class, deadline_interrupted) = if let Some(failure) = failure {
            let deadline_interrupted = failure.error_class == "timeout"
                && match cut_providers {
                    Some(cut) => cut.contains(&failure.id),
                    None => deadline_interrupted_by_call,
                };
            let outcome = if deadline_interrupted {
                RetrievalAttemptOutcome::InterruptedByDeadline
            } else {
                match failure.error_class.as_str() {
                    "timeout" => RetrievalAttemptOutcome::TimedOut,
                    "rate_limited" => RetrievalAttemptOutcome::RateLimited,
                    _ => RetrievalAttemptOutcome::Failed,
                }
            };
            (
                outcome,
                Some(failure.error_class.clone()),
                deadline_interrupted,
            )
        } else if count == 0 {
            (RetrievalAttemptOutcome::SuccessZeroResults, None, false)
        } else {
            (RetrievalAttemptOutcome::SuccessWithResults, None, false)
        };
        attempts.record(RetrievalAttempt {
            provider_id: provider.clone(),
            subquery_id: Some(format!("q{index}")),
            operation_id: Some(format!("q{index}:{provider}")),
            intended_roles: Vec::new(),
            outcome,
            result_count: count,
            error_class,
            deadline_interrupted,
            truncated: false,
            truncation_evidence: TruncationEvidence::None,
            query_fingerprint: None,
            duration_ms: None,
        });
    }
}

fn empty_state_reason(
    cutoff: Option<&ResolvedCutoff>,
    accounting: &DateAccounting,
    candidate_delta_count: usize,
    index_matches: usize,
    refresh: RefreshMode,
    index_status: &str,
    index_freshness: Option<IndexFreshness>,
) -> EmptyStateReason {
    if cutoff.is_none() {
        EmptyStateReason::NoCutoffResolved
    } else if candidate_delta_count > 0 {
        EmptyStateReason::DeltasEmitted
    } else if refresh == RefreshMode::Index && index_matches == 0 {
        if index_status == "open" {
            match index_freshness {
                Some(IndexFreshness::NeverSeeded) => EmptyStateReason::IndexNotSeeded,
                Some(IndexFreshness::Stale) => EmptyStateReason::IndexStale,
                Some(IndexFreshness::Fresh) | None => EmptyStateReason::NoMatchingIndexHits,
            }
        } else {
            EmptyStateReason::NoMatchingIndexHits
        }
    } else if accounting.dated == 0 {
        EmptyStateReason::NoDatedSources
    } else {
        EmptyStateReason::AllSourcesAtOrBeforeCutoff
    }
}

/// The confidence label a delta may carry, which exists only in ladder mode.
pub(super) fn cutoff_confidence(cutoff: &ResolvedCutoff, policy: CutoffPolicy) -> Option<String> {
    (policy == CutoffPolicy::UpperBound).then(|| cutoff.confidence.as_str().to_string())
}

/// The warning that tells a caller its cutoff is derived, not published.
fn cutoff_derived_warning(cutoff: Option<&ResolvedCutoff>, policy: CutoffPolicy) -> Option<String> {
    if policy == CutoffPolicy::PublishedOnly {
        return None;
    }
    let cutoff = cutoff?;
    let derivation = cutoff.derivation.as_ref()?;
    let date = cutoff
        .date
        .normalized()
        .unwrap_or_else(|| cutoff.date.year.to_string());
    Some(format!(
        "knowledge_brief_cutoff_derived: no source published a cutoff for this model, so {date} (precision: {}, origin: {}) is derived under policy {} (version {}, offset {} days, confidence: {}) and dated evidence carries {}",
        cutoff.date.precision.as_str(),
        cutoff.origin.as_str(),
        derivation.policy,
        derivation.policy_version,
        derivation.offset_days,
        derivation.confidence.as_str(),
        cutoff.after_cutoff_relationship()
    ))
}

fn cutoff_unverifiable_warning(
    cutoff: Option<&ResolvedCutoff>,
    timestamp_capable_providers: &[String],
) -> Option<String> {
    let cutoff = cutoff?;
    if !timestamp_capable_providers.is_empty() {
        return None;
    }
    let date = cutoff
        .date
        .normalized()
        .unwrap_or_else(|| cutoff.date.year.to_string());
    Some(format!(
        "knowledge_brief_cutoff_unverifiable_no_timestamp_providers: cutoff resolved to {date} (precision: {}, origin: {}) but no selected provider advertises result_timestamps, so the dated comparison is unverified",
        cutoff.date.precision.as_str(),
        cutoff.origin.as_str()
    ))
}

fn empty_state_warning(
    reason: EmptyStateReason,
    index_status: &str,
    budget_description: &str,
) -> String {
    let message = match reason {
        EmptyStateReason::NoCutoffResolved => {
            concat!(
                "no model or caller cutoff resolved; dated sources cannot be compared; ",
                "pass cutoff_override with date, precision, source, and reason to state the cutoff yourself"
            )
            .to_string()
        }
        EmptyStateReason::RetrievalFailed => {
            "no selected provider returned a result, so no dated evidence was compared".to_string()
        }
        EmptyStateReason::RetrievalDeadlineExhausted => format!(
            "{budget_description}; retrieval was interrupted before dated evidence could be compared; the absence of a delta is not evidence of no developments"
        ),
        EmptyStateReason::NoDatedSources => {
            "selected live cards contain no parseable provider-declared publication timestamp"
                .to_string()
        }
        EmptyStateReason::AllSourcesAtOrBeforeCutoff => {
            "no selected dated source was reported after the resolved cutoff".to_string()
        }
        EmptyStateReason::NoMatchingIndexHits => format!(
            "index refresh returned no matching post-cutoff delta (index status: {index_status})"
        ),
        EmptyStateReason::IndexNotSeeded => {
            "the enabled index holds no retained documents for this partition; retain: true after a live call is the seeding step".to_string()
        }
        EmptyStateReason::IndexStale => {
            "every retained document is older than the retention window; a fresh retain renews it".to_string()
        }
        EmptyStateReason::DeltasEmitted => "a matching delta candidate was selected".to_string(),
    };
    knowledge_brief_warning(reason, &message)
}

fn knowledge_brief_warning(reason: EmptyStateReason, message: &str) -> String {
    format!("knowledge_brief_{}: {message}", reason.as_str())
}

fn select_cards(cards: &[SourceCard]) -> Vec<SourceCard> {
    let mut by_url: BTreeMap<String, SourceCard> = BTreeMap::new();
    for card in cards {
        let key = canonicalize_url(&card.url);
        by_url.entry(key).or_insert_with(|| card.clone());
    }
    let cards: Vec<_> = by_url.into_values().collect();
    let candidates: Vec<_> = cards
        .iter()
        .enumerate()
        .map(|(order, card)| {
            FetchCandidateBuilder::from_card(card, card.url.clone())
                .group("knowledge_brief".into())
                .original_order(order)
                .build()
        })
        .collect();
    let ctx = RankContext {
        mode: FetchRankMode::Research,
        ..RankContext::default()
    };
    let ranked = rank_and_select(
        candidates,
        &ctx,
        &DiversityConfig {
            max_per_domain: 2,
            max_per_group: 0,
            total_cap: cards.len(),
        },
    );
    let mut selected = Vec::new();
    for candidate in ranked {
        if let Some(card) = cards.iter().find(|card| card.url == candidate.url) {
            selected.push(card.clone());
        }
    }
    selected
}

fn package_deltas(
    cards: &[SourceCard],
    cutoff: Option<&ResolvedCutoff>,
    query: &BriefQuery,
    provenance: &str,
) -> Vec<SelectedDelta> {
    let Some(cutoff) = cutoff else {
        return Vec::new();
    };
    let mut deltas = Vec::new();
    for card in cards {
        let Some(raw) = card.metadata.published_at.as_deref() else {
            continue;
        };
        let Some(date) = calendar_date_from_provider_timestamp(raw) else {
            continue;
        };
        let classified = classify(
            &[DatedEvidence {
                date,
                basis: DateBasis::Publication,
            }],
            &cutoff.date,
        );
        let Some((basis, date)) = reported_after_cutoff(&classified) else {
            continue;
        };
        let Some(normalized) = date.normalized() else {
            continue;
        };
        let (excerpt, clipped) = excerpt_for(card);
        let id = knowledge_delta_id(
            &card.url,
            basis.as_str(),
            date.precision.as_str(),
            &normalized,
        );
        let source_id = card.stable_id.clone().unwrap_or_else(|| card.id.clone());
        let mut delta = SelectedDelta {
            id,
            excerpt,
            trust: "external_untrusted".into(),
            source_ids: vec![source_id],
            urls: vec![card.url.clone()],
            date_basis: basis.as_str().to_string(),
            date_source: DATE_SOURCE_PROVIDER_INDEX.to_string(),
            precision: date.precision.as_str().to_string(),
            temporal_relationship: cutoff.after_cutoff_relationship().into(),
            cutoff_confidence: cutoff_confidence(cutoff, query.cutoff_policy),
            conflicted: classified.judgments.iter().any(|item| item.conflicted),
            payload_chars: 0,
            provenance: provenance.to_string(),
            edge_source_ids: Vec::new(),
            expanded: false,
            normalized_date: Some(normalized),
            excerpt_clipped: clipped,
            source_truncated: false,
            source_title: card.title.clone(),
            spans: Vec::new(),
            indexable: false,
        };
        measure(&mut delta);
        deltas.push(delta);
    }
    deltas.sort_by(|left, right| left.id.cmp(&right.id));
    deltas.dedup_by(|left, right| left.id == right.id);
    deltas
}

fn merge_index_hits(
    deltas: &mut Vec<SelectedDelta>,
    hits: Vec<IndexHit>,
    refresh: RefreshMode,
    cutoff: Option<&ResolvedCutoff>,
    policy: CutoffPolicy,
) -> usize {
    let live: BTreeSet<_> = deltas.iter().map(|item| item.id.clone()).collect();
    let mut matched = 0usize;
    for hit in hits {
        if live.contains(&hit.record.kdelta_id) {
            if let Some(existing) = deltas
                .iter_mut()
                .find(|item| item.id == hit.record.kdelta_id)
            {
                existing.provenance = "live_checked".into();
                matched += 1;
            }
            continue;
        }
        if refresh == RefreshMode::Live {
            continue;
        }
        let Some(cutoff) = cutoff else {
            continue;
        };
        if let Some(delta) = hit_delta(hit, "index_only", false, cutoff, policy) {
            matched += 1;
            deltas.push(delta);
        }
    }
    deltas.sort_by(|left, right| left.id.cmp(&right.id));
    matched
}

fn merge_expanded(
    deltas: &mut Vec<SelectedDelta>,
    hits: Vec<IndexHit>,
    cutoff: Option<&ResolvedCutoff>,
    policy: CutoffPolicy,
) {
    let known: BTreeSet<_> = deltas.iter().map(|item| item.id.clone()).collect();
    for hit in hits {
        if known.contains(&hit.record.kdelta_id) {
            continue;
        }
        let Some(cutoff) = cutoff else {
            continue;
        };
        if let Some(delta) = hit_delta(hit, "index_only", true, cutoff, policy) {
            deltas.push(delta);
        }
    }
    deltas.sort_by(|left, right| left.id.cmp(&right.id));
}

fn hit_delta(
    hit: IndexHit,
    provenance: &str,
    expanded: bool,
    cutoff: &ResolvedCutoff,
    policy: CutoffPolicy,
) -> Option<SelectedDelta> {
    if hit.record.conflicted {
        return None;
    }
    let basis = DateBasis::parse(&hit.record.basis)?;
    let precision = DatePrecision::parse(&hit.record.precision)?;
    let normalized = hit.record.normalized_date.as_deref()?;
    let date = parse_calendar_date(normalized, precision)?;
    let classified = classify(&[DatedEvidence { date, basis }], &cutoff.date);
    let (basis, date) = reported_after_cutoff(&classified)?;
    let normalized_date = date.normalized()?;
    let mut delta = SelectedDelta {
        id: hit.record.kdelta_id,
        excerpt: hit.record.excerpt,
        trust: "external_untrusted".into(),
        source_ids: vec![hit.record.source_id],
        urls: vec![hit.record.canonical_url],
        date_basis: basis.as_str().into(),
        date_source: DATE_SOURCE_PROVIDER_INDEX.to_string(),
        precision: date.precision.as_str().into(),
        temporal_relationship: cutoff.after_cutoff_relationship().into(),
        cutoff_confidence: cutoff_confidence(cutoff, policy),
        conflicted: false,
        payload_chars: 0,
        provenance: provenance.to_string(),
        edge_source_ids: hit.edge_source_ids,
        expanded,
        normalized_date: Some(normalized_date),
        excerpt_clipped: false,
        source_truncated: false,
        source_title: hit.record.title,
        spans: hit
            .edge_spans
            .into_iter()
            .map(|edge| serde_json::json!({ "source_id": edge.source_id, "span": edge.span }))
            .collect(),
        indexable: false,
    };
    measure(&mut delta);
    Some(delta)
}

fn index_records(deltas: &[SelectedDelta], partition: &str) -> Vec<IndexRecord> {
    deltas
        .iter()
        .filter(|delta| {
            !delta.expanded
                && delta.provenance == "live_checked"
                && delta.indexable
                && delta.date_source == DATE_SOURCE_PROVIDER_INDEX
        })
        .map(|delta| IndexRecord {
            partition: partition.to_string(),
            canonical_url: canonicalize_url(delta.urls.first().map(String::as_str).unwrap_or("")),
            source_id: delta.source_ids.first().cloned().unwrap_or_default(),
            title: delta.source_title.clone(),
            excerpt: delta.excerpt.clone(),
            trust: delta.trust.clone(),
            basis: delta.date_basis.clone(),
            precision: delta.precision.clone(),
            normalized_date: delta.normalized_date.clone(),
            kdelta_id: delta.id.clone(),
            conflicted: delta.conflicted,
            temporal_relationship: delta.temporal_relationship.clone(),
        })
        .collect()
}

pub(super) fn excerpt_for(card: &SourceCard) -> (String, bool) {
    let raw = card.snippet.clone().unwrap_or_else(|| card.title.clone());
    let (stripped, _) = strip_control_chars(&raw);
    let (bounded, clipped) = bound_text(&stripped, EXCERPT_CHAR_CAP);
    (bounded, clipped)
}

pub(super) fn measure(delta: &mut SelectedDelta) {
    loop {
        let measured = delta_json(delta).to_string().chars().count();
        if measured == delta.payload_chars {
            break;
        }
        delta.payload_chars = measured;
    }
}

fn delta_json(delta: &SelectedDelta) -> serde_json::Value {
    let mut value = serde_json::json!({
        "id": delta.id,
        "excerpt": delta.excerpt,
        "trust": delta.trust,
        "source_ids": delta.source_ids,
        "urls": delta.urls,
        "spans": delta.spans,
        "source_truncated": delta.source_truncated,
        "date_basis": delta.date_basis,
        "date_source": delta.date_source,
        "precision": delta.precision,
        "temporal_relationship": delta.temporal_relationship,
        "conflicted": delta.conflicted,
        "payload_chars": delta.payload_chars,
        "provenance": delta.provenance,
        "edge_source_ids": delta.edge_source_ids,
        "expanded": delta.expanded,
    });
    if let (Some(confidence), Some(object)) =
        (delta.cutoff_confidence.as_ref(), value.as_object_mut())
    {
        object.insert("cutoff_confidence".into(), serde_json::json!(confidence));
    }
    value
}

fn budget_deltas(
    deltas: Vec<SelectedDelta>,
    max_items: usize,
    max_chars: usize,
) -> (Vec<SelectedDelta>, bool, bool) {
    let mut emitted = Vec::new();
    let mut used = 0usize;
    let mut exhausted = false;
    for delta in deltas {
        if emitted.len() >= max_items || used.saturating_add(delta.payload_chars) > max_chars {
            exhausted = true;
            break;
        }
        used += delta.payload_chars;
        emitted.push(delta);
    }
    let truncated = emitted.iter().any(|item| item.excerpt_clipped);
    (emitted, exhausted, truncated)
}

fn expansion_subjects(topic: &str, deltas: &[SelectedDelta]) -> Vec<String> {
    let mut from = vec![topic.to_string()];
    for delta in deltas.iter().filter(|item| !item.expanded) {
        for subject in extract_subjects(topic, &delta.excerpt) {
            if subject.verified
                && !from
                    .iter()
                    .any(|item| item.eq_ignore_ascii_case(&subject.token))
            {
                from.push(subject.token);
            }
        }
    }
    from
}

fn retrieval_failure_message(deadline_exhausted: bool) -> &'static str {
    if deadline_exhausted {
        "the aggregate deadline expired before any provider response completed; this is not evidence that no developments occurred"
    } else {
        "every selected provider failed; this is not evidence that no developments occurred"
    }
}

fn model_resolution(
    model_id: Option<&str>,
    cutoff: Option<&ResolvedCutoff>,
    policy: CutoffPolicy,
) -> serde_json::Value {
    let catalog_as_of = bundled_cutoff_snapshot().as_of();
    let Some(cutoff) = cutoff else {
        let matched = model_id.map(|model_id| Catalog::embedded().resolve(model_id));
        let conflicted = matched
            .as_ref()
            .and_then(|matched| matched.conflicted_entry());
        let mut value = serde_json::json!({
            "model_id": model_id,
            "status": if conflicted.is_some() {
                "unresolved_conflict"
            } else {
                "unknown"
            },
            "origin": "unknown",
            "provider_official": false,
            "catalog_as_of": catalog_as_of,
        });
        if let (Some(entry), Some(object)) = (conflicted, value.as_object_mut()) {
            object.insert(
                "cutoff_disposition".into(),
                serde_json::json!("unresolved_conflict"),
            );
            object.insert("note".into(), serde_json::json!(entry.note));
            object.insert("source_url".into(), serde_json::json!(entry.source_url));
        } else if let Some(model_id) = model_id {
            let candidates = matched
                .as_ref()
                .and_then(|matched| Catalog::embedded().candidates_for(model_id, matched));
            if let Some(candidates) = candidates {
                value
                    .as_object_mut()
                    .expect("model resolution object")
                    .insert("candidates".into(), serde_json::json!(candidates));
            }
        }
        return value;
    };
    let mut value = serde_json::json!({
        "model_id": model_id,
        "status": "resolved",
        "cutoff_date": cutoff.date.normalized(),
        "precision": cutoff.date.precision.as_str(),
        "origin": cutoff.origin.as_str(),
        "source": cutoff.source,
        "source_url": cutoff.source_url,
        "verified_at": cutoff.verified_at,
        "reason": cutoff.reason,
        "provider_official": cutoff.origin == crate::core::knowledge_delta::CutoffOrigin::ProviderOfficial,
        "catalog_as_of": catalog_as_of,
    });
    if let Some(object) = value
        .as_object_mut()
        .filter(|_| policy == CutoffPolicy::UpperBound)
    {
        object.insert(
            "cutoff_basis".into(),
            serde_json::json!(cutoff.basis.as_str()),
        );
        object.insert(
            "confidence".into(),
            serde_json::json!(cutoff.confidence.as_str()),
        );
        if let Some(derivation) = cutoff.derivation.as_ref() {
            object.insert(
                "derivation".into(),
                serde_json::json!({
                    "policy": derivation.policy,
                    "policy_version": derivation.policy_version,
                    "offset_days": derivation.offset_days,
                    "confidence": derivation.confidence.as_str(),
                    "supports_after_cutoff": derivation.supports_after_cutoff,
                    "inputs": derivation.inputs,
                }),
            );
        }
    }
    value
}

fn next_actions(
    deltas: &[SelectedDelta],
    topic: &str,
) -> Vec<crate::core::workflow::AgentNextAction> {
    let mut actions = Vec::new();
    if let Some(delta) = deltas.first() {
        if let Some(url) = delta.urls.first() {
            actions.push(crate::core::workflow::AgentNextAction::new(
                "fetch",
                "read_cited_source",
                1,
                serde_json::json!({"items": {"type": "web", "url": url}}),
                delta.source_ids.clone(),
                None,
            ));
        }
    }
    if !topic.trim().is_empty() {
        actions.push(crate::core::workflow::AgentNextAction::new(
            "research_search",
            "broaden_evidence",
            2,
            serde_json::json!({"query": topic}),
            Vec::new(),
            None,
        ));
    }
    crate::core::workflow::sanitize_next_actions(actions)
}

#[cfg(test)]
mod next_action_tests {
    use super::*;

    fn delta() -> SelectedDelta {
        SelectedDelta {
            id: "delta_1".to_string(),
            excerpt: "bounded excerpt".to_string(),
            trust: "external_untrusted".to_string(),
            source_ids: vec!["src_1".to_string()],
            urls: vec!["https://example.test/a".to_string()],
            date_basis: "published".to_string(),
            date_source: DATE_SOURCE_PROVIDER_INDEX.to_string(),
            precision: "day".to_string(),
            temporal_relationship: "after_cutoff".to_string(),
            cutoff_confidence: None,
            conflicted: false,
            payload_chars: 16,
            provenance: "provider".to_string(),
            edge_source_ids: vec![],
            expanded: false,
            normalized_date: None,
            excerpt_clipped: false,
            source_truncated: false,
            source_title: "Example".to_string(),
            spans: vec![],
            indexable: false,
        }
    }

    #[test]
    fn knowledge_brief_fetch_action_is_an_items_envelope() {
        let actions = next_actions(&[delta()], "rust async runtimes");
        assert_eq!(actions.len(), 2);
        assert_eq!(actions[0].tool, "fetch");
        assert_eq!(actions[0].input_template["items"]["type"], "web");
        assert_eq!(
            actions[0].input_template["items"]["url"],
            "https://example.test/a"
        );
        assert_eq!(actions[1].tool, "research_search");
        assert_eq!(actions[1].input_template["query"], "rust async runtimes");
    }

    #[test]
    fn an_empty_topic_omits_the_broaden_action() {
        let actions = next_actions(&[delta()], "   ");
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].tool, "fetch");
    }
}

#[cfg(test)]
mod fallback_classification_tests {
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
}

#[cfg(test)]
mod cutoff_warning_tests {
    use super::*;
    use crate::core::knowledge_delta::resolve_cutoff;

    #[test]
    fn deadline_exhaustion_is_never_reported_as_a_provider_failure() {
        let deadline = retrieval_failure_message(true);
        let providers = retrieval_failure_message(false);
        assert!(deadline.contains("aggregate deadline expired"));
        assert!(!deadline.contains("every selected provider failed"));
        assert!(providers.contains("every selected provider failed"));
    }

    #[test]
    fn a_derived_cutoff_reaches_the_failure_payload() {
        let model = "muse-spark-1.3-contributor";
        let facts = Catalog::embedded().facts(model);
        let empty: std::collections::BTreeMap<
            String,
            crate::core::knowledge_delta::OperatorCutoff,
        > = std::collections::BTreeMap::new();
        let cutoff = resolve_cutoff(
            Some(model),
            None,
            &empty,
            bundled_cutoff_snapshot(),
            facts.as_ref(),
            CutoffPolicy::UpperBound,
        );
        let resolution = model_resolution(Some(model), cutoff.as_ref(), CutoffPolicy::UpperBound);
        assert_eq!(resolution["status"], "resolved");
        assert_eq!(resolution["cutoff_basis"], "derived");
        assert_eq!(resolution["cutoff_date"], "2026-09-02");
    }

    fn cutoff() -> ResolvedCutoff {
        ResolvedCutoff {
            date: parse_calendar_date("2024-06-01", DatePrecision::Day).expect("date"),
            source: "test".into(),
            source_url: None,
            verified_at: None,
            origin: crate::core::knowledge_delta::CutoffOrigin::CallerOverride,
            reason: Some("unit test".into()),
            basis: crate::core::knowledge_delta::CutoffBasis::Published,
            confidence: crate::core::knowledge_delta::CutoffConfidence::Unknown,
            derivation: None,
        }
    }

    #[test]
    fn warns_only_for_a_resolved_cutoff_without_timestamp_capable_providers() {
        let cutoff = cutoff();
        let warning = cutoff_unverifiable_warning(Some(&cutoff), &[]).expect("warning");
        assert_eq!(
            warning,
            "knowledge_brief_cutoff_unverifiable_no_timestamp_providers: cutoff resolved to 2024-06-01 (precision: day, origin: caller_override) but no selected provider advertises result_timestamps, so the dated comparison is unverified"
        );
        assert!(cutoff_unverifiable_warning(None, &[]).is_none());
        assert!(cutoff_unverifiable_warning(Some(&cutoff), &["hn_algolia".into()]).is_none());
    }
}
#[cfg(test)]
mod ladder_agreement_tests {
    use super::*;
    use crate::core::knowledge_delta::resolve_cutoff;
    use crate::meta::knowledge_delta::catalog::CatalogMatch;

    fn ladder(spelling: &str) -> Option<ResolvedCutoff> {
        resolve_cutoff_with_facts(
            Some(spelling),
            None,
            &BTreeMap::new(),
            bundled_cutoff_snapshot(),
            CutoffPolicy::UpperBound,
            |candidate, folded| {
                if folded {
                    Catalog::embedded().facts_folded(candidate)
                } else {
                    Catalog::embedded().facts_exact(candidate)
                }
            },
        )
    }

    fn row_cutoff(model_id: &str) -> Option<ResolvedCutoff> {
        let facts = Catalog::embedded().facts(model_id);
        resolve_cutoff(
            Some(model_id),
            None,
            &BTreeMap::new(),
            bundled_cutoff_snapshot(),
            facts.as_ref(),
            CutoffPolicy::UpperBound,
        )
    }

    #[test]
    fn the_catalog_and_the_cutoff_ladder_agree_on_three_spellings_of_every_row() {
        let catalog = Catalog::embedded();
        let mut spellings: BTreeSet<String> = BTreeSet::new();
        for entry in &catalog.entries {
            spellings.insert(entry.model_id.clone());
            spellings.insert(entry.model_id.to_ascii_lowercase());
            spellings.insert(entry.model_id.to_ascii_uppercase());
        }
        for spelling in &spellings {
            let matched = catalog.resolve(spelling);
            let actual = ladder(spelling);
            match &matched {
                CatalogMatch::Resolved(entry) => {
                    let expected = row_cutoff(&entry.model_id);
                    assert_eq!(
                        actual, expected,
                        "spelling {spelling} resolved to {} through the catalog, so the cutoff ladder must report that row's own cutoff",
                        entry.model_id
                    );
                }
                CatalogMatch::Ambiguous(rows) => {
                    let names: Vec<&str> = rows.iter().map(|row| row.model_id.as_str()).collect();
                    assert!(
                        actual.is_none(),
                        "spelling {spelling} is ambiguous between {names:?} in the catalog, but the cutoff ladder resolved it to {:?}",
                        actual.map(|cutoff| cutoff.date)
                    );
                }
                CatalogMatch::Unresolved => {
                    assert!(
                        actual.is_none(),
                        "spelling {spelling} names no catalog row, but the cutoff ladder resolved it"
                    );
                }
            }
        }
    }

    #[test]
    fn an_ambiguous_folded_key_is_refused_by_the_catalog_and_unresolved_by_the_ladder() {
        let catalog = Catalog::embedded();
        let keys = catalog.ambiguous_folded_keys();
        assert!(
            !keys.is_empty(),
            "the bundled catalog is expected to carry ambiguous folded keys"
        );
        for key in &keys {
            let spelling = key.to_ascii_uppercase();
            let rows = match catalog.resolve(&spelling) {
                CatalogMatch::Ambiguous(rows) => rows.len(),
                other => panic!(
                    "{spelling} resolved as {other:?} in the catalog, not as an ambiguous key"
                ),
            };
            assert!(rows > 1, "ambiguous key {key} named {rows} row(s)");
            let resolved = ladder(&spelling);
            assert!(
                resolved.is_none(),
                "ambiguous folded key {key} is refused by Catalog::resolve but the cutoff ladder resolved {spelling} to {:?}; the two lookup surfaces now disagree and a rung selection needs a failing case before it changes",
                resolved.map(|cutoff| cutoff.date)
            );
        }
    }
}
