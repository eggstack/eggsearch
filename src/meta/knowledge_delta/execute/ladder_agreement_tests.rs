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
            other => {
                panic!("{spelling} resolved as {other:?} in the catalog, not as an ambiguous key")
            }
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
