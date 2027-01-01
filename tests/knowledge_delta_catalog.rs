use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use eggsearch::core::knowledge_delta::{
    derive_cutoff, parse_calendar_date, parse_caller_override, parse_implied_date,
    resolve_collection_end, resolve_cutoff, resolve_cutoff_with_facts, CutoffBasis,
    CutoffConfidence, CutoffFact, CutoffFacts, CutoffOrigin, CutoffOverrideInput, CutoffPolicy,
    CutoffRow, CutoffTable, DatePrecision, OperatorCutoff, COLLECTION_RESOLUTION_DAYS,
    MEASURED_MARGIN_DAYS,
};
use eggsearch::meta::knowledge_delta::{bundled_cutoff_snapshot, Catalog};

fn parse_catalog(raw: &str) -> Catalog {
    serde_json::from_str(raw).expect("inline catalog JSON should parse")
}

fn problems_contain(
    result: Result<(), Vec<eggsearch::meta::knowledge_delta::CatalogProblem>>,
    needle: &str,
) {
    let problems = result.expect_err("catalog operation should reject the fixture");
    assert!(problems
        .iter()
        .any(|problem| problem.message().contains(needle)));
}

#[test]
fn embedded_catalog_parses_and_passes_validation() {
    assert!(Catalog::embedded().validate().is_ok());
}

#[test]
fn embedded_catalog_matches_bundled_snapshot() {
    assert!(Catalog::embedded()
        .verify_snapshot(bundled_cutoff_snapshot())
        .is_ok());
}

#[test]
fn bundled_catalog_reaches_only_the_release_date_derived_rung() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/meta/knowledge_delta/catalog.json");
    let raw = std::fs::read_to_string(path).expect("the bundled catalog is readable");
    let rows: Vec<serde_json::Value> =
        serde_json::from_str(&raw).expect("the bundled catalog parses");
    let mut reachable = BTreeSet::new();
    for row in rows.iter().filter(|row| {
        row["status"] == "no_published_cutoff" && row["fact_origin"].as_str().is_some()
    }) {
        let collection_end = row["collection_end"].as_str().and_then(parse_implied_date);
        let release_date = row["release_date"].as_str().and_then(parse_implied_date);
        let measured_horizon = row["measured_horizon"]
            .as_str()
            .and_then(parse_implied_date)
            .filter(|date| {
                eggsearch::core::knowledge_delta::shift_days(date, MEASURED_MARGIN_DAYS).is_some()
            });
        let parent_cutoff = row["parent_model_id"]
            .as_str()
            .and_then(|parent_id| {
                rows.iter()
                    .find(|candidate| candidate["model_id"] == parent_id)
            })
            .is_some_and(|parent| {
                parent["precision"]
                    .as_str()
                    .and_then(DatePrecision::parse)
                    .zip(parent["date"].as_str())
                    .is_some_and(|(precision, date)| parse_calendar_date(date, precision).is_some())
            });
        let family_first_release = row["family"].as_str().is_some_and(|family| {
            rows.iter().any(|candidate| {
                candidate["family"].as_str() == Some(family)
                    && candidate["release_date"]
                        .as_str()
                        .and_then(parse_implied_date)
                        .is_some()
            })
        });
        if collection_end.is_some() {
            reachable.insert("collection_end_upper_bound");
        } else if release_date.is_some() {
            reachable.insert("release_date_upper_bound");
        } else if measured_horizon.is_some() {
            reachable.insert("measured_horizon_margin");
        } else if parent_cutoff {
            reachable.insert("parent_cutoff_lower_bound");
        } else if family_first_release {
            reachable.insert("family_first_release_lower_bound");
        }
    }
    assert_eq!(reachable, BTreeSet::from(["release_date_upper_bound"]));
    let documentation = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/knowledge-delta-cutoffs.md"),
    )
    .expect("the cutoff documentation is readable");
    assert!(documentation.contains(
        "The current bundled catalog reaches only derived rung 3 (`release_date_upper_bound`)."
    ));
    assert!(documentation.contains("No bundled row reaches rungs 2, 4, 5, or 6."));
}

#[test]
fn every_verified_model_resolves_from_the_bundled_snapshot() {
    let operator = BTreeMap::new();
    for entry in Catalog::embedded().verified_rows() {
        let resolved = resolve_cutoff(
            Some(entry.model_id.as_str()),
            None,
            &operator,
            bundled_cutoff_snapshot(),
            None,
            CutoffPolicy::UpperBound,
        )
        .expect("verified model resolves");
        let precision = DatePrecision::parse(&entry.precision).unwrap();
        assert_eq!(
            resolved.date,
            parse_calendar_date(&entry.date, precision).unwrap(),
            "{}",
            entry.model_id
        );
        assert_eq!(resolved.date.precision, precision, "{}", entry.model_id);
    }
}

#[test]
fn every_alias_resolves_to_its_row_cutoff() {
    let operator = BTreeMap::new();
    for entry in Catalog::embedded().verified_rows() {
        let expected =
            parse_calendar_date(&entry.date, DatePrecision::parse(&entry.precision).unwrap())
                .unwrap();
        for alias in &entry.aliases {
            let resolved = resolve_cutoff(
                Some(alias),
                None,
                &operator,
                bundled_cutoff_snapshot(),
                None,
                CutoffPolicy::UpperBound,
            )
            .expect("verified alias resolves");
            assert_eq!(resolved.date, expected, "{alias}");
        }
    }
}

#[test]
fn unknown_model_returns_none() {
    assert!(resolve_cutoff(
        Some("unlisted-model"),
        None,
        &BTreeMap::new(),
        bundled_cutoff_snapshot(),
        None,
        CutoffPolicy::UpperBound,
    )
    .is_none());
}

#[test]
fn operator_override_precedes_the_bundled_snapshot() {
    let mut operator = BTreeMap::new();
    operator.insert(
        "gpt-6-astra".to_string(),
        OperatorCutoff {
            date: "2025-01-02".to_string(),
            precision: "day".to_string(),
            source: "operator config".to_string(),
            verified_at: Some("2026-11-20".to_string()),
        },
    );
    let resolved = resolve_cutoff(
        Some("gpt-6-astra"),
        None,
        &operator,
        bundled_cutoff_snapshot(),
        None,
        CutoffPolicy::UpperBound,
    )
    .unwrap();
    assert_eq!(resolved.origin, CutoffOrigin::Operator);
    assert_eq!(resolved.date.normalized().as_deref(), Some("2025-01-02"));
}

#[test]
fn operator_unknown_precision_cutoff_resolves_before_the_bundled_snapshot() {
    let mut operator = BTreeMap::new();
    operator.insert(
        "unknown-precision-model".to_string(),
        OperatorCutoff {
            date: String::new(),
            precision: "unknown".to_string(),
            source: "operator config".to_string(),
            verified_at: Some("2026-12-16".to_string()),
        },
    );
    let resolved = resolve_cutoff(
        Some("unknown-precision-model"),
        None,
        &operator,
        bundled_cutoff_snapshot(),
        None,
        CutoffPolicy::UpperBound,
    )
    .expect("unknown-precision operator cutoff resolves");
    assert_eq!(resolved.origin, CutoffOrigin::Operator);
    assert_eq!(resolved.date.precision, DatePrecision::Unknown);
    assert_eq!(resolved.date.year, 0);
    assert_eq!(resolved.date.normalized(), None);
    assert_eq!(resolved.source, "operator config");
    assert_eq!(resolved.verified_at.as_deref(), Some("2026-12-16"));

    let caller = parse_caller_override(&CutoffOverrideInput {
        date: "2025-06-01".to_string(),
        precision: "day".to_string(),
        source: "caller".to_string(),
        reason: "precedence".to_string(),
    })
    .expect("caller override");
    let from_caller = resolve_cutoff(
        Some("unknown-precision-model"),
        Some(&caller),
        &operator,
        bundled_cutoff_snapshot(),
        None,
        CutoffPolicy::UpperBound,
    )
    .expect("caller override still wins");
    assert_eq!(from_caller.origin, CutoffOrigin::CallerOverride);
    assert_eq!(from_caller.date.normalized().as_deref(), Some("2025-06-01"));
}

#[test]
fn operator_override_precedes_a_raw_alias_table_match() {
    let mut operator = BTreeMap::new();
    operator.insert(
        "claude-fable-5".to_string(),
        OperatorCutoff {
            date: "2025-04-05".to_string(),
            precision: "day".to_string(),
            source: "operator config".to_string(),
            verified_at: Some("2026-12-01".to_string()),
        },
    );
    let resolved = resolve_cutoff_with_facts(
        Some("anthropic/claude-fable-5"),
        None,
        &operator,
        bundled_cutoff_snapshot(),
        CutoffPolicy::UpperBound,
        |_candidate, _folded| None,
    )
    .expect("operator entry wins over the raw alias table row");
    assert_eq!(resolved.origin, CutoffOrigin::Operator);
    assert_eq!(resolved.date.normalized().as_deref(), Some("2025-04-05"));
}

#[test]
fn operator_override_precedes_a_raw_catalog_facts_match() {
    let raw_facts = CutoffFacts {
        release_date: Some(fact("2025-09-29")),
        ..CutoffFacts::default()
    };
    let mut operator = BTreeMap::new();
    operator.insert(
        "deepseek-v3.1-terminus".to_string(),
        OperatorCutoff {
            date: "2025-10-01".to_string(),
            precision: "day".to_string(),
            source: "operator config".to_string(),
            verified_at: Some("2026-12-01".to_string()),
        },
    );
    for policy in [CutoffPolicy::UpperBound, CutoffPolicy::PublishedOnly] {
        let resolved = resolve_cutoff_with_facts(
            Some("deepseek-ai/DeepSeek-V3.1-Terminus"),
            None,
            &operator,
            bundled_cutoff_snapshot(),
            policy,
            |candidate, folded| {
                (!folded && candidate == "deepseek-ai/DeepSeek-V3.1-Terminus")
                    .then(|| raw_facts.clone())
            },
        )
        .expect("operator entry wins over the raw catalog facts row");
        assert_eq!(resolved.origin, CutoffOrigin::Operator, "policy {policy:?}");
        assert_eq!(
            resolved.date.normalized().as_deref(),
            Some("2025-10-01"),
            "policy {policy:?}"
        );
    }
}

#[test]
fn duplicate_alias_across_entries_is_rejected() {
    let catalog = parse_catalog(
        r#"[
          {"model_id":"alpha","aliases":["shared"],"date":"2026-01-02","precision":"day","source":"Fixture","source_url":"https://example.org/alpha","verified_at":"2026-11-20","origin":"provider_official","status":"verified","note":"fixture"},
          {"model_id":"beta","aliases":["shared"],"date":"2026-01-02","precision":"day","source":"Fixture","source_url":"https://example.org/beta","verified_at":"2026-11-20","origin":"provider_official","status":"verified","note":"fixture"}
        ]"#,
    );
    problems_contain(catalog.validate(), "beta");
}

#[test]
fn alias_shadowing_another_model_id_is_rejected() {
    let catalog = parse_catalog(
        r#"[
          {"model_id":"alpha","aliases":["beta"],"date":"2026-01-02","precision":"day","source":"Fixture","source_url":"https://example.org/alpha","verified_at":"2026-11-20","origin":"provider_official","status":"verified","note":"fixture"},
          {"model_id":"beta","aliases":[],"date":"2026-01-02","precision":"day","source":"Fixture","source_url":"https://example.org/beta","verified_at":"2026-11-20","origin":"provider_official","status":"verified","note":"fixture"}
        ]"#,
    );
    problems_contain(catalog.validate(), "alpha");
}

#[test]
fn verified_entry_missing_from_snapshot_is_rejected() {
    let catalog = parse_catalog(
        r#"[{"model_id":"alpha","aliases":[],"date":"2026-01-02","precision":"day","source":"Fixture","source_url":"https://example.org/alpha","verified_at":"2026-11-20","origin":"provider_official","status":"verified","note":"fixture"}]"#,
    );
    problems_contain(
        catalog.verify_snapshot(&CutoffTable::from_rows(Vec::new())),
        "alpha",
    );
}

#[test]
fn snapshot_row_missing_from_catalog_is_rejected() {
    let catalog = parse_catalog("[]");
    let table = CutoffTable::from_rows(vec![CutoffRow {
        model_id: "unlisted-model".into(),
        aliases: Vec::new(),
        date: "2026-01-02".into(),
        precision: DatePrecision::Day,
        source: "Fixture".into(),
        source_url: "https://example.org/unlisted-model".into(),
        verified_at: "2026-11-20".into(),
        origin: CutoffOrigin::ProviderOfficial,
    }]);
    problems_contain(catalog.verify_snapshot(&table), "unlisted-model");
}

#[test]
fn date_and_precision_mismatch_is_rejected() {
    let invalid_date = parse_catalog(
        r#"[{"model_id":"alpha","aliases":[],"date":"2026-01","precision":"day","source":"Fixture","source_url":"https://example.org/alpha","verified_at":"2026-11-20","origin":"provider_official","status":"verified","note":"fixture"}]"#,
    );
    problems_contain(invalid_date.validate(), "alpha");

    let table = CutoffTable::from_rows(Catalog::embedded().cutoff_rows());
    let mut rows = Catalog::embedded().cutoff_rows();
    let drifted = rows
        .iter_mut()
        .find(|row| row.model_id == "gpt-6-astra")
        .expect("gpt-6-astra is published");
    drifted.date = "2026-04".into();
    drifted.precision = DatePrecision::Month;
    assert_ne!(rows, Catalog::embedded().cutoff_rows());
    let drifted = CutoffTable::from_rows(rows);
    problems_contain(Catalog::embedded().verify_snapshot(&drifted), "gpt-6-astra");
    assert!(Catalog::embedded().verify_snapshot(&table).is_ok());
}

#[test]
fn verified_entry_requires_source_url_and_verified_at() {
    let catalog = parse_catalog(
        r#"[{"model_id":"alpha","aliases":[],"date":"2026-01-02","precision":"day","source":"","source_url":"","verified_at":"2026-11","origin":"provider_official","status":"verified","note":"fixture"}]"#,
    );
    let problems = catalog
        .validate()
        .expect_err("missing verification metadata is rejected");
    assert!(problems
        .iter()
        .any(|problem| problem.message().contains("source")));
    assert!(problems
        .iter()
        .any(|problem| problem.message().contains("source_url")));
    assert!(problems
        .iter()
        .any(|problem| problem.message().contains("verified_at")));
}

#[test]
fn catalog_size_is_bounded() {
    let mut raw = String::from("[");
    for index in 0..1025 {
        if index > 0 {
            raw.push(',');
        }
        write!(
            raw,
            r#"{{"model_id":"model-{index:04}","aliases":[],"date":"","precision":"unknown","source":"","source_url":"","verified_at":"","origin":"provider_official","status":"no_published_cutoff","note":""}}"#
        )
        .unwrap();
    }
    raw.push(']');
    let catalog = parse_catalog(&raw);
    problems_contain(catalog.validate(), "maximum is 1024");
}

fn fact(date: &str) -> CutoffFact {
    CutoffFact {
        date: parse_implied_date(date).expect("fact date parses at its implied precision"),
        origin: CutoffOrigin::ModelsDev,
        source: "models.dev".into(),
        source_url: Some("https://models.dev/api.json".into()),
        verified_at: Some("2026-12-01".into()),
    }
}

fn resolve_with(
    model_id: &str,
    facts: &CutoffFacts,
    policy: CutoffPolicy,
) -> Option<eggsearch::core::knowledge_delta::ResolvedCutoff> {
    resolve_cutoff(
        Some(model_id),
        None,
        &BTreeMap::new(),
        bundled_cutoff_snapshot(),
        Some(facts),
        policy,
    )
}

#[test]
fn the_ladder_prefers_a_bound_at_or_above_the_cutoff() {
    let facts = CutoffFacts {
        collection_end: Some(fact("2026-03-31")),
        release_date: Some(fact("2026-09-02")),
        measured_horizon: Some(fact("2026-01-15")),
        parent_cutoff: Some(fact("2025-06-01")),
        family_first_release: Some(fact("2024-02-01")),
        ..CutoffFacts::default()
    };
    let derived = derive_cutoff(&facts).expect("collection rung");
    assert_eq!(derived.derivation.policy, "collection_end_upper_bound");
    assert_eq!(
        derived.fact.date.normalized().as_deref(),
        Some("2026-03-31")
    );
    assert_eq!(derived.derivation.offset_days, 0);
    assert_eq!(derived.derivation.confidence, CutoffConfidence::MediumHigh);
    assert!(derived.derivation.supports_after_cutoff);

    let release_only = CutoffFacts {
        release_date: Some(fact("2026-09-02")),
        measured_horizon: Some(fact("2026-01-15")),
        ..CutoffFacts::default()
    };
    let derived = derive_cutoff(&release_only).expect("release rung");
    assert_eq!(derived.derivation.policy, "release_date_upper_bound");
    assert_eq!(derived.derivation.offset_days, 0);
    assert_eq!(derived.derivation.confidence, CutoffConfidence::Medium);
    assert!(derived.derivation.supports_after_cutoff);
    assert_eq!(
        derived
            .derivation
            .inputs
            .get("release_date")
            .map(String::as_str),
        Some("2026-09-02")
    );
}

#[test]
fn lower_bound_rungs_may_only_label_an_estimated_cutoff() {
    let rungs = [
        (
            CutoffFacts {
                measured_horizon: Some(fact("2026-01-15")),
                ..CutoffFacts::default()
            },
            "measured_horizon_margin",
            "2026-02-14",
        ),
        (
            CutoffFacts {
                parent_cutoff: Some(fact("2025-06-01")),
                ..CutoffFacts::default()
            },
            "parent_cutoff_lower_bound",
            "2025-06-01",
        ),
        (
            CutoffFacts {
                family_first_release: Some(fact("2024-02-01")),
                ..CutoffFacts::default()
            },
            "family_first_release_lower_bound",
            "2024-02-01",
        ),
    ];
    for (facts, policy, expected_date) in rungs {
        let derived = derive_cutoff(&facts).expect("rung derives");
        assert_eq!(derived.derivation.policy, policy);
        assert_eq!(
            derived.fact.date.normalized().as_deref(),
            Some(expected_date)
        );
        assert!(!derived.derivation.supports_after_cutoff, "{policy}");
        assert_eq!(
            derived.derivation.offset_days,
            if policy == "measured_horizon_margin" {
                MEASURED_MARGIN_DAYS
            } else {
                0
            }
        );
        let resolved = resolve_with("fixture-model", &facts, CutoffPolicy::UpperBound)
            .expect("resolved from a recorded fact");
        assert_eq!(resolved.basis, CutoffBasis::Derived);
        assert_eq!(
            resolved.after_cutoff_relationship(),
            "after_estimated_cutoff"
        );
        assert_eq!(resolved.confidence, derived.derivation.confidence);
    }
}

#[test]
fn the_reduced_collection_end_is_a_labelled_estimate() {
    let bound = resolve_collection_end(&fact("2026-03-31"), false).expect("bound");
    assert_eq!(bound.fact.date.normalized().as_deref(), Some("2026-03-31"));
    assert_eq!(bound.derivation.offset_days, 0);
    assert!(bound.derivation.supports_after_cutoff);

    let reduced = resolve_collection_end(&fact("2026-03-31"), true).expect("reduced");
    assert_eq!(
        reduced.fact.date.normalized().as_deref(),
        Some("2026-02-14")
    );
    assert_eq!(reduced.derivation.offset_days, COLLECTION_RESOLUTION_DAYS);
    assert!(!reduced.derivation.supports_after_cutoff);
    assert_eq!(reduced.derivation.confidence, CutoffConfidence::Low);
}

#[test]
fn derive_cutoff_never_emits_the_reduced_collection_end_rung() {
    let facts = CutoffFacts {
        collection_end: Some(fact("2026-03-31")),
        ..CutoffFacts::default()
    };
    let derived = derive_cutoff(&facts).expect("collection end derives");
    assert_eq!(derived.derivation.policy, "collection_end_upper_bound");
    assert_ne!(derived.derivation.policy, "collection_end_resolved");
    assert_eq!(derived.derivation.offset_days, 0);
    assert!(derived.derivation.supports_after_cutoff);
}

#[test]
fn a_coarse_fact_cannot_be_shifted_into_a_day() {
    let month_fact = fact("2026-01");
    assert!(resolve_collection_end(&month_fact, false).is_some());
    assert!(resolve_collection_end(&month_fact, true).is_none());
    let facts = CutoffFacts {
        measured_horizon: Some(month_fact),
        ..CutoffFacts::default()
    };
    assert!(
        derive_cutoff(&facts).is_none(),
        "a month cannot carry a day margin"
    );
}

#[test]
fn a_recorded_conflict_never_resolves() {
    let facts = CutoffFacts {
        release_date: Some(fact("2026-09-02")),
        conflicted: true,
        ..CutoffFacts::default()
    };
    assert!(derive_cutoff(&facts).is_none());
    assert!(resolve_with("fixture-model", &facts, CutoffPolicy::UpperBound).is_none());
    assert!(resolve_with("fixture-model", &facts, CutoffPolicy::PublishedOnly).is_none());
}

#[test]
fn a_model_with_no_fact_derives_nothing() {
    let empty = CutoffFacts::default();
    assert!(derive_cutoff(&empty).is_none());
    assert!(resolve_with("fixture-model", &empty, CutoffPolicy::UpperBound).is_none());
}

#[test]
fn every_catalog_row_records_the_provenance_of_its_facts() {
    let catalog = Catalog::embedded();
    for entry in &catalog.entries {
        assert!(entry.fact_origin.is_some(), "{}", entry.model_id);
        assert!(entry.facts_as_of.is_some(), "{}", entry.model_id);
        let facts = catalog.facts(&entry.model_id).expect("row facts");
        let release = facts.release_date.expect("every row records a bound");
        assert_eq!(release.origin, CutoffOrigin::ModelsDev);
        assert_eq!(release.source, "models.dev");
        assert_eq!(
            release.source_url.as_deref(),
            Some("https://models.dev/api.json")
        );
        assert_eq!(release.verified_at.as_deref(), entry.facts_as_of.as_deref());
    }
}

#[test]
fn a_gateway_alias_reaches_the_same_facts() {
    let catalog = Catalog::embedded();
    let alias = catalog.facts("openai/gpt-6-astra").expect("alias facts");
    let canonical = catalog.facts("gpt-6-astra").expect("canonical facts");
    assert_eq!(alias, canonical);
    assert!(catalog.facts("unlisted-model").is_none());
}

#[test]
fn published_only_ignores_every_recorded_fact() {
    let catalog = Catalog::embedded();
    for entry in catalog
        .entries
        .iter()
        .filter(|entry| entry.status == "no_published_cutoff")
    {
        let facts = catalog.facts(&entry.model_id).expect("row facts");
        assert!(
            resolve_with(&entry.model_id, &facts, CutoffPolicy::UpperBound).is_some(),
            "{} resolves through the ladder",
            entry.model_id
        );
        assert!(
            resolve_with(&entry.model_id, &facts, CutoffPolicy::PublishedOnly).is_none(),
            "{} must not resolve when only published cutoffs are allowed",
            entry.model_id
        );
    }
}

#[test]
fn unpublished_rows_resolve_from_their_recorded_release_dates() {
    let catalog = Catalog::embedded();
    let unpublished: Vec<_> = catalog
        .entries
        .iter()
        .filter(|entry| entry.status == "no_published_cutoff")
        .collect();
    assert!(
        unpublished.len() >= 5,
        "the generated catalog keeps a derived tail, saw {}",
        unpublished.len()
    );
    for entry in unpublished {
        let facts = catalog.facts(&entry.model_id).expect("row facts");
        let resolved = resolve_with(&entry.model_id, &facts, CutoffPolicy::UpperBound)
            .expect("derived cutoff");
        assert_eq!(resolved.basis, CutoffBasis::Derived);
        assert_eq!(resolved.origin, CutoffOrigin::ModelsDev);
        assert_eq!(resolved.confidence, CutoffConfidence::Medium);
        assert_eq!(resolved.after_cutoff_relationship(), "after_cutoff");
        assert_eq!(
            resolved.date.normalized().as_deref(),
            entry.release_date.as_deref(),
            "{}",
            entry.model_id
        );
        let derivation = resolved.derivation.expect("derivation is labelled");
        assert_eq!(derivation.policy, "release_date_upper_bound");
        assert_eq!(derivation.policy_version, 1);
    }
}

#[test]
fn published_rows_keep_their_published_cutoff_in_both_policies() {
    for policy in [CutoffPolicy::UpperBound, CutoffPolicy::PublishedOnly] {
        for entry in Catalog::embedded().verified_rows() {
            let facts = Catalog::embedded()
                .facts(&entry.model_id)
                .expect("row facts");
            let resolved = resolve_with(&entry.model_id, &facts, policy).expect("published cutoff");
            assert_eq!(resolved.basis, CutoffBasis::Published);
            assert_eq!(resolved.origin, CutoffOrigin::ProviderOfficial);
            assert_eq!(
                resolved.date.normalized().as_deref(),
                Some(entry.date.trim())
            );
            assert!(resolved.derivation.is_none());
            assert_eq!(resolved.after_cutoff_relationship(), "after_cutoff");
        }
    }
}

#[test]
fn deriving_the_same_facts_twice_is_identical() {
    let facts = CutoffFacts {
        release_date: Some(fact("2026-09-02")),
        family_first_release: Some(fact("2026-01-01")),
        ..CutoffFacts::default()
    };
    assert_eq!(derive_cutoff(&facts), derive_cutoff(&facts));
}

#[test]
fn only_published_statuses_carry_a_date_and_only_verified_rows_claim_the_vendor() {
    assert_eq!(
        Catalog::embedded().verified_rows().count(),
        11,
        "the hand-verified rows are frozen at eleven"
    );
    for entry in &Catalog::embedded().entries {
        match entry.status.as_str() {
            "secondary_published" => {
                assert!(!entry.date.is_empty(), "{}", entry.model_id);
                assert_ne!(entry.precision, "unknown", "{}", entry.model_id);
                assert!(
                    matches!(entry.origin.as_str(), "models_dev" | "openrouter"),
                    "{} must not claim vendor provenance",
                    entry.model_id
                );
                assert!(
                    matches!(
                        entry.corroboration.as_deref(),
                        Some("secondary_agreement" | "secondary_single")
                    ),
                    "{} needs a corroboration label",
                    entry.model_id
                );
            }
            "verified" => {
                assert_eq!(entry.origin, "provider_official", "{}", entry.model_id);
                assert_eq!(
                    entry.corroboration.as_deref(),
                    Some("official_confirmed"),
                    "{}",
                    entry.model_id
                );
            }
            _ => {
                assert!(entry.date.is_empty(), "{}", entry.model_id);
                assert_eq!(entry.precision, "unknown", "{}", entry.model_id);
            }
        }
    }
}

#[test]
fn no_secondary_row_reports_itself_as_provider_official() {
    let table = bundled_cutoff_snapshot();
    for row in table.rows() {
        let claims_vendor = matches!(row.origin, CutoffOrigin::ProviderOfficial);
        let entry = Catalog::embedded()
            .entry(&row.model_id)
            .expect("a table row comes from the manifest");
        assert_eq!(
            claims_vendor,
            entry.status == "verified",
            "{}",
            row.model_id
        );
        assert_eq!(
            claims_vendor,
            entry.origin == "provider_official",
            "{}",
            row.model_id
        );
    }
}

#[test]
fn a_conflicted_model_never_resolves_to_a_date() {
    let catalog = Catalog::embedded();
    let entry = catalog
        .entry("deepseek-v4-pro")
        .expect("the motivating conflict is recorded");
    assert_eq!(entry.status, "unresolved_conflict");
    assert_eq!(
        catalog.facts("deepseek-v4-pro").map(|f| f.conflicted),
        Some(true)
    );
    let table = bundled_cutoff_snapshot();
    assert!(
        table
            .rows()
            .iter()
            .all(|row| row.model_id != "deepseek-v4-pro"),
        "a conflicted row must not reach the resolver table"
    );
    let facts = catalog.facts("deepseek-v4-pro").expect("row facts");
    for policy in [CutoffPolicy::UpperBound, CutoffPolicy::PublishedOnly] {
        assert!(
            resolve_with("deepseek-v4-pro", &facts, policy).is_none(),
            "a conflict must not resolve under {}",
            policy.as_str()
        );
    }
    for disputed in ["2025-05", "2026-01", "2026-08-13"] {
        assert!(entry.note.contains(disputed) || disputed == "2026-08-13");
    }
    assert!(entry.note.contains("2025-05") && entry.note.contains("2026-01"));
}

#[test]
fn a_contributor_variant_is_its_own_row_and_never_an_alias() {
    let catalog = Catalog::embedded();
    let base = catalog.entry("muse-spark-1.3").expect("base row");
    let variant = catalog
        .entry("muse-spark-1.3-contributor")
        .expect("contributor row");
    assert_ne!(base.model_id, variant.model_id);
    assert!(!base.aliases.iter().any(|alias| alias == &variant.model_id));
    assert!(!variant.aliases.iter().any(|alias| alias == &base.model_id));
    let base_facts = catalog.facts("muse-spark-1.3").expect("base facts");
    let variant_facts = catalog
        .facts("muse-spark-1.3-contributor")
        .expect("variant facts");
    assert!(base_facts.release_date.is_some());
    assert!(variant_facts.release_date.is_some());
}

#[test]
fn a_generated_row_preserves_the_precision_its_source_published() {
    for entry in Catalog::embedded()
        .entries
        .iter()
        .filter(|entry| entry.status == "secondary_published")
    {
        let expected = match entry.date.len() {
            4 => "year",
            7 => "month",
            10 => "day",
            other => panic!("{} has a {other}-character date", entry.model_id),
        };
        assert_eq!(
            entry.precision, expected,
            "{} promoted one precision to another",
            entry.model_id
        );
    }
}

#[test]
fn the_generated_catalog_stays_inside_its_bounds() {
    let catalog = Catalog::embedded();
    assert!(
        catalog.entries.len() <= 1024,
        "{} rows",
        catalog.entries.len()
    );
    let manifest = include_str!("../src/meta/knowledge_delta/catalog.json");
    assert!(
        manifest.len() <= eggsearch::meta::knowledge_delta::MAX_MANIFEST_BYTES,
        "manifest is {} bytes",
        manifest.len()
    );
    let mut previous: Option<&str> = None;
    for entry in &catalog.entries {
        if let Some(previous) = previous {
            assert!(
                previous <= entry.model_id.as_str(),
                "entries must be sorted"
            );
        }
        previous = Some(entry.model_id.as_str());
    }
}

/// Compare the independently generated documentation table with the crate projection to detect renderer drift.
#[test]
fn the_generated_documentation_matches_the_bundled_table() {
    const DOC: &str = include_str!("../docs/knowledge-delta-cutoffs.md");
    const START: &str = "<!-- generated:coverage:start -->";
    const END: &str = "<!-- generated:coverage:end -->";
    let start = DOC.find(START).expect("coverage block start marker");
    let rest = &DOC[start + START.len()..];
    let end = rest.find(END).expect("coverage block end marker");
    let block = &rest[..end];

    let table = bundled_cutoff_snapshot();
    let manifest = Catalog::embedded();
    let mut documented = Vec::new();
    let mut header = None;
    for line in block.lines() {
        let line = line.trim();
        if !line.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        if cells.first() == Some(&"Model ID") {
            header = Some(cells.len());
            continue;
        }
        if cells.iter().all(|cell| cell.starts_with("---")) {
            continue;
        }
        documented.push(cells);
    }
    assert_eq!(
        header,
        Some(7),
        "the coverage table keeps its seven columns"
    );
    for cells in &documented {
        let model_id = cells[0].trim_matches('`');
        let entry = manifest
            .entries
            .iter()
            .find(|entry| entry.model_id == model_id)
            .unwrap_or_else(|| panic!("documented row '{model_id}' is not in the manifest"));
        assert_eq!(
            cells[4],
            entry.corroboration.as_deref().unwrap_or("-"),
            "{model_id} corroboration"
        );
        assert_eq!(
            cells[5],
            entry.release_date.as_deref().unwrap_or("-"),
            "{model_id} release date"
        );
    }
    let published: Vec<&Vec<&str>> = documented
        .iter()
        .filter(|cells| matches!(cells[6], "verified" | "secondary_published"))
        .collect();
    assert_eq!(
        published.len(),
        table.len(),
        "the documentation lists {} published rows but the bundled table holds {}",
        published.len(),
        table.len()
    );
    for cells in documented
        .iter()
        .filter(|cells| !matches!(cells[6], "verified" | "secondary_published"))
    {
        assert_eq!(
            cells[1], "not published",
            "{} publishes no value, so the table must not show a date",
            cells[0]
        );
        assert_eq!(cells[2], "unknown", "{}", cells[0]);
    }
    for cells in published {
        let model_id = cells[0].trim_matches('`');
        let row = table
            .lookup(model_id, CutoffOrigin::ProviderOfficial)
            .or_else(|| table.lookup(model_id, CutoffOrigin::ModelsDev))
            .or_else(|| table.lookup(model_id, CutoffOrigin::OpenRouter))
            .unwrap_or_else(|| panic!("documented row '{model_id}' is not in the table"));
        assert_eq!(row.model_id, model_id);
        assert_eq!(cells[1], row.date, "{model_id} date");
        assert_eq!(cells[2], row.precision.as_str(), "{model_id} precision");
        assert_eq!(cells[3], row.origin.as_str(), "{model_id} origin");
    }

    let counts = block
        .lines()
        .find(|line| line.contains(" rows: "))
        .expect("the block states its row counts");
    let count = |status: &str| {
        manifest
            .entries
            .iter()
            .filter(|entry| entry.status == status)
            .count()
    };
    let expected_counts = format!(
        "{} rows: {} verified, {} secondary published, {} unresolved conflict, {} with no published cutoff",
        manifest.entries.len(),
        count("verified"),
        count("secondary_published"),
        count("unresolved_conflict"),
        count("no_published_cutoff")
    );
    assert!(
        counts.contains(&expected_counts),
        "the documented tier counts disagree with the manifest: {counts}"
    );
}

/// Independently project published rows from raw manifest JSON to catch a shared projection bug in `verify_snapshot`.
#[test]
fn the_bundled_table_is_an_independent_reprojection_of_the_manifest() {
    const RAW: &str = include_str!("../src/meta/knowledge_delta/catalog.json");
    let entries: Vec<serde_json::Value> =
        serde_json::from_str(RAW).expect("the checked-in manifest parses as JSON");
    let mut expected = Vec::new();
    for entry in &entries {
        let status = entry["status"].as_str().unwrap_or_default();
        if status != "verified" && status != "secondary_published" {
            continue;
        }
        let mut aliases: Vec<String> = entry["aliases"]
            .as_array()
            .expect("aliases is an array")
            .iter()
            .map(|alias| alias.as_str().expect("alias is a string").to_string())
            .collect();
        aliases.sort();
        expected.push((
            entry["model_id"].as_str().expect("model_id").to_string(),
            aliases,
            entry["date"].as_str().expect("date").to_string(),
            entry["precision"].as_str().expect("precision").to_string(),
            entry["origin"].as_str().expect("origin").to_string(),
            entry["source_url"]
                .as_str()
                .expect("source_url")
                .to_string(),
            entry["verified_at"]
                .as_str()
                .expect("verified_at")
                .to_string(),
        ));
    }
    expected.sort();
    let table = bundled_cutoff_snapshot();
    let mut actual: Vec<_> = table
        .rows()
        .iter()
        .map(|row| {
            let mut aliases = row.aliases.clone();
            aliases.sort();
            (
                row.model_id.clone(),
                aliases,
                row.date.clone(),
                row.precision.as_str().to_string(),
                row.origin.as_str().to_string(),
                row.source_url.clone(),
                row.verified_at.clone(),
            )
        })
        .collect();
    actual.sort();
    assert_eq!(
        actual, expected,
        "the bundled table and a raw-JSON re-projection of the manifest disagree"
    );
    assert_eq!(
        entries
            .iter()
            .filter(|entry| matches!(
                entry["status"].as_str(),
                Some("verified" | "secondary_published")
            ))
            .count(),
        table.len(),
    );
}
#[test]
fn a_published_mixed_case_row_resolves_under_its_folded_spelling() {
    let table = CutoffTable::from_rows(vec![CutoffRow {
        model_id: "MiniMax-M2".into(),
        aliases: Vec::new(),
        date: "2025-10-27".into(),
        precision: DatePrecision::Day,
        source: "Fixture".into(),
        source_url: "https://example.org/minimax-m2".into(),
        verified_at: "2026-11-20".into(),
        origin: CutoffOrigin::ProviderOfficial,
    }]);
    let exact = resolve_cutoff(
        Some("MiniMax-M2"),
        None,
        &BTreeMap::new(),
        &table,
        None,
        CutoffPolicy::UpperBound,
    )
    .expect("the exact spelling resolves");
    let folded = resolve_cutoff(
        Some("minimax-m2"),
        None,
        &BTreeMap::new(),
        &table,
        None,
        CutoffPolicy::UpperBound,
    )
    .expect("the folded spelling resolves");
    assert_eq!(exact.date, folded.date);
    assert_eq!(exact.origin, folded.origin);
    assert_eq!(folded.origin, CutoffOrigin::ProviderOfficial);
    assert_eq!(folded.basis, CutoffBasis::Published);
    assert_eq!(
        folded.source_url.as_deref(),
        Some("https://example.org/minimax-m2")
    );
}

#[test]
fn an_ambiguous_key_is_refused_by_both_lookup_surfaces() {
    let catalog = parse_catalog(
        r#"[
          {"model_id":"Qwen3-14B","aliases":[],"date":"2025-04-30","precision":"day","source":"Fixture","source_url":"https://example.org/qwen3-14b","verified_at":"2026-11-20","origin":"provider_official","status":"verified","note":"fixture"},
          {"model_id":"qwen3-14b","aliases":[],"date":"2025-04-28","precision":"day","source":"Fixture","source_url":"https://example.org/qwen3-14b-lower","verified_at":"2026-11-20","origin":"provider_official","status":"verified","note":"fixture"}
        ]"#,
    );
    let ambiguous = catalog.ambiguous_folded_keys();
    assert_eq!(ambiguous.len(), 1);
    assert!(ambiguous.contains("qwen3-14b"));
    let table = CutoffTable::from_rows_with_ambiguous_keys(catalog.cutoff_rows(), ambiguous);
    assert!(catalog.entry("QWEN3-14B").is_none());
    assert!(table
        .lookup("QWEN3-14B", CutoffOrigin::ProviderOfficial)
        .is_none());
    assert!(resolve_cutoff(
        Some("QWEN3-14B"),
        None,
        &BTreeMap::new(),
        &table,
        None,
        CutoffPolicy::UpperBound,
    )
    .is_none());
    assert!(resolve_cutoff(
        Some("Qwen3-14B"),
        None,
        &BTreeMap::new(),
        &table,
        None,
        CutoffPolicy::UpperBound,
    )
    .is_some());
}

fn fact_row(model_id: &str, status: &str, release_date: &str, note: &str) -> String {
    format!(
        r#"{{"model_id":"{model_id}","aliases":[],"date":"","precision":"unknown","source":"Fixture","source_url":"https://example.org/{model_id}","verified_at":"2026-11-20","origin":"models_dev","status":"{status}","note":"{note}","release_date":"{release_date}","fact_origin":"models_dev","facts_as_of":"2026-11-20"}}"#
    )
}

#[test]
fn a_divergent_case_folded_collision_is_rejected_unless_conflicted() {
    let divergent = parse_catalog(&format!(
        "[{},{}]",
        fact_row("Qwen3-14B", "no_published_cutoff", "2025-04-30", "fixture"),
        fact_row("qwen3-14b", "no_published_cutoff", "2025-04-28", "fixture")
    ));
    let problems = divergent
        .validate()
        .expect_err("rows with different bounds are rejected");
    assert!(problems.iter().any(|problem| {
        let message = problem.message();
        message.contains("folded key 'qwen3-14b'")
            && message.contains("Qwen3-14B, qwen3-14b")
            && message.contains("mark them unresolved_conflict")
    }));

    let conflicted = parse_catalog(&format!(
        "[{},{}]",
        fact_row(
            "Qwen3-14B",
            "unresolved_conflict",
            "2025-04-30",
            "sources disagree with 'qwen3-14b': 2025-04-30 vs 2025-04-28"
        ),
        fact_row(
            "qwen3-14b",
            "unresolved_conflict",
            "2025-04-28",
            "sources disagree with 'Qwen3-14B': 2025-04-30 vs 2025-04-28"
        )
    ));
    assert!(conflicted.validate().is_ok());
}

#[test]
fn a_shared_bound_case_folded_collision_is_accepted() {
    let shared = parse_catalog(&format!(
        "[{},{}]",
        fact_row(
            "Qwen3-VL-8B-Instruct",
            "no_published_cutoff",
            "2025-10-15",
            "fixture"
        ),
        fact_row(
            "qwen3-vl-8b-instruct",
            "no_published_cutoff",
            "2025-10-15",
            "fixture"
        )
    ));
    assert!(shared
        .ambiguous_folded_keys()
        .contains("qwen3-vl-8b-instruct"));
    assert!(shared.validate().is_ok());
}

#[test]
fn divergent_case_folded_pairs_refuse_while_shared_pairs_keep_their_bound() {
    let catalog = Catalog::embedded();
    for (upper, lower) in [
        ("DeepSeek-V3.2-Exp", "deepseek-v3.2-exp"),
        ("Qwen2.5-72B-Instruct", "qwen2.5-72b-instruct"),
        ("Qwen3-14B", "qwen3-14b"),
    ] {
        for id in [upper, lower] {
            let entry = catalog.entry(id).expect("the exact id resolves to its row");
            assert_eq!(entry.model_id, id);
            assert_eq!(entry.status, "unresolved_conflict");
            let facts = catalog.facts(id).expect("the row yields its facts");
            assert!(facts.conflicted, "{id}");
            assert!(derive_cutoff(&facts).is_none(), "{id}");
        }
        assert!(catalog.entry(&upper.to_ascii_uppercase()).is_none());
    }

    for (upper, lower, bound) in [
        ("Qwen3-VL-8B-Instruct", "qwen3-vl-8b-instruct", "2025-10-15"),
        (
            "DeepSeek-V3.1-Terminus",
            "deepseek-v3.1-terminus",
            "2025-09-29",
        ),
    ] {
        for id in [upper, lower] {
            let entry = catalog.entry(id).expect("the exact id resolves to its row");
            assert_eq!(entry.model_id, id);
            assert_eq!(entry.release_date.as_deref(), Some(bound));
        }
    }

    for id in ["Qwen3-VL-8B-Instruct", "qwen3-vl-8b-instruct"] {
        let facts = catalog.facts(id).expect("the row yields its facts");
        assert!(!facts.conflicted);
        assert_eq!(
            derive_cutoff(&facts)
                .expect("the shared bound derives")
                .fact
                .date
                .normalized()
                .as_deref(),
            Some("2025-10-15")
        );
    }

    let facts = catalog
        .facts("DeepSeek-V3.1-Terminus")
        .expect("the row yields its facts");
    assert_eq!(
        derive_cutoff(&facts)
            .expect("the shared bound derives")
            .fact
            .date
            .normalized()
            .as_deref(),
        Some("2025-09-29")
    );
    assert!(
        catalog
            .facts("deepseek-v3.1-terminus")
            .expect("the row yields its facts")
            .conflicted
    );
}
