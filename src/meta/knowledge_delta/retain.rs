//! The retain path: what a `retain: true` request writes and what it skips.
//!
//! The index holds only what the fetch cache may store, so the rule that
//! decides indexability is stated once, next to the records it produces, and
//! the report names the same reasons the write applies.

use std::collections::BTreeMap;

use super::execute::SelectedDelta;
use super::index::IndexRecord;
use crate::core::identity::canonicalize_url;
use crate::core::knowledge_delta::DATE_SOURCE_PROVIDER_INDEX;

/// The delta came from topic expansion rather than a direct selection.
pub(super) const SKIP_EXPANDED: &str = "expanded_delta";
/// The delta's provenance is not a live check.
pub(super) const SKIP_PROVENANCE: &str = "provenance_not_live_checked";
/// The fetch layer may not store the page, so the index may not hold it.
pub(super) const SKIP_NOT_CACHEABLE: &str = "evidence_not_cacheable";
/// The date came from a page declaration, and the index has no such field.
pub(super) const SKIP_DOCUMENT_DATE: &str = "document_date_source";

/// What a retain request wrote and what it skipped.
#[derive(Debug, Default)]
pub(super) struct RetainPlan {
    /// The records the index write receives.
    pub(super) records: Vec<IndexRecord>,
    /// Why each skipped delta was skipped, with counts.
    pub(super) skipped: BTreeMap<&'static str, usize>,
}

impl RetainPlan {
    /// Records the write stores.
    pub(super) fn retained(&self) -> usize {
        self.records.len()
    }

    /// Deltas the write does not store.
    pub(super) fn skipped_count(&self) -> usize {
        self.skipped.values().sum()
    }

    /// The report the response publishes.
    pub(super) fn as_json(&self) -> serde_json::Value {
        serde_json::json!({
            "requested": true,
            "retained": self.retained(),
            "skipped": self.skipped_count(),
            "skipped_reasons": self.skipped,
        })
    }
}

/// The reason a delta is not written to the index, when it is not written.
pub(super) fn skip_reason(delta: &SelectedDelta) -> Option<&'static str> {
    if delta.expanded {
        return Some(SKIP_EXPANDED);
    }
    if delta.provenance != "live_checked" {
        return Some(SKIP_PROVENANCE);
    }
    if !delta.indexable {
        return Some(SKIP_NOT_CACHEABLE);
    }
    if delta.date_source != DATE_SOURCE_PROVIDER_INDEX {
        return Some(SKIP_DOCUMENT_DATE);
    }
    None
}

/// The sentence a retain report carries when nothing was written.
pub(super) fn nothing_retained_reason(plan: &RetainPlan, fetch_failed: bool) -> String {
    if plan.skipped.is_empty() {
        if fetch_failed {
            return "a bounded source fetch failed before any delta candidate could be retained"
                .to_string();
        }
        return "no delta candidate was selected".to_string();
    }
    let reasons: Vec<String> = plan
        .skipped
        .iter()
        .map(|(reason, count)| format!("{count} {reason}"))
        .collect();
    let mut message = format!("every selected delta was skipped ({})", reasons.join(", "));
    if fetch_failed {
        message.push_str("; a bounded source fetch failed");
    }
    message
}

/// Plan the index write for a retain request.
pub(super) fn plan(deltas: &[SelectedDelta], partition: &str) -> RetainPlan {
    let mut plan = RetainPlan::default();
    for delta in deltas {
        match skip_reason(delta) {
            Some(reason) => {
                *plan.skipped.entry(reason).or_insert(0) += 1;
            }
            None => plan.records.push(record(delta, partition)),
        }
    }
    plan
}

fn record(delta: &SelectedDelta, partition: &str) -> IndexRecord {
    IndexRecord {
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
    }
}
