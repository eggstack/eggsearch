use std::collections::BTreeMap;

use chrono::NaiveDate;

use crate::core::document::DeclaredPublicationDate;
use crate::core::identity::{canonicalize_url, knowledge_delta_id};
use crate::core::knowledge_delta::{
    calendar_date_from_provider_timestamp, classify, compare_cutoff, parse_calendar_date,
    reported_after_cutoff, CalendarDate, CutoffPolicy, DateBasis, DatePrecision, DatedEvidence,
    ResolvedCutoff, TemporalRelationship, DATE_SOURCE_DOCUMENT_METADATA, EXCERPT_CHAR_CAP,
};
use crate::core::sanitize::{bound_text, strip_control_chars};
use crate::core::source_card::SourceCard;

use super::execute::{cutoff_confidence, excerpt_for, measure, FetchedEvidence, SelectedDelta};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct DateAccounting {
    pub(super) selected_cards: usize,
    pub(super) dated: usize,
    pub(super) undated: usize,
    pub(super) at_or_before_cutoff: usize,
    pub(super) not_after_cutoff: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum DocumentDating {
    Dated(CalendarDate),
    Conflicted(DatePrecision),
    Undated,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct DocumentDatingAccounting {
    pub(super) sampled: usize,
    pub(super) declared: usize,
    pub(super) used: usize,
    pub(super) conflicted: usize,
    pub(super) rejected: usize,
    pub(super) not_after_cutoff: usize,
    pub(super) json_ld: usize,
    pub(super) article_published_time: usize,
    pub(super) og_article_published_time: usize,
}

impl DocumentDatingAccounting {
    pub(super) fn record_field(&mut self, field: &str) {
        match field {
            crate::core::document::DECLARED_DATE_FIELD_JSON_LD => self.json_ld += 1,
            crate::core::document::DECLARED_DATE_FIELD_ARTICLE_PUBLISHED => {
                self.article_published_time += 1
            }
            crate::core::document::DECLARED_DATE_FIELD_OG_ARTICLE_PUBLISHED => {
                self.og_article_published_time += 1
            }
            _ => {}
        }
    }

    pub(super) fn as_json(self) -> serde_json::Value {
        serde_json::json!({
            "sampled": self.sampled,
            "declared": self.declared,
            "used": self.used,
            "conflicted": self.conflicted,
            "rejected": self.rejected,
            "not_after_cutoff": self.not_after_cutoff,
            "fields": {
                crate::core::document::DECLARED_DATE_FIELD_JSON_LD: self.json_ld,
                crate::core::document::DECLARED_DATE_FIELD_ARTICLE_PUBLISHED: self.article_published_time,
                crate::core::document::DECLARED_DATE_FIELD_OG_ARTICLE_PUBLISHED: self.og_article_published_time,
            },
        })
    }
}

pub(super) fn judge_document_dates(
    declarations: &[DeclaredPublicationDate],
    today: NaiveDate,
) -> DocumentDating {
    let mut dates = Vec::new();
    for declared in declarations {
        let Some(date) = parse_calendar_date(&declared.date, declared.precision) else {
            continue;
        };
        if !declared_date_in_bounds(&date, today) {
            continue;
        }
        dates.push(date);
    }
    let Some(first) = dates.first().copied() else {
        return DocumentDating::Undated;
    };
    if dates.iter().all(|date| same_period(date, &first)) {
        let finest = dates
            .iter()
            .copied()
            .max_by_key(|date| date.precision.rank())
            .unwrap_or(first);
        DocumentDating::Dated(finest)
    } else {
        let coarsest = dates
            .iter()
            .map(|date| date.precision)
            .min_by_key(|precision| precision.rank())
            .unwrap_or(DatePrecision::Unknown);
        DocumentDating::Conflicted(coarsest)
    }
}

fn same_period(left: &CalendarDate, right: &CalendarDate) -> bool {
    let coarser = if left.precision.rank() <= right.precision.rank() {
        left.precision
    } else {
        right.precision
    };
    match coarser {
        DatePrecision::Day => left.normalized() == right.normalized(),
        DatePrecision::Month => left.year == right.year && left.month == right.month,
        DatePrecision::Year => left.year == right.year,
        DatePrecision::Unknown => false,
    }
}

fn declared_date_in_bounds(date: &CalendarDate, today: NaiveDate) -> bool {
    let Some(floor) = NaiveDate::from_ymd_opt(1990, 1, 1) else {
        return false;
    };
    let Some(ceiling) = today.succ_opt() else {
        return false;
    };
    let (month, day) = match date.precision {
        DatePrecision::Day => match (date.month, date.day) {
            (Some(month), Some(day)) => (month, day),
            _ => return false,
        },
        DatePrecision::Month => (date.month.unwrap_or(1), 1),
        DatePrecision::Year => (1, 1),
        DatePrecision::Unknown => return false,
    };
    let Some(start) = NaiveDate::from_ymd_opt(date.year, u32::from(month), u32::from(day)) else {
        return false;
    };
    start >= floor && start <= ceiling
}

pub(super) fn document_dated_delta(
    card: &SourceCard,
    date: CalendarDate,
    evidence: &FetchedEvidence,
    cutoff: &ResolvedCutoff,
    policy: CutoffPolicy,
) -> Option<SelectedDelta> {
    let classified = classify(
        &[DatedEvidence {
            date,
            basis: DateBasis::Publication,
        }],
        &cutoff.date,
    );
    let (basis, date) = reported_after_cutoff(&classified)?;
    let normalized = date.normalized()?;
    let mut delta = document_delta_base(card, evidence);
    delta.id = knowledge_delta_id(
        &card.url,
        basis.as_str(),
        date.precision.as_str(),
        &normalized,
    );
    delta.date_basis = basis.as_str().to_string();
    delta.precision = date.precision.as_str().to_string();
    delta.temporal_relationship = cutoff.after_cutoff_relationship().into();
    delta.cutoff_confidence = cutoff_confidence(cutoff, policy);
    delta.normalized_date = Some(normalized);
    delta.conflicted = false;
    measure(&mut delta);
    Some(delta)
}

pub(super) fn conflicted_document_delta(
    card: &SourceCard,
    precision: DatePrecision,
    evidence: &FetchedEvidence,
) -> SelectedDelta {
    let mut delta = document_delta_base(card, evidence);
    delta.id = knowledge_delta_id(
        &card.url,
        DateBasis::Publication.as_str(),
        precision.as_str(),
        "",
    );
    delta.precision = precision.as_str().to_string();
    delta.temporal_relationship = TemporalRelationship::Indeterminate.as_str().into();
    delta.conflicted = true;
    delta.normalized_date = None;
    measure(&mut delta);
    delta
}

fn document_delta_base(card: &SourceCard, evidence: &FetchedEvidence) -> SelectedDelta {
    let (stripped, _) = strip_control_chars(&evidence.excerpt);
    let (bounded, clipped) = bound_text(&stripped, EXCERPT_CHAR_CAP);
    let (excerpt, excerpt_clipped) = if bounded.trim().is_empty() {
        excerpt_for(card)
    } else {
        (bounded, clipped)
    };
    let raw_title = evidence
        .source_title
        .clone()
        .unwrap_or_else(|| card.title.clone());
    let (stripped_title, _) = strip_control_chars(&raw_title);
    SelectedDelta {
        id: String::new(),
        excerpt,
        trust: "external_untrusted".into(),
        source_ids: vec![card.stable_id.clone().unwrap_or_else(|| card.id.clone())],
        urls: vec![card.url.clone()],
        date_basis: DateBasis::Publication.as_str().to_string(),
        date_source: DATE_SOURCE_DOCUMENT_METADATA.to_string(),
        precision: DatePrecision::Unknown.as_str().to_string(),
        temporal_relationship: TemporalRelationship::Indeterminate.as_str().to_string(),
        cutoff_confidence: None,
        conflicted: false,
        payload_chars: 0,
        provenance: "live_checked".into(),
        edge_source_ids: Vec::new(),
        expanded: false,
        normalized_date: None,
        excerpt_clipped,
        source_truncated: evidence.source_truncated,
        source_title: bound_text(&stripped_title, 512).0,
        spans: evidence.spans.clone(),
        indexable: evidence.cacheable,
    }
}

pub(super) fn account_dates(
    cards: &[SourceCard],
    cutoff: Option<&ResolvedCutoff>,
    document_dates: &BTreeMap<String, CalendarDate>,
) -> DateAccounting {
    let mut accounting = DateAccounting {
        selected_cards: cards.len(),
        ..DateAccounting::default()
    };
    for card in cards {
        let date = card
            .metadata
            .published_at
            .as_deref()
            .and_then(calendar_date_from_provider_timestamp)
            .or_else(|| document_dates.get(&canonicalize_url(&card.url)).copied());
        let Some(date) = date else {
            accounting.undated += 1;
            continue;
        };
        accounting.dated += 1;
        if let Some(cutoff) = cutoff.filter(|item| item.date.precision != DatePrecision::Unknown) {
            let relation = compare_cutoff(&date, DateBasis::Publication, &cutoff.date);
            if relation == TemporalRelationship::OnOrBeforeCutoff {
                accounting.at_or_before_cutoff += 1;
            }
            if relation != TemporalRelationship::AfterCutoff {
                accounting.not_after_cutoff += 1;
            }
        }
    }
    accounting
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_dates_are_bounded_at_day_precision() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 31).expect("date");
        let tomorrow = parse_calendar_date("2027-01-01", DatePrecision::Day).expect("date");
        let later = parse_calendar_date("2027-01-02", DatePrecision::Day).expect("date");
        let old = parse_calendar_date("1989-12-31", DatePrecision::Day).expect("date");
        assert!(declared_date_in_bounds(&tomorrow, today));
        assert!(!declared_date_in_bounds(&later, today));
        assert!(!declared_date_in_bounds(&old, today));
        let month = parse_calendar_date("2027-01", DatePrecision::Month).expect("date");
        let next_month = parse_calendar_date("2027-02", DatePrecision::Month).expect("date");
        assert!(declared_date_in_bounds(&month, today));
        assert!(!declared_date_in_bounds(&next_month, today));
        let year = parse_calendar_date("2027", DatePrecision::Year).expect("date");
        let next_year = parse_calendar_date("2028", DatePrecision::Year).expect("date");
        assert!(declared_date_in_bounds(&year, today));
        assert!(!declared_date_in_bounds(&next_year, today));
    }
}
