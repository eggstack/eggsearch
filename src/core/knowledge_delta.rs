#![allow(missing_docs)]

use chrono::{Datelike, NaiveDate};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::core::error::{CoreError, CoreResult};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(inline)]
#[serde(rename_all = "snake_case")]
pub enum DatePrecision {
    Day,
    Month,
    Year,
    Unknown,
}

impl DatePrecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Month => "month",
            Self::Year => "year",
            Self::Unknown => "unknown",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "day" => Some(Self::Day),
            "month" => Some(Self::Month),
            "year" => Some(Self::Year),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }

    pub fn rank(self) -> u8 {
        match self {
            Self::Day => 3,
            Self::Month => 2,
            Self::Year => 1,
            Self::Unknown => 0,
        }
    }
}

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum DateBasis {
    Event,
    Publication,
    PageUpdate,
    FirstObserved,
    Unknown,
}

impl DateBasis {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Event => "event",
            Self::Publication => "publication",
            Self::PageUpdate => "page_update",
            Self::FirstObserved => "first_observed",
            Self::Unknown => "unknown",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "event" => Some(Self::Event),
            "publication" => Some(Self::Publication),
            "page_update" => Some(Self::PageUpdate),
            "first_observed" => Some(Self::FirstObserved),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TemporalRelationship {
    AfterCutoff,
    OnOrBeforeCutoff,
    Indeterminate,
}

impl TemporalRelationship {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AfterCutoff => "after_cutoff",
            Self::OnOrBeforeCutoff => "on_or_before_cutoff",
            Self::Indeterminate => "indeterminate",
        }
    }
}

/// The declaration source of a delta's date: the provider index timestamp.
pub const DATE_SOURCE_PROVIDER_INDEX: &str = "provider_index";

/// The declaration source of a delta's date: the fetched page itself.
pub const DATE_SOURCE_DOCUMENT_METADATA: &str = "document_metadata";

/// The cutoff disposition of a caller override that declared no date.
///
/// An undated declaration resolves no date, so it reports no cutoff date and is
/// never a resolved cutoff.
pub const CUTOFF_DISPOSITION_CALLER_DECLARED_UNKNOWN: &str = "caller_declared_unknown";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CalendarDate {
    pub year: i32,
    pub month: Option<u8>,
    pub day: Option<u8>,
    pub precision: DatePrecision,
}

impl CalendarDate {
    pub fn normalized(&self) -> Option<String> {
        match self.precision {
            DatePrecision::Day => Some(format!(
                "{:04}-{:02}-{:02}",
                self.year, self.month?, self.day?
            )),
            DatePrecision::Month => Some(format!("{:04}-{:02}", self.year, self.month?)),
            DatePrecision::Year => Some(format!("{:04}", self.year)),
            DatePrecision::Unknown => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DatedEvidence {
    pub date: CalendarDate,
    pub basis: DateBasis,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BasisJudgment {
    pub basis: DateBasis,
    pub relationship: TemporalRelationship,
    pub conflicted: bool,
    pub date: Option<CalendarDate>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Classification {
    pub judgments: Vec<BasisJudgment>,
    pub event_relationship: TemporalRelationship,
    pub event_missing: bool,
    pub event_conflicted: bool,
}

pub fn compare_cutoff(
    evidence: &CalendarDate,
    evidence_basis: DateBasis,
    cutoff: &CalendarDate,
) -> TemporalRelationship {
    if evidence_basis == DateBasis::Unknown
        || evidence.precision == DatePrecision::Unknown
        || cutoff.precision == DatePrecision::Unknown
    {
        return TemporalRelationship::Indeterminate;
    }
    let coarser = if evidence.precision.rank() <= cutoff.precision.rank() {
        evidence.precision
    } else {
        cutoff.precision
    };
    let Some(evidence_key) = period_key(evidence, coarser) else {
        return TemporalRelationship::Indeterminate;
    };
    let Some(cutoff_key) = period_key(cutoff, coarser) else {
        return TemporalRelationship::Indeterminate;
    };
    match evidence_key.cmp(&cutoff_key) {
        std::cmp::Ordering::Greater => TemporalRelationship::AfterCutoff,
        std::cmp::Ordering::Less => TemporalRelationship::OnOrBeforeCutoff,
        std::cmp::Ordering::Equal => {
            if coarser == DatePrecision::Day {
                TemporalRelationship::OnOrBeforeCutoff
            } else {
                TemporalRelationship::Indeterminate
            }
        }
    }
}

fn period_key(date: &CalendarDate, precision: DatePrecision) -> Option<(i32, u8, u8)> {
    match precision {
        DatePrecision::Year => Some((date.year, 0, 0)),
        DatePrecision::Month => Some((date.year, date.month?, 0)),
        DatePrecision::Day => Some((date.year, date.month?, date.day?)),
        DatePrecision::Unknown => None,
    }
}

pub fn classify(values: &[DatedEvidence], cutoff: &CalendarDate) -> Classification {
    let mut grouped: BTreeMap<DateBasis, Vec<CalendarDate>> = BTreeMap::new();
    for value in values {
        grouped.entry(value.basis).or_default().push(value.date);
    }
    let mut judgments = Vec::new();
    for basis in [
        DateBasis::Event,
        DateBasis::Publication,
        DateBasis::PageUpdate,
        DateBasis::FirstObserved,
        DateBasis::Unknown,
    ] {
        let Some(dates) = grouped.get(&basis) else {
            continue;
        };
        let mut normalized = Vec::new();
        let mut comparable = true;
        for date in dates {
            match date.normalized() {
                Some(value) => normalized.push((value, *date)),
                None => comparable = false,
            }
        }
        normalized.sort_by(|left, right| left.0.cmp(&right.0));
        normalized.dedup_by(|left, right| left.0 == right.0);
        if !comparable || normalized.len() != 1 {
            judgments.push(BasisJudgment {
                basis,
                relationship: TemporalRelationship::Indeterminate,
                conflicted: true,
                date: None,
            });
            continue;
        }
        let date = normalized[0].1;
        judgments.push(BasisJudgment {
            basis,
            relationship: compare_cutoff(&date, basis, cutoff),
            conflicted: false,
            date: Some(date),
        });
    }
    let event = judgments.iter().find(|item| item.basis == DateBasis::Event);
    let event_missing = event.is_none();
    let event_conflicted = event.is_some_and(|item| item.conflicted);
    let event_relationship = match event {
        Some(item) if !item.conflicted => item.relationship,
        _ => TemporalRelationship::Indeterminate,
    };
    Classification {
        judgments,
        event_relationship,
        event_missing,
        event_conflicted,
    }
}

pub fn reported_after_cutoff(classification: &Classification) -> Option<(DateBasis, CalendarDate)> {
    if let Some(event) = classification
        .judgments
        .iter()
        .find(|item| item.basis == DateBasis::Event)
    {
        if event.conflicted || event.relationship != TemporalRelationship::AfterCutoff {
            return None;
        }
        return event.date.map(|date| (DateBasis::Event, date));
    }
    for basis in [
        DateBasis::Publication,
        DateBasis::PageUpdate,
        DateBasis::FirstObserved,
    ] {
        if let Some(item) = classification
            .judgments
            .iter()
            .find(|item| item.basis == basis && !item.conflicted)
        {
            if item.relationship == TemporalRelationship::AfterCutoff {
                if let Some(date) = item.date {
                    return Some((basis, date));
                }
            }
        }
    }
    None
}

pub fn parse_calendar_date(raw: &str, precision: DatePrecision) -> Option<CalendarDate> {
    let trimmed = raw.trim();
    let date = match precision {
        DatePrecision::Day => parse_day(trimmed),
        DatePrecision::Month => parse_month(trimmed),
        DatePrecision::Year => parse_year(trimmed),
        DatePrecision::Unknown => None,
    }?;
    (date.normalized().as_deref() == Some(trimmed)).then_some(date)
}

/// Parse a date written at whatever precision its own text implies.
///
/// A fact recorded in the catalog carries its precision in its spelling, so the
/// text must normalize back to itself: `2026-09-02` is a day, `2026-09` a month,
/// and `2026` a year.
pub fn parse_implied_date(raw: &str) -> Option<CalendarDate> {
    let raw = raw.trim();
    let precision = match raw.len() {
        4 => DatePrecision::Year,
        7 => DatePrecision::Month,
        10 => DatePrecision::Day,
        _ => return None,
    };
    let date = parse_calendar_date(raw, precision)?;
    (date.normalized().as_deref() == Some(raw)).then_some(date)
}

/// Compare two dates by their normalized text, which orders year, then month,
/// then day because every component is zero-padded.
pub fn compare_dates(left: &CalendarDate, right: &CalendarDate) -> Option<std::cmp::Ordering> {
    Some(left.normalized()?.cmp(&right.normalized()?))
}

pub fn calendar_date_from_provider_timestamp(raw: &str) -> Option<CalendarDate> {
    let parsed = crate::core::source_card::parse_result_timestamp(raw)?;
    let date = parsed.get(..10)?;
    parse_day(date)
}

fn year_in_range(year: i32) -> Option<i32> {
    (1..=9999).contains(&year).then_some(year)
}

fn parse_day(raw: &str) -> Option<CalendarDate> {
    if raw.len() != 10 {
        return None;
    }
    let date = NaiveDate::parse_from_str(raw, "%Y-%m-%d").ok()?;
    let year = year_in_range(date.year())?;
    Some(CalendarDate {
        year,
        month: Some(date.month() as u8),
        day: Some(date.day() as u8),
        precision: DatePrecision::Day,
    })
}

fn parse_month(raw: &str) -> Option<CalendarDate> {
    if raw.len() != 7 || raw.as_bytes().get(4) != Some(&b'-') {
        return None;
    }
    let year = year_in_range(raw[..4].parse().ok()?)?;
    let month: u8 = raw[5..7].parse().ok()?;
    if !(1..=12).contains(&month) {
        return None;
    }
    Some(CalendarDate {
        year,
        month: Some(month),
        day: None,
        precision: DatePrecision::Month,
    })
}

fn parse_year(raw: &str) -> Option<CalendarDate> {
    if raw.len() != 4 {
        return None;
    }
    let year = year_in_range(raw.parse().ok()?)?;
    Some(CalendarDate {
        year,
        month: None,
        day: None,
        precision: DatePrecision::Year,
    })
}

pub fn next_day(date: NaiveDate) -> Option<NaiveDate> {
    date.succ_opt()
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct OperatorCutoff {
    pub date: String,
    pub precision: String,
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified_at: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeIndexConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default = "default_max_bytes")]
    pub max_bytes: u64,
    #[serde(default = "default_max_documents")]
    pub max_documents: u64,
    #[serde(default = "default_max_excerpt_chars")]
    pub max_excerpt_chars: usize,
    #[serde(default = "default_retention_days")]
    pub retention_days: u32,
}

fn default_max_bytes() -> u64 {
    64 * 1024 * 1024
}

fn default_max_documents() -> u64 {
    10_000
}

fn default_max_excerpt_chars() -> usize {
    500
}

fn default_retention_days() -> u32 {
    365
}

impl Default for KnowledgeIndexConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            path: None,
            max_bytes: default_max_bytes(),
            max_documents: default_max_documents(),
            max_excerpt_chars: default_max_excerpt_chars(),
            retention_days: default_retention_days(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeDeltaSection {
    #[serde(default)]
    pub cutoffs: BTreeMap<String, OperatorCutoff>,
    #[serde(default)]
    pub index: KnowledgeIndexConfig,
}

impl KnowledgeDeltaSection {
    pub fn validate(&self) -> CoreResult<()> {
        for (model, cutoff) in &self.cutoffs {
            if model.trim().is_empty() {
                return Err(CoreError::Config(
                    "[knowledge_delta.cutoffs] model id must be non-empty".to_string(),
                ));
            }
            let precision = DatePrecision::parse(&cutoff.precision).ok_or_else(|| {
                CoreError::Config(format!(
                    "[knowledge_delta.cutoffs.{model}] precision must be day, month, year, or unknown"
                ))
            })?;
            if precision != DatePrecision::Unknown
                && parse_calendar_date(&cutoff.date, precision).is_none()
            {
                return Err(CoreError::Config(format!(
                    "[knowledge_delta.cutoffs.{model}] date does not match precision {}",
                    precision.as_str()
                )));
            }
            if cutoff.source.trim().is_empty() {
                return Err(CoreError::Config(format!(
                    "[knowledge_delta.cutoffs.{model}] source must be non-empty"
                )));
            }
        }
        if self.index.max_bytes == 0 {
            return Err(CoreError::Config(
                "[knowledge_delta.index] max_bytes must be > 0".to_string(),
            ));
        }
        if self.index.max_documents == 0 {
            return Err(CoreError::Config(
                "[knowledge_delta.index] max_documents must be > 0".to_string(),
            ));
        }
        if self.index.max_excerpt_chars == 0 {
            return Err(CoreError::Config(
                "[knowledge_delta.index] max_excerpt_chars must be > 0".to_string(),
            ));
        }
        if let Some(path) = &self.index.path {
            if path.trim().is_empty() || path.contains('\0') {
                return Err(CoreError::Config(
                    "[knowledge_delta.index] path must be non-empty when set".to_string(),
                ));
            }
        }
        Ok(())
    }
}

pub const DEFAULT_MAX_ITEMS: usize = 8;
pub const DEFAULT_MAX_CHARS: usize = 6_000;
pub const MAX_SUBQUERIES: usize = 8;
pub const DEFAULT_SUBQUERIES: usize = 4;
pub const EXCERPT_CHAR_CAP: usize = 500;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedCutoff {
    pub date: CalendarDate,
    pub source: String,
    pub source_url: Option<String>,
    pub verified_at: Option<String>,
    pub origin: CutoffOrigin,
    pub reason: Option<String>,
    pub basis: CutoffBasis,
    pub confidence: CutoffConfidence,
    pub derivation: Option<CutoffDerivation>,
}

impl ResolvedCutoff {
    /// The temporal label a claim against this cutoff may carry.
    pub fn after_cutoff_relationship(&self) -> &'static str {
        match self.derivation.as_ref() {
            Some(derivation) if !derivation.supports_after_cutoff => "after_estimated_cutoff",
            _ => "after_cutoff",
        }
    }

    /// Whether the cutoff was derived rather than published.
    pub fn is_derived(&self) -> bool {
        self.basis == CutoffBasis::Derived
    }
}

fn published_confidence(origin: CutoffOrigin) -> CutoffConfidence {
    match origin {
        CutoffOrigin::ProviderOfficial => CutoffConfidence::High,
        CutoffOrigin::ModelsDev | CutoffOrigin::OpenRouter => CutoffConfidence::MediumHigh,
        CutoffOrigin::CallerOverride | CutoffOrigin::Operator | CutoffOrigin::Unknown => {
            CutoffConfidence::Unknown
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CutoffOrigin {
    CallerOverride,
    Operator,
    ProviderOfficial,
    ModelsDev,
    OpenRouter,
    Unknown,
}

impl CutoffOrigin {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CallerOverride => "caller_override",
            Self::Operator => "operator",
            Self::ProviderOfficial => "provider_official",
            Self::ModelsDev => "models_dev",
            Self::OpenRouter => "openrouter",
            Self::Unknown => "unknown",
        }
    }
}

/// One published cutoff the resolver may use, built from the bundled manifest.
///
/// The row is owned rather than `&'static str` so the table can be generated from
/// the manifest at first use instead of being hand-written per row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CutoffRow {
    pub model_id: String,
    pub aliases: Vec<String>,
    pub date: String,
    pub precision: DatePrecision,
    pub source: String,
    pub source_url: String,
    pub verified_at: String,
    pub origin: CutoffOrigin,
}

/// The origins a bundled table may hold, in resolution precedence order.
const TABLE_ORIGINS: [CutoffOrigin; 3] = [
    CutoffOrigin::ProviderOfficial,
    CutoffOrigin::ModelsDev,
    CutoffOrigin::OpenRouter,
];

fn origin_slot(origin: CutoffOrigin) -> Option<usize> {
    TABLE_ORIGINS.iter().position(|slot| *slot == origin)
}

pub fn model_id_normalization_candidates(model_id: &str) -> Vec<String> {
    let folded = model_id.trim().to_ascii_lowercase();
    if folded.is_empty() {
        return Vec::new();
    }
    let separators = [
        folded.clone(),
        folded.replace('.', "-"),
        folded.replace('-', "."),
    ];
    let mut candidates = Vec::new();
    for value in &separators {
        push_model_id_candidate(&mut candidates, value.clone());
    }
    for value in &separators {
        if let Some(value) = value.strip_prefix('~') {
            push_model_id_candidate(&mut candidates, value.to_string());
        }
    }
    let tilde_candidates = candidates.clone();
    for value in &tilde_candidates {
        if let Some(value) = value.strip_suffix(":free") {
            push_model_id_candidate(&mut candidates, value.to_string());
        }
    }
    let free_candidates = candidates.clone();
    for value in &free_candidates {
        if let Some((_, value)) = value.split_once('/') {
            push_model_id_candidate(&mut candidates, value.to_string());
        }
    }
    candidates
}

pub fn model_id_hint_spellings(model_id: &str) -> Vec<String> {
    let folded = model_id.trim().to_ascii_lowercase();
    if !folded.contains(' ') && !folded.contains('_') {
        return Vec::new();
    }
    let mut dashed = String::with_capacity(folded.len());
    let mut in_run = false;
    for ch in folded.chars() {
        if ch == ' ' || ch == '_' {
            if !in_run {
                dashed.push('-');
                in_run = true;
            }
        } else {
            dashed.push(ch);
            in_run = false;
        }
    }
    model_id_normalization_candidates(&dashed)
}

fn push_model_id_candidate(candidates: &mut Vec<String>, candidate: String) {
    if !candidate.is_empty() && !candidates.contains(&candidate) {
        candidates.push(candidate);
    }
}

/// The case-folded form of a model id or alias.
///
/// The fold is ASCII case only and trims the input, so it agrees with
/// `model_id_normalization_candidates` by construction rather than by a second
/// convention.
pub fn fold_model_key(key: &str) -> String {
    key.trim().to_ascii_lowercase()
}

/// The rows that carry a case-folded model id or alias.
///
/// A folded key names the rows that carry it. A key that names exactly one row
/// resolves to it; a key that names several is ambiguous, resolves to none of
/// them, and reports the colliding rows instead of choosing one.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FoldIndex {
    owners: HashMap<String, Vec<usize>>,
}

impl FoldIndex {
    /// Index one row under its model id and every alias it carries.
    pub fn add(&mut self, row: usize, model_id: &str, aliases: &[String]) {
        self.add_key(row, model_id);
        for alias in aliases {
            self.add_key(row, alias);
        }
    }

    fn add_key(&mut self, row: usize, key: &str) {
        let folded = fold_model_key(key);
        if folded.is_empty() {
            return;
        }
        let owners = self.owners.entry(folded).or_default();
        if !owners.contains(&row) {
            owners.push(row);
        }
    }

    /// The rows that carry `key`, empty when no row carries it.
    pub fn owners(&self, key: &str) -> &[usize] {
        self.owners
            .get(&fold_model_key(key))
            .map_or(&[], Vec::as_slice)
    }

    /// The row that carries `key`, when exactly one row does.
    pub fn unique(&self, key: &str) -> Option<usize> {
        match self.owners(key) {
            [owner] => Some(*owner),
            _ => None,
        }
    }

    /// The folded keys that name more than one row.
    pub fn ambiguous_keys(&self) -> BTreeSet<String> {
        self.owners
            .iter()
            .filter(|(_, owners)| owners.len() > 1)
            .map(|(key, _)| key.clone())
            .collect()
    }
}

/// The bundled cutoff rows a caller resolves against, indexed once.
///
/// The rows are projected from the embedded manifest at first use, so no row is
/// recorded twice. A model ID and every alias map to their row, which keeps
/// resolution off the linear scan a manifest-sized table would otherwise need.
#[derive(Debug, Default)]
pub struct CutoffTable {
    rows: Vec<CutoffRow>,
    indexes: Vec<HashMap<String, usize>>,
    folded: Vec<HashMap<String, Vec<usize>>>,
    ambiguous: BTreeSet<String>,
}

impl CutoffTable {
    pub fn from_rows(rows: Vec<CutoffRow>) -> Self {
        Self::from_rows_with_ambiguous_keys(rows, BTreeSet::new())
    }

    /// Build the table and refuse the folded keys the wider catalog calls ambiguous.
    ///
    /// The keys come from the catalog rather than from these rows, so a key that
    /// names one published row and one unpublished row stays refused on both
    /// lookup surfaces.
    pub fn from_rows_with_ambiguous_keys(
        rows: Vec<CutoffRow>,
        ambiguous: BTreeSet<String>,
    ) -> Self {
        let mut indexes: Vec<HashMap<String, usize>> =
            TABLE_ORIGINS.iter().map(|_| HashMap::new()).collect();
        let mut folded: Vec<HashMap<String, Vec<usize>>> =
            TABLE_ORIGINS.iter().map(|_| HashMap::new()).collect();
        for (position, row) in rows.iter().enumerate() {
            let Some(slot) = origin_slot(row.origin) else {
                continue;
            };
            let index = &mut indexes[slot];
            index.entry(row.model_id.clone()).or_insert(position);
            for alias in &row.aliases {
                index.entry(alias.clone()).or_insert(position);
            }
            let folded_index = &mut folded[slot];
            for key in
                std::iter::once(row.model_id.as_str()).chain(row.aliases.iter().map(String::as_str))
            {
                let owners = folded_index.entry(fold_model_key(key)).or_default();
                if !owners.contains(&position) {
                    owners.push(position);
                }
            }
        }
        Self {
            rows,
            indexes,
            folded,
            ambiguous,
        }
    }

    pub fn rows(&self) -> &[CutoffRow] {
        &self.rows
    }

    /// The row published for `model_id` at one origin tier.
    pub fn lookup(&self, model_id: &str, origin: CutoffOrigin) -> Option<&CutoffRow> {
        self.lookup_exact(model_id, origin).or_else(|| {
            model_id_normalization_candidates(model_id)
                .iter()
                .find_map(|candidate| self.lookup_folded(candidate, origin))
        })
    }

    fn lookup_exact(&self, model_id: &str, origin: CutoffOrigin) -> Option<&CutoffRow> {
        let slot = origin_slot(origin)?;
        let position = *self.indexes.get(slot)?.get(model_id)?;
        self.rows.get(position)
    }

    /// The row a folded key names, when it names exactly one row at that origin.
    ///
    /// A key the catalog calls ambiguous names no row here either, so the two
    /// lookup surfaces refuse the same spellings.
    fn lookup_folded(&self, key: &str, origin: CutoffOrigin) -> Option<&CutoffRow> {
        let slot = origin_slot(origin)?;
        let folded = fold_model_key(key);
        if self.ambiguous.contains(&folded) {
            return None;
        }
        let owners = self.folded.get(slot)?.get(&folded)?;
        match owners.as_slice() {
            [position] => self.rows.get(*position),
            _ => None,
        }
    }

    /// The newest `verified_at` day the table carries.
    pub fn as_of(&self) -> Option<&str> {
        self.rows.iter().map(|row| row.verified_at.as_str()).max()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Whether a cutoff was published by its source, derived from a bound, or supplied by the caller.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CutoffBasis {
    Published,
    Derived,
    CallerOverride,
}

impl CutoffBasis {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Published => "published",
            Self::Derived => "derived",
            Self::CallerOverride => "caller_override",
        }
    }
}

/// How strongly the evidence supports an operational cutoff.
#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum CutoffConfidence {
    High,
    MediumHigh,
    Medium,
    Low,
    Unknown,
}

impl CutoffConfidence {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::MediumHigh => "medium_high",
            Self::Medium => "medium",
            Self::Low => "low",
            Self::Unknown => "unknown",
        }
    }
}

/// Version of the derivation policy table. Changing an offset requires a bump.
pub const CUTOFF_POLICY_VERSION: u32 = 1;

/// Reduction applied when a vendor collection end is used as an estimate
/// rather than as a bound. The default ladder uses the collection end as-is.
pub const COLLECTION_RESOLUTION_DAYS: i64 = 45;

/// Margin added to a measured knowledge horizon before it may bound a claim.
pub const MEASURED_MARGIN_DAYS: i64 = 30;

/// Retrieval-only widening applied to a derived cutoff's search window.
pub const SEARCH_WINDOW_PAD_DAYS: i64 = 183;

/// One dated fact a cutoff may rest on.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CutoffFact {
    pub date: CalendarDate,
    pub origin: CutoffOrigin,
    pub source: String,
    pub source_url: Option<String>,
    pub verified_at: Option<String>,
}

/// The facts recorded for one model, in the order the ladder prefers them.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CutoffFacts {
    pub published: Option<CutoffFact>,
    pub collection_end: Option<CutoffFact>,
    pub release_date: Option<CutoffFact>,
    pub measured_horizon: Option<CutoffFact>,
    pub parent_cutoff: Option<CutoffFact>,
    pub family_first_release: Option<CutoffFact>,
    pub conflicted: bool,
}

/// The policy and fixed offset that produced a derived cutoff.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CutoffDerivation {
    pub policy: &'static str,
    pub policy_version: u32,
    pub offset_days: i64,
    pub confidence: CutoffConfidence,
    pub supports_after_cutoff: bool,
    pub inputs: BTreeMap<&'static str, String>,
}

/// A cutoff derived from a fact that bounds the model's true cutoff.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DerivedCutoff {
    pub fact: CutoffFact,
    pub derivation: CutoffDerivation,
}

/// Which resolution policy the caller selected.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CutoffPolicy {
    UpperBound,
    PublishedOnly,
}

impl CutoffPolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::UpperBound => "upper_bound",
            Self::PublishedOnly => "published_only",
        }
    }
}

/// Shift a calendar date by whole days.
///
/// Only a day-precision date can be shifted: a coarser date names a period, and
/// moving it by a fixed number of days would invent a precision it does not
/// carry. A zero offset returns the date unchanged.
pub fn shift_days(date: &CalendarDate, days: i64) -> Option<CalendarDate> {
    if days == 0 {
        return Some(*date);
    }
    if date.precision != DatePrecision::Day {
        return None;
    }
    let naive = NaiveDate::from_ymd_opt(date.year, u32::from(date.month?), u32::from(date.day?))?;
    let shifted = naive.checked_add_signed(chrono::Duration::days(days))?;
    Some(CalendarDate {
        year: shifted.year(),
        month: Some(shifted.month() as u8),
        day: Some(shifted.day() as u8),
        precision: DatePrecision::Day,
    })
}

/// The collection-end rung, as a bound or as a labelled estimate.
///
/// The bound is the fact itself. The estimate subtracts
/// `COLLECTION_RESOLUTION_DAYS`, which is why only the bound may support an
/// `after_cutoff` claim.
pub fn resolve_collection_end(fact: &CutoffFact, reduced: bool) -> Option<DerivedCutoff> {
    if !reduced {
        return Some(derive_from(
            fact,
            "collection_end",
            "collection_end_upper_bound",
            0,
            CutoffConfidence::MediumHigh,
            true,
        ));
    }
    let date = shift_days(&fact.date, -COLLECTION_RESOLUTION_DAYS)?;
    Some(derive_from(
        &CutoffFact {
            date,
            ..fact.clone()
        },
        "collection_end",
        "collection_end_resolved",
        COLLECTION_RESOLUTION_DAYS,
        CutoffConfidence::Low,
        false,
    ))
}

/// Derive an operational cutoff from the best admissible fact.
///
/// The ladder prefers a published cutoff, then a vendor collection end, then a
/// model release date, each of which bounds the true cutoff and may support an
/// `after_cutoff` claim. A measured horizon with its margin, a parent model's
/// cutoff, and a family's first release are lower bounds, so they may support
/// only `after_estimated_cutoff`. A model with no fact derives nothing, and a
/// recorded conflict never resolves.
pub fn derive_cutoff(facts: &CutoffFacts) -> Option<DerivedCutoff> {
    if facts.conflicted {
        return None;
    }
    if let Some(fact) = facts.collection_end.as_ref() {
        return resolve_collection_end(fact, false);
    }
    if let Some(fact) = facts.release_date.as_ref() {
        return Some(derive_from(
            fact,
            "release_date",
            "release_date_upper_bound",
            0,
            CutoffConfidence::Medium,
            true,
        ));
    }
    if let Some(fact) = facts.measured_horizon.as_ref() {
        if let Some(date) = shift_days(&fact.date, MEASURED_MARGIN_DAYS) {
            return Some(derive_from(
                &CutoffFact {
                    date,
                    ..fact.clone()
                },
                "measured_horizon",
                "measured_horizon_margin",
                MEASURED_MARGIN_DAYS,
                CutoffConfidence::Low,
                false,
            ));
        }
    }
    if let Some(fact) = facts.parent_cutoff.as_ref() {
        return Some(derive_from(
            fact,
            "parent_cutoff",
            "parent_cutoff_lower_bound",
            0,
            CutoffConfidence::Low,
            false,
        ));
    }
    facts.family_first_release.as_ref().map(|fact| {
        derive_from(
            fact,
            "family_first_release",
            "family_first_release_lower_bound",
            0,
            CutoffConfidence::Low,
            false,
        )
    })
}

fn derive_from(
    fact: &CutoffFact,
    input_key: &'static str,
    policy: &'static str,
    offset_days: i64,
    confidence: CutoffConfidence,
    supports_after_cutoff: bool,
) -> DerivedCutoff {
    let mut inputs = BTreeMap::new();
    if let Some(normalized) = fact.date.normalized() {
        inputs.insert(input_key, normalized);
    }
    DerivedCutoff {
        fact: fact.clone(),
        derivation: CutoffDerivation {
            policy,
            policy_version: CUTOFF_POLICY_VERSION,
            offset_days,
            confidence,
            supports_after_cutoff,
            inputs,
        },
    }
}

pub fn resolve_cutoff(
    model_id: Option<&str>,
    caller: Option<&ResolvedCutoff>,
    operator: &BTreeMap<String, OperatorCutoff>,
    table: &CutoffTable,
    facts: Option<&CutoffFacts>,
    policy: CutoffPolicy,
) -> Option<ResolvedCutoff> {
    resolve_cutoff_with_facts(
        model_id,
        caller,
        operator,
        table,
        policy,
        |_candidate, _folded| facts.cloned(),
    )
}

pub fn resolve_cutoff_with_facts<F>(
    model_id: Option<&str>,
    caller: Option<&ResolvedCutoff>,
    operator: &BTreeMap<String, OperatorCutoff>,
    table: &CutoffTable,
    policy: CutoffPolicy,
    mut facts_for: F,
) -> Option<ResolvedCutoff>
where
    F: FnMut(&str, bool) -> Option<CutoffFacts>,
{
    if let Some(caller) = caller {
        return Some(caller.clone());
    }
    let model_id = model_id.map(str::trim).filter(|value| !value.is_empty())?;
    let mut candidates: Vec<(String, bool)> = vec![(model_id.to_string(), false)];
    let mut normalized: Vec<String> = Vec::new();
    for candidate in model_id_normalization_candidates(model_id) {
        if !normalized.contains(&candidate) {
            normalized.push(candidate.clone());
            candidates.push((candidate, true));
        }
    }
    for (candidate, folded) in &candidates {
        if let Some(entry) = operator.get(candidate) {
            let precision = DatePrecision::parse(&entry.precision)?;
            let date = parse_calendar_date(&entry.date, precision)?;
            return Some(ResolvedCutoff {
                date,
                source: entry.source.clone(),
                source_url: None,
                verified_at: entry.verified_at.clone(),
                origin: CutoffOrigin::Operator,
                reason: None,
                basis: CutoffBasis::Published,
                confidence: CutoffConfidence::Unknown,
                derivation: None,
            });
        }
        for origin in TABLE_ORIGINS {
            let row = if *folded {
                table.lookup_folded(candidate, origin)
            } else {
                table.lookup_exact(candidate, origin)
            };
            if let Some(row) = row {
                let date = parse_calendar_date(&row.date, row.precision)?;
                return Some(ResolvedCutoff {
                    date,
                    source: row.source.clone(),
                    source_url: Some(row.source_url.clone()),
                    verified_at: Some(row.verified_at.clone()),
                    origin: row.origin,
                    reason: None,
                    basis: CutoffBasis::Published,
                    confidence: published_confidence(row.origin),
                    derivation: None,
                });
            }
        }
        if let Some(facts) = facts_for(candidate, *folded) {
            if facts.conflicted || policy == CutoffPolicy::PublishedOnly {
                return None;
            }
            let derived = derive_cutoff(&facts)?;
            return Some(ResolvedCutoff {
                date: derived.fact.date,
                source: derived.fact.source,
                source_url: derived.fact.source_url,
                verified_at: derived.fact.verified_at,
                origin: derived.fact.origin,
                reason: None,
                basis: CutoffBasis::Derived,
                confidence: derived.derivation.confidence,
                derivation: Some(derived.derivation),
            });
        }
    }
    None
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, JsonSchema)]
#[schemars(inline)]
pub struct CutoffOverrideInput {
    /// YYYY-MM-DD for day (e.g. 2025-06-01), YYYY-MM for month, YYYY for year; optional/null for unknown, ignored if supplied.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[schemars(with = "Option<String>")]
    pub date: String,
    /// Accepted: day, month, year, unknown.
    #[schemars(with = "DatePrecision")]
    pub precision: String,
    /// Cutoff source.
    pub source: String,
    /// Override reason.
    pub reason: String,
}

const OVERRIDE_DATE_ACCEPTED: [&str; 3] = [
    "YYYY-MM-DD (precision day)",
    "YYYY-MM (precision month)",
    "YYYY (precision year)",
];
const OVERRIDE_PRECISION_ACCEPTED: [&str; 4] = ["day", "month", "year", "unknown"];

fn expected_one_of(accepted: &[&str]) -> String {
    accepted
        .iter()
        .map(|value| format!("`{value}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn override_field_error(prefix: &str, field: &str, accepted: &[&str]) -> String {
    format!(
        "{prefix} field `cutoff_override.{field}`; expected one of {}",
        expected_one_of(accepted)
    )
}

fn required_override_string<E: serde::de::Error>(
    object: &serde_json::Map<String, serde_json::Value>,
    field: &str,
    accepted: &[&str],
) -> Result<String, E> {
    match object.get(field) {
        None => Err(E::custom(override_field_error("missing", field, accepted))),
        Some(serde_json::Value::String(value)) => Ok(value.clone()),
        Some(_) => Err(E::custom(override_field_error("invalid", field, accepted))),
    }
}

impl<'de> Deserialize<'de> for CutoffOverrideInput {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        let Some(object) = value.as_object() else {
            return Err(serde::de::Error::custom(format!(
                "invalid field `cutoff_override`; expected one of {}",
                expected_one_of(&["object with date, precision, source, reason"])
            )));
        };
        let date = match object.get("date") {
            None | Some(serde_json::Value::Null) => String::new(),
            Some(serde_json::Value::String(date)) => date.clone(),
            Some(_) => {
                return Err(serde::de::Error::custom(override_field_error(
                    "invalid",
                    "date",
                    &OVERRIDE_DATE_ACCEPTED,
                )))
            }
        };
        let precision =
            required_override_string(object, "precision", &OVERRIDE_PRECISION_ACCEPTED)?;
        let source = required_override_string(object, "source", &["non-empty source"])?;
        let reason = required_override_string(object, "reason", &["non-empty reason"])?;
        Ok(Self {
            date,
            precision,
            source,
            reason,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RefreshMode {
    Live,
    PreferLive,
    Index,
}

impl RefreshMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::PreferLive => "prefer_live",
            Self::Index => "index",
        }
    }

    pub fn reads_index(self) -> bool {
        matches!(self, Self::PreferLive | Self::Index)
    }

    pub fn searches_live(self) -> bool {
        matches!(self, Self::Live | Self::PreferLive)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidatedBriefRequest {
    pub topic: String,
    pub model_id: Option<String>,
    pub caller_cutoff: Option<ResolvedCutoff>,
    pub max_items: usize,
    pub max_chars: usize,
    pub refresh: RefreshMode,
    pub retain: bool,
    pub related_topics: bool,
    pub language: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BriefInputError {
    EmptyTopic,
    MalformedOverride(String),
    InvalidCutoffPrecision,
    UnknownRefresh(String),
    UnknownCutoffPolicy(String),
    NonPositiveBound(&'static str),
}

impl BriefInputError {
    pub fn message(&self) -> String {
        match self {
            Self::EmptyTopic => "topic must be non-empty".to_string(),
            Self::MalformedOverride(detail) => format!("cutoff_override: {detail}"),
            Self::InvalidCutoffPrecision => {
                "cutoff_override: precision must be day, month, year, or unknown".to_string()
            }
            Self::UnknownRefresh(value) => {
                format!("refresh must be live, prefer_live, or index, not {value:?}")
            }
            Self::UnknownCutoffPolicy(value) => {
                format!("cutoff_policy must be upper_bound or published_only, not {value:?}")
            }
            Self::NonPositiveBound(field) => format!("{field} must be > 0"),
        }
    }
}

pub fn parse_refresh(raw: Option<&str>) -> Result<RefreshMode, BriefInputError> {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        None | Some("live") => Ok(RefreshMode::Live),
        Some("prefer_live") => Ok(RefreshMode::PreferLive),
        Some("index") => Ok(RefreshMode::Index),
        Some(other) => Err(BriefInputError::UnknownRefresh(other.to_string())),
    }
}

/// Parse the caller's cutoff policy, defaulting to the upper-bound ladder.
pub fn parse_cutoff_policy(raw: Option<&str>) -> Result<CutoffPolicy, BriefInputError> {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        None | Some("upper_bound") => Ok(CutoffPolicy::UpperBound),
        Some("published_only") => Ok(CutoffPolicy::PublishedOnly),
        Some(other) => Err(BriefInputError::UnknownCutoffPolicy(other.to_string())),
    }
}

pub fn parse_caller_override(
    input: &CutoffOverrideInput,
) -> Result<ResolvedCutoff, BriefInputError> {
    if input.reason.trim().is_empty() {
        return Err(BriefInputError::MalformedOverride(
            "reason must be non-empty".to_string(),
        ));
    }
    if input.source.trim().is_empty() {
        return Err(BriefInputError::MalformedOverride(
            "source must be non-empty".to_string(),
        ));
    }
    let source_key = input.source.trim().to_ascii_lowercase().replace('-', "_");
    if source_key == "provider_official" || source_key == "official" {
        return Err(BriefInputError::MalformedOverride(
            "must not be labeled provider-official".to_string(),
        ));
    }
    let precision =
        DatePrecision::parse(&input.precision).ok_or(BriefInputError::InvalidCutoffPrecision)?;
    let date = if precision == DatePrecision::Unknown {
        CalendarDate {
            year: 0,
            month: None,
            day: None,
            precision,
        }
    } else {
        parse_calendar_date(&input.date, precision).ok_or_else(|| {
            BriefInputError::MalformedOverride("date does not match precision".to_string())
        })?
    };
    Ok(ResolvedCutoff {
        date,
        source: input.source.trim().to_string(),
        source_url: None,
        verified_at: None,
        origin: CutoffOrigin::CallerOverride,
        reason: Some(input.reason.trim().to_string()),
        basis: CutoffBasis::CallerOverride,
        confidence: CutoffConfidence::Unknown,
        derivation: None,
    })
}

pub fn bound_items(raw: Option<usize>) -> Result<usize, BriefInputError> {
    match raw {
        None => Ok(DEFAULT_MAX_ITEMS),
        Some(0) => Err(BriefInputError::NonPositiveBound("max_items")),
        Some(value) => Ok(value.min(DEFAULT_MAX_ITEMS)),
    }
}

pub fn bound_chars(raw: Option<usize>) -> Result<usize, BriefInputError> {
    match raw {
        None => Ok(DEFAULT_MAX_CHARS),
        Some(0) => Err(BriefInputError::NonPositiveBound("max_chars")),
        Some(value) => Ok(value.min(DEFAULT_MAX_CHARS)),
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn row(model_id: &str, origin: CutoffOrigin) -> CutoffRow {
        CutoffRow {
            model_id: model_id.to_string(),
            aliases: Vec::new(),
            date: "2025-04-30".to_string(),
            precision: DatePrecision::Day,
            source: "test".to_string(),
            source_url: "https://example.invalid/model".to_string(),
            verified_at: "2025-05-01".to_string(),
            origin,
        }
    }

    #[test]
    fn fold_model_key_trims_and_lowercases() {
        assert_eq!(fold_model_key("  MiniMax-M2 "), "minimax-m2");
        assert_eq!(fold_model_key("QWEN3-14B"), "qwen3-14b");
        assert_eq!(fold_model_key("   "), "");
    }

    #[test]
    fn hint_spellings_map_space_and_underscore_runs_to_dashes() {
        assert_eq!(
            model_id_hint_spellings("  GPT__5   5.5  "),
            vec!["gpt-5-5.5", "gpt-5-5-5", "gpt.5.5.5"]
        );
        assert_eq!(
            model_id_hint_spellings("claude sonnet 5.5"),
            vec![
                "claude-sonnet-5.5",
                "claude-sonnet-5-5",
                "claude.sonnet.5.5"
            ]
        );
        assert!(model_id_hint_spellings("gpt-5.5").is_empty());
        assert!(model_id_hint_spellings("claude-sonnet-5-5").is_empty());
        assert_eq!(
            model_id_normalization_candidates("gpt 5.5"),
            vec!["gpt 5.5", "gpt 5-5"]
        );
        assert_eq!(
            model_id_normalization_candidates("gpt_5.5"),
            vec!["gpt_5.5", "gpt_5-5"]
        );
    }

    #[test]
    fn a_folded_key_that_names_one_row_resolves_it() {
        let table = CutoffTable::from_rows(vec![row("MiniMax-M2", CutoffOrigin::ProviderOfficial)]);
        for spelling in ["MiniMax-M2", "minimax-m2", "MINIMAX-M2"] {
            let found = table.lookup(spelling, CutoffOrigin::ProviderOfficial);
            assert_eq!(
                found.map(|entry| entry.model_id.as_str()),
                Some("MiniMax-M2"),
                "spelling {spelling} did not resolve the folded row"
            );
        }
    }

    #[test]
    fn a_folded_key_that_names_two_rows_resolves_nothing() {
        let table = CutoffTable::from_rows(vec![
            row("Qwen3-14B", CutoffOrigin::ProviderOfficial),
            row("qwen3-14b", CutoffOrigin::ProviderOfficial),
        ]);
        assert_eq!(
            table
                .lookup("Qwen3-14B", CutoffOrigin::ProviderOfficial)
                .map(|e| e.model_id.as_str()),
            Some("Qwen3-14B")
        );
        assert_eq!(
            table
                .lookup("qwen3-14b", CutoffOrigin::ProviderOfficial)
                .map(|e| e.model_id.as_str()),
            Some("qwen3-14b")
        );
        assert!(table
            .lookup("QWEN3-14B", CutoffOrigin::ProviderOfficial)
            .is_none());
    }

    #[test]
    fn an_ambiguous_catalog_key_is_refused_on_every_origin() {
        let table = CutoffTable::from_rows_with_ambiguous_keys(
            vec![row("Qwen3-14B", CutoffOrigin::ProviderOfficial)],
            BTreeSet::from(["qwen3-14b".to_string()]),
        );
        assert_eq!(
            table
                .lookup("Qwen3-14B", CutoffOrigin::ProviderOfficial)
                .map(|e| e.model_id.as_str()),
            Some("Qwen3-14B")
        );
        assert!(table
            .lookup("qwen3-14b", CutoffOrigin::ProviderOfficial)
            .is_none());
        assert!(table
            .lookup("QWEN3-14B", CutoffOrigin::ProviderOfficial)
            .is_none());
    }

    #[test]
    fn caller_override_basis_serializes_as_caller_override() {
        assert_eq!(
            serde_json::to_string(&CutoffBasis::CallerOverride).unwrap(),
            "\"caller_override\""
        );
        assert_eq!(CutoffBasis::CallerOverride.as_str(), "caller_override");
    }

    #[test]
    fn a_folded_key_is_resolved_per_origin() {
        let table = CutoffTable::from_rows(vec![
            row("MiniMax-M2", CutoffOrigin::ProviderOfficial),
            row("minimax-m2", CutoffOrigin::ModelsDev),
        ]);
        assert_eq!(
            table
                .lookup("minimax-m2", CutoffOrigin::ProviderOfficial)
                .map(|e| e.model_id.as_str()),
            Some("MiniMax-M2")
        );
        assert_eq!(
            table
                .lookup("minimax-m2", CutoffOrigin::ModelsDev)
                .map(|e| e.model_id.as_str()),
            Some("minimax-m2")
        );
        assert_eq!(
            table
                .lookup("MINIMAX-M2", CutoffOrigin::ProviderOfficial)
                .map(|e| e.model_id.as_str()),
            Some("MiniMax-M2")
        );
        assert_eq!(
            table
                .lookup("MINIMAX-M2", CutoffOrigin::ModelsDev)
                .map(|e| e.model_id.as_str()),
            Some("minimax-m2")
        );
    }
}
