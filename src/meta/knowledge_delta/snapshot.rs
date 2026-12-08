use std::sync::OnceLock;

use crate::core::knowledge_delta::CutoffTable;

use super::catalog::Catalog;

/// The bundled cutoff rows the resolver may use.
///
/// Built once from the embedded manifest instead of being written out per row, so
/// a published value is recorded in exactly one place. `Catalog::cutoff_rows`
/// decides membership, and `Catalog::verify_snapshot` checks the projection.
pub fn bundled_cutoff_snapshot() -> &'static CutoffTable {
    static TABLE: OnceLock<CutoffTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        let catalog = Catalog::embedded();
        CutoffTable::from_rows_with_ambiguous_keys(
            catalog.cutoff_rows(),
            catalog.ambiguous_folded_keys(),
        )
    })
}
