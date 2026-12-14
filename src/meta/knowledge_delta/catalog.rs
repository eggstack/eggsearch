use std::collections::{BTreeSet, HashSet};
use std::fmt;
use std::sync::OnceLock;

use crate::core::knowledge_delta::{
    compare_dates, model_id_hint_spellings, model_id_normalization_candidates, parse_calendar_date,
    parse_implied_date, CalendarDate, CutoffFact, CutoffFacts, CutoffOrigin, CutoffRow,
    CutoffTable, DatePrecision, FoldIndex,
};
use std::cmp::Ordering;

/// One bundled model record.
///
/// The cutoff fields describe what a source published. The fact fields describe
/// what bounds the cutoff when nothing was published; each names the source it
/// came from so a derived cutoff never borrows the published row's provenance.
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogEntry {
    pub model_id: String,
    pub aliases: Vec<String>,
    pub date: String,
    pub precision: String,
    pub source: String,
    pub source_url: String,
    pub verified_at: String,
    pub origin: String,
    pub status: String,
    pub note: String,
    #[serde(default)]
    pub release_date: Option<String>,
    #[serde(default)]
    pub family: Option<String>,
    #[serde(default)]
    pub parent_model_id: Option<String>,
    #[serde(default)]
    pub measured_horizon: Option<String>,
    #[serde(default)]
    pub fact_origin: Option<String>,
    #[serde(default)]
    pub facts_as_of: Option<String>,
    /// How the recorded value was confirmed: `official_confirmed`,
    /// `secondary_agreement`, or `secondary_single`.
    #[serde(default)]
    pub corroboration: Option<String>,
}

/// Statuses whose row supplies a published cutoff to the resolver.
const PUBLISHED_STATUSES: [&str; 2] = ["verified", "secondary_published"];

/// Secondary origins may never claim vendor-official provenance.
const SECONDARY_CORROBORATION: [&str; 2] = ["secondary_agreement", "secondary_single"];

/// Bound on the embedded manifest, checked at validation time.
pub const MAX_MANIFEST_BYTES: usize = 512 * 1024;

impl CatalogEntry {
    /// The bounding facts this row records, ignoring their provenance.
    fn fact_dates(&self) -> impl Iterator<Item = (&'static str, &str)> {
        [
            ("release_date", self.release_date.as_deref()),
            ("measured_horizon", self.measured_horizon.as_deref()),
        ]
        .into_iter()
        .filter_map(|(field, raw)| raw.map(|raw| (field, raw)))
    }

    fn fact_cutoff_origin(&self) -> Option<CutoffOrigin> {
        match self.fact_origin.as_deref()? {
            "provider_official" => Some(CutoffOrigin::ProviderOfficial),
            "models_dev" => Some(CutoffOrigin::ModelsDev),
            "openrouter" => Some(CutoffOrigin::OpenRouter),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
#[serde(from = "CatalogEntries")]
pub struct Catalog {
    pub entries: Vec<CatalogEntry>,
    fold: FoldIndex,
}

type CatalogEntries = Vec<CatalogEntry>;

impl From<CatalogEntries> for Catalog {
    fn from(entries: CatalogEntries) -> Self {
        let mut fold = FoldIndex::default();
        for (position, entry) in entries.iter().enumerate() {
            fold.add(position, &entry.model_id, &entry.aliases);
        }
        Self { entries, fold }
    }
}

/// How a model id resolved against the catalog.
///
/// An id that names one row resolves to it. An id whose case-folded key names
/// several rows resolves to none of them: the colliding spellings are the
/// answer, and no row's status is adopted.
#[derive(Clone, Debug)]
pub enum CatalogMatch<'a> {
    Resolved(&'a CatalogEntry),
    Ambiguous(Vec<&'a CatalogEntry>),
    Unresolved,
}

impl<'a> CatalogMatch<'a> {
    /// The row the id named, when it named one.
    pub fn entry(&self) -> Option<&'a CatalogEntry> {
        match self {
            Self::Resolved(entry) => Some(entry),
            _ => None,
        }
    }

    /// The conflicted row the id named, when it named one.
    pub fn conflicted_entry(&self) -> Option<&'a CatalogEntry> {
        match self {
            Self::Resolved(entry) if entry.status == "unresolved_conflict" => Some(entry),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogProblem {
    pub model_id: String,
    message: String,
}

impl CatalogProblem {
    fn new(model_id: &str, details: impl fmt::Display) -> Self {
        Self {
            model_id: model_id.to_string(),
            message: format!("model_id '{model_id}': {details}"),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for CatalogProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Catalog {
    pub fn embedded() -> &'static Self {
        static CATALOG: OnceLock<Catalog> = OnceLock::new();
        CATALOG.get_or_init(|| {
            serde_json::from_str(include_str!("catalog.json"))
                .expect("bundled knowledge-delta catalog JSON must parse")
        })
    }

    pub fn verified_rows(&self) -> impl Iterator<Item = &CatalogEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.status == "verified")
    }

    /// Find a row by its model ID or by one of its aliases.
    ///
    /// An exact id or alias wins. A normalized candidate resolves only when its
    /// case-folded key names exactly one row; a key that names several rows is
    /// ambiguous and resolves to none of them.
    pub fn entry(&self, model_id: &str) -> Option<&CatalogEntry> {
        self.resolve(model_id).entry()
    }

    /// Resolve a model id against the catalog.
    ///
    /// The lookup order is the exact id, the exact alias, and then the
    /// normalized candidates, each of which resolves only through a folded key
    /// that names one row.
    pub fn resolve(&self, model_id: &str) -> CatalogMatch<'_> {
        if let Some(entry) = self.entry_exact(model_id) {
            return CatalogMatch::Resolved(entry);
        }
        for candidate in model_id_normalization_candidates(model_id) {
            match self.folded_match(&candidate) {
                CatalogMatch::Resolved(entry) => return CatalogMatch::Resolved(entry),
                CatalogMatch::Ambiguous(rows) => return CatalogMatch::Ambiguous(rows),
                CatalogMatch::Unresolved => {}
            }
        }
        CatalogMatch::Unresolved
    }

    fn folded_match(&self, key: &str) -> CatalogMatch<'_> {
        let owners = self.fold.owners(key);
        match owners {
            [owner] => CatalogMatch::Resolved(&self.entries[*owner]),
            [] => CatalogMatch::Unresolved,
            _ => {
                CatalogMatch::Ambiguous(owners.iter().map(|owner| &self.entries[*owner]).collect())
            }
        }
    }

    /// The candidate names for an id that resolved to no row.
    ///
    /// An ambiguous id names the colliding spellings; an unknown id keeps the
    /// near-miss list.
    pub fn candidates_for(
        &self,
        model_id: &str,
        matched: &CatalogMatch<'_>,
    ) -> Option<Vec<String>> {
        match matched {
            CatalogMatch::Resolved(_) => None,
            CatalogMatch::Ambiguous(rows) => {
                let mut names: Vec<String> =
                    rows.iter().map(|entry| entry.model_id.clone()).collect();
                names.sort();
                names.dedup();
                names.truncate(3);
                Some(names)
            }
            CatalogMatch::Unresolved => {
                let names = self.candidates(model_id);
                if names.is_empty() {
                    None
                } else {
                    Some(names)
                }
            }
        }
    }

    /// The folded keys that name more than one catalog row.
    pub fn ambiguous_folded_keys(&self) -> BTreeSet<String> {
        self.fold.ambiguous_keys()
    }

    pub fn candidates(&self, model_id: &str) -> Vec<String> {
        let direct = self.candidates_for_forms(model_id_normalization_candidates(model_id));
        if !direct.is_empty() {
            return direct;
        }
        let hint_forms = model_id_hint_spellings(model_id);
        if hint_forms.is_empty() {
            Vec::new()
        } else {
            self.candidates_for_forms(hint_forms)
        }
    }

    fn candidates_for_forms(&self, input_forms: Vec<String>) -> Vec<String> {
        self.entries
            .iter()
            .filter(|entry| {
                let entry_forms = model_id_normalization_candidates(&entry.model_id);
                input_forms.iter().any(|input| {
                    entry_forms.iter().any(|candidate| {
                        candidate == input
                            || candidate.starts_with(input)
                            || input.starts_with(candidate)
                    })
                })
            })
            .map(|entry| entry.model_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .take(3)
            .collect()
    }

    /// The facts that bound one model's cutoff, in the order the ladder prefers them.
    ///
    /// A known row with no recorded fact yields an empty set, which derives
    /// nothing; an unknown model yields `None`. A row marked
    /// `unresolved_conflict` keeps its facts and refuses to resolve.
    pub fn facts(&self, model_id: &str) -> Option<CutoffFacts> {
        self.entry(model_id)
            .map(|entry| self.facts_for_entry(entry))
    }

    pub(crate) fn facts_exact(&self, model_id: &str) -> Option<CutoffFacts> {
        self.entry_exact(model_id)
            .map(|entry| self.facts_for_entry(entry))
    }

    /// The facts a normalized candidate names, when its folded key names one row.
    pub(crate) fn facts_folded(&self, key: &str) -> Option<CutoffFacts> {
        match self.folded_match(key) {
            CatalogMatch::Resolved(entry) => Some(self.facts_for_entry(entry)),
            _ => None,
        }
    }

    fn entry_exact(&self, model_id: &str) -> Option<&CatalogEntry> {
        self.entries
            .iter()
            .find(|entry| entry.model_id == model_id)
            .or_else(|| {
                self.entries
                    .iter()
                    .find(|entry| entry.aliases.iter().any(|alias| alias == model_id))
            })
    }

    fn facts_for_entry(&self, entry: &CatalogEntry) -> CutoffFacts {
        let mut facts = CutoffFacts {
            conflicted: entry.status == "unresolved_conflict",
            ..CutoffFacts::default()
        };
        if let Some(origin) = entry.fact_cutoff_origin() {
            facts.release_date = entry
                .release_date
                .as_deref()
                .and_then(|raw| fact_from(entry, raw, origin));
            facts.measured_horizon = entry
                .measured_horizon
                .as_deref()
                .and_then(|raw| fact_from(entry, raw, origin));
            facts.family_first_release = entry
                .family
                .as_deref()
                .and_then(|family| self.family_first_release(family, origin));
            facts.parent_cutoff = entry
                .parent_model_id
                .as_deref()
                .and_then(|parent| self.parent_cutoff(parent));
        }
        if entry.status == "verified" {
            if let Some(date) = DatePrecision::parse(&entry.precision)
                .and_then(|precision| parse_calendar_date(&entry.date, precision))
            {
                facts.published = Some(CutoffFact {
                    date,
                    origin: CutoffOrigin::ProviderOfficial,
                    source: entry.source.clone(),
                    source_url: Some(entry.source_url.clone()),
                    verified_at: Some(entry.verified_at.clone()),
                });
            }
        }
        facts
    }

    fn family_first_release(&self, family: &str, fallback: CutoffOrigin) -> Option<CutoffFact> {
        let mut earliest: Option<CutoffFact> = None;
        for row in self
            .entries
            .iter()
            .filter(|row| row.family.as_deref() == Some(family))
        {
            let Some(raw) = row.release_date.as_deref() else {
                continue;
            };
            let origin = row.fact_cutoff_origin().unwrap_or(fallback);
            let Some(fact) = fact_from(row, raw, origin) else {
                continue;
            };
            let earlier = earliest.as_ref().is_none_or(|current| {
                compare_dates(&fact.date, &current.date) == Some(Ordering::Less)
            });
            if earlier {
                earliest = Some(fact);
            }
        }
        earliest
    }

    fn parent_cutoff(&self, parent_model_id: &str) -> Option<CutoffFact> {
        let parent = self.entry(parent_model_id)?;
        let date = DatePrecision::parse(&parent.precision)
            .and_then(|precision| parse_calendar_date(&parent.date, precision))?;
        Some(CutoffFact {
            date,
            origin: parent
                .fact_cutoff_origin()
                .unwrap_or(CutoffOrigin::ProviderOfficial),
            source: parent.source.clone(),
            source_url: Some(parent.source_url.clone()),
            verified_at: Some(parent.verified_at.clone()),
        })
    }

    /// The rows the resolver may use, projected from the manifest.
    ///
    /// Only a status that publishes a value is projected: a disposition is not a
    /// date, and `unresolved_conflict` must never resolve.
    pub fn cutoff_rows(&self) -> Vec<CutoffRow> {
        self.entries
            .iter()
            .filter(|entry| PUBLISHED_STATUSES.contains(&entry.status.as_str()))
            .filter_map(|entry| {
                let origin = match entry.origin.as_str() {
                    "provider_official" => CutoffOrigin::ProviderOfficial,
                    "models_dev" => CutoffOrigin::ModelsDev,
                    "openrouter" => CutoffOrigin::OpenRouter,
                    _ => return None,
                };
                Some(CutoffRow {
                    model_id: entry.model_id.clone(),
                    aliases: entry.aliases.clone(),
                    date: entry.date.clone(),
                    precision: DatePrecision::parse(&entry.precision)?,
                    source: entry.source.clone(),
                    source_url: entry.source_url.clone(),
                    verified_at: entry.verified_at.clone(),
                    origin,
                })
            })
            .collect()
    }

    pub fn validate(&self) -> Result<(), Vec<CatalogProblem>> {
        let mut problems = Vec::new();
        if self.entries.len() > 1024 {
            let model_id = self
                .entries
                .get(1024)
                .map_or("<catalog>", |entry| entry.model_id.as_str());
            problems.push(CatalogProblem::new(
                model_id,
                format!(
                    "catalog has {} entries; maximum is 1024",
                    self.entries.len()
                ),
            ));
        }
        let manifest_bytes = include_str!("catalog.json").len();
        if manifest_bytes > MAX_MANIFEST_BYTES {
            problems.push(CatalogProblem::new(
                "<catalog>",
                format!("manifest is {manifest_bytes} bytes; maximum is {MAX_MANIFEST_BYTES}"),
            ));
        }

        let mut model_ids = HashSet::new();
        let mut aliases = HashSet::new();
        let mut previous_model_id = None;
        for entry in &self.entries {
            if entry.model_id.trim().is_empty() {
                problems.push(CatalogProblem::new(
                    &entry.model_id,
                    "model_id must be non-empty",
                ));
            }
            if !model_ids.insert(entry.model_id.as_str()) {
                problems.push(CatalogProblem::new(
                    &entry.model_id,
                    "model_id is duplicated",
                ));
            }
            if previous_model_id.is_some_and(|previous| previous > entry.model_id.as_str()) {
                problems.push(CatalogProblem::new(
                    &entry.model_id,
                    "entries must be sorted by model_id",
                ));
            }
            previous_model_id = Some(entry.model_id.as_str());

            if entry.aliases.len() > 8 {
                problems.push(CatalogProblem::new(
                    &entry.model_id,
                    format!("entry has {} aliases; maximum is 8", entry.aliases.len()),
                ));
            }
            for alias in &entry.aliases {
                if alias.trim().is_empty()
                    || alias.chars().count() > 80
                    || alias.chars().any(char::is_whitespace)
                {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        format!("alias '{alias}' must be non-empty, at most 80 characters, and contain no whitespace"),
                    ));
                }
                if !aliases.insert(alias.as_str()) {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        format!("alias '{alias}' is duplicated across the catalog"),
                    ));
                }
            }

            if !matches!(
                entry.status.as_str(),
                "verified"
                    | "secondary_published"
                    | "no_published_cutoff"
                    | "unresolved_conflict"
                    | "alias_unconfirmed"
            ) {
                problems.push(CatalogProblem::new(
                    &entry.model_id,
                    format!("unsupported status '{}'", entry.status),
                ));
            }
            if !matches!(
                entry.origin.as_str(),
                "provider_official" | "models_dev" | "openrouter"
            ) {
                problems.push(CatalogProblem::new(
                    &entry.model_id,
                    format!("unsupported origin '{}'", entry.origin),
                ));
            }

            let corroboration = entry.corroboration.as_deref();
            if let Some(label) = corroboration {
                if !matches!(
                    label,
                    "official_confirmed" | "secondary_agreement" | "secondary_single"
                ) {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        format!("unsupported corroboration '{label}'"),
                    ));
                }
            }
            if entry.status == "verified" {
                if entry.origin != "provider_official" {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        format!(
                            "a verified row must keep provider_official origin, not '{}'",
                            entry.origin
                        ),
                    ));
                }
                if corroboration != Some("official_confirmed") {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        "a verified row requires corroboration official_confirmed",
                    ));
                }
            }
            if corroboration == Some("official_confirmed")
                && (entry.status != "verified" || entry.origin != "provider_official")
            {
                problems.push(CatalogProblem::new(
                    &entry.model_id,
                    "official_confirmed requires a verified row with provider_official origin",
                ));
            }
            if entry.status == "secondary_published" {
                if !SECONDARY_CORROBORATION.contains(&corroboration.unwrap_or_default()) {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        "a secondary_published row requires corroboration secondary_agreement or secondary_single",
                    ));
                }
                if !matches!(entry.origin.as_str(), "models_dev" | "openrouter") {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        "a secondary_published row requires a secondary origin",
                    ));
                }
                if !entry.source_url.starts_with("https://") || entry.source_url.len() <= 8 {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        "a secondary_published row requires an https source_url",
                    ));
                }
                if !valid_verified_at(&entry.verified_at) {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        "a secondary_published row requires a valid verified_at date",
                    ));
                }
            }
            if entry.status == "unresolved_conflict" && dated_value_count(&entry.note) < 2 {
                problems.push(CatalogProblem::new(
                    &entry.model_id,
                    "an unresolved_conflict note must record both competing values",
                ));
            }

            let is_verified = entry.status == "verified";
            match DatePrecision::parse(&entry.precision)
                .filter(|precision| precision.as_str() == entry.precision)
            {
                Some(DatePrecision::Unknown) => {
                    if is_verified || !entry.date.is_empty() {
                        problems.push(CatalogProblem::new(
                            &entry.model_id,
                            "precision 'unknown' requires a non-verified entry with an empty date",
                        ));
                    }
                }
                Some(precision) => {
                    let valid_date = parse_calendar_date(&entry.date, precision)
                        .and_then(|date| date.normalized())
                        .is_some_and(|date| date == entry.date);
                    if !valid_date {
                        problems.push(CatalogProblem::new(
                            &entry.model_id,
                            format!(
                                "date '{}' does not parse at precision '{}'",
                                entry.date, entry.precision
                            ),
                        ));
                    }
                }
                None => problems.push(CatalogProblem::new(
                    &entry.model_id,
                    format!("unsupported precision '{}'", entry.precision),
                )),
            }

            if entry.note.chars().count() > 200 {
                problems.push(CatalogProblem::new(
                    &entry.model_id,
                    "note exceeds 200 characters",
                ));
            }

            let has_facts = entry.release_date.is_some() || entry.measured_horizon.is_some();
            if has_facts || entry.family.is_some() || entry.parent_model_id.is_some() {
                match entry.fact_cutoff_origin() {
                    Some(_) => {}
                    None => problems.push(CatalogProblem::new(
                        &entry.model_id,
                        format!(
                            "a row with bounding facts requires fact_origin of provider_official, models_dev, or openrouter, not {:?}",
                            entry.fact_origin
                        ),
                    )),
                }
                if !entry.facts_as_of.as_deref().is_some_and(valid_verified_at) {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        "a row with bounding facts requires facts_as_of in YYYY-MM-DD format",
                    ));
                }
            }

            let verified_limit = parse_calendar_date(&entry.verified_at, DatePrecision::Day);
            for (field, raw) in entry.fact_dates() {
                let Some(date) = parse_implied_date(raw) else {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        format!("{field} '{raw}' is not a year, month, or day date"),
                    ));
                    continue;
                };
                if field == "measured_horizon" && date.precision != DatePrecision::Day {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        "measured_horizon requires a day date so its margin is applicable",
                    ));
                }
                if let Some(limit) = verified_limit {
                    if compare_dates(&date, &limit) == Some(Ordering::Greater) {
                        problems.push(CatalogProblem::new(
                            &entry.model_id,
                            format!("{field} '{raw}' is dated after verified_at"),
                        ));
                    }
                }
            }

            if let Some(family) = entry.family.as_deref() {
                if family.trim().is_empty()
                    || family.chars().count() > 64
                    || family.chars().any(char::is_whitespace)
                {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        "family must be non-empty, at most 64 characters, and contain no whitespace",
                    ));
                }
            }

            if is_verified {
                if entry.source.trim().is_empty() {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        "verified entry requires a non-empty source",
                    ));
                }
                if !entry.source_url.starts_with("https://") || entry.source_url.len() <= 8 {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        "verified entry requires an https source_url",
                    ));
                }
                if !valid_verified_at(&entry.verified_at) {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        "verified entry requires a valid verified_at date in YYYY-MM-DD format",
                    ));
                }
            }
        }

        for entry in &self.entries {
            for alias in &entry.aliases {
                if alias != &entry.model_id && model_ids.contains(alias.as_str()) {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        format!("alias '{alias}' shadows another entry's model_id"),
                    ));
                }
            }
            if let Some(parent) = entry.parent_model_id.as_deref() {
                if !model_ids.contains(parent) {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        format!("parent_model_id '{parent}' names no catalog row"),
                    ));
                }
                if parent == entry.model_id {
                    problems.push(CatalogProblem::new(
                        &entry.model_id,
                        "parent_model_id must not name the entry itself",
                    ));
                }
            }
        }

        for key in self.fold.ambiguous_keys() {
            let owners = self.fold.owners(&key);
            let mut bounds: Vec<CalendarDate> = Vec::new();
            for owner in owners {
                if let Some(bound) = derived_bound(&self.entries[*owner]) {
                    if !bounds.contains(&bound) {
                        bounds.push(bound);
                    }
                }
            }
            if bounds.len() < 2 {
                continue;
            }
            let every_bounded_row_is_conflicted = owners.iter().all(|owner| {
                let entry = &self.entries[*owner];
                derived_bound(entry).is_none() || entry.status == "unresolved_conflict"
            });
            if !every_bounded_row_is_conflicted {
                let model_ids = owners
                    .iter()
                    .map(|owner| self.entries[*owner].model_id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                problems.push(CatalogProblem::new(
                    "<catalog>",
                    format!(
                        "folded key '{key}' names rows with different cutoff bounds ({model_ids}); mark them unresolved_conflict"
                    ),
                ));
            }
        }

        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems)
        }
    }

    /// Check the generated table against the manifest it was projected from.
    ///
    /// Two things are worth proving here that construction alone cannot: that the
    /// published-status filter selected exactly the rows that publish a value, and
    /// that every model ID and every alias reaches its own row through the index.
    /// Parity with a second, independently written projection lives in
    /// `tests/knowledge_delta_catalog.rs` and in `make catalog-verify`.
    pub fn verify_snapshot(&self, table: &CutoffTable) -> Result<(), Vec<CatalogProblem>> {
        let expected = self.cutoff_rows();
        let mut problems = Vec::new();
        if table.len() != expected.len() {
            problems.push(CatalogProblem::new(
                "<catalog>",
                format!(
                    "bundled table holds {} rows but {} manifest entries publish a value",
                    table.len(),
                    expected.len()
                ),
            ));
        }
        for row in &expected {
            let Some(found) = table.lookup(&row.model_id, row.origin) else {
                problems.push(CatalogProblem::new(
                    &row.model_id,
                    format!(
                        "published row is unreachable at origin {}",
                        row.origin.as_str()
                    ),
                ));
                continue;
            };
            if found != row {
                problems.push(CatalogProblem::new(
                    &row.model_id,
                    "bundled row differs from the manifest projection",
                ));
            }
            for alias in &row.aliases {
                match table.lookup(alias, row.origin) {
                    Some(alias_row) if alias_row.model_id == row.model_id => {}
                    Some(alias_row) => problems.push(CatalogProblem::new(
                        &row.model_id,
                        format!(
                            "alias '{alias}' resolves to '{}' instead of this row",
                            alias_row.model_id
                        ),
                    )),
                    None => problems.push(CatalogProblem::new(
                        &row.model_id,
                        format!("alias '{alias}' is unreachable in the bundled index"),
                    )),
                }
            }
        }
        for row in table.rows() {
            if !expected.iter().any(|candidate| candidate == row) {
                problems.push(CatalogProblem::new(
                    &row.model_id,
                    "bundled row has no matching published manifest entry",
                ));
            }
        }

        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems)
        }
    }
}

/// The bound a row derives when the resolver reads it.
///
/// A row that publishes a cutoff bounds from its published date; every other
/// row bounds from its recorded release date. A row with neither yields
/// nothing.
fn derived_bound(entry: &CatalogEntry) -> Option<CalendarDate> {
    if PUBLISHED_STATUSES.contains(&entry.status.as_str()) {
        DatePrecision::parse(&entry.precision)
            .and_then(|precision| parse_calendar_date(&entry.date, precision))
    } else {
        entry.release_date.as_deref().and_then(parse_implied_date)
    }
}

fn fact_from(entry: &CatalogEntry, raw: &str, origin: CutoffOrigin) -> Option<CutoffFact> {
    let (source, source_url) = match origin {
        CutoffOrigin::ModelsDev => (
            "models.dev".to_string(),
            Some("https://models.dev/api.json".to_string()),
        ),
        CutoffOrigin::OpenRouter => (
            "OpenRouter model list".to_string(),
            Some("https://openrouter.ai/api/v1/models".to_string()),
        ),
        _ => (entry.source.clone(), Some(entry.source_url.clone())),
    };
    Some(CutoffFact {
        date: parse_implied_date(raw)?,
        origin,
        source,
        source_url,
        verified_at: entry.facts_as_of.clone(),
    })
}

/// How many four-digit years a note records, used to prove a conflict names both
/// of the values it refuses to choose between.
fn dated_value_count(note: &str) -> usize {
    let bytes = note.as_bytes();
    let mut count = 0;
    let mut index = 0;
    while index + 4 <= bytes.len() {
        let window = &bytes[index..index + 4];
        if window.starts_with(b"20") && window.iter().all(u8::is_ascii_digit) {
            count += 1;
            index += 4;
        } else {
            index += 1;
        }
    }
    count
}

fn valid_verified_at(raw: &str) -> bool {
    if raw.len() != 10 {
        return false;
    }
    raw.bytes().enumerate().all(|(index, byte)| match index {
        4 | 7 => byte == b'-',
        _ => byte.is_ascii_digit(),
    }) && parse_calendar_date(raw, DatePrecision::Day).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn space_and_underscore_spellings_hint_bundled_candidates() {
        let catalog = Catalog::embedded();
        for spelling in ["gpt 5.5", "gpt_5.5"] {
            let candidates = catalog.candidates(spelling);
            assert!(
                candidates.contains(&"gpt-5.5".to_string()),
                "{spelling}: {candidates:?}"
            );
            assert!(candidates.len() <= 3, "{spelling}: {candidates:?}");
            let mut sorted = candidates.clone();
            sorted.sort();
            assert_eq!(candidates, sorted, "{spelling}: {candidates:?}");
            assert!(
                catalog.resolve(spelling).entry().is_none(),
                "{spelling} must stay unresolved"
            );
        }
        let claude = catalog.candidates("claude sonnet 5.5");
        assert!(
            claude.contains(&"claude-sonnet-5-5".to_string()),
            "{claude:?}"
        );
        assert!(claude.len() <= 3, "{claude:?}");
        let mut sorted = claude.clone();
        sorted.sort();
        assert_eq!(claude, sorted);
        assert!(catalog.resolve("claude sonnet 5.5").entry().is_none());
        assert_eq!(
            catalog.candidates("claude-sonnet-5.4"),
            vec!["claude-sonnet-5".to_string()]
        );
    }
}
