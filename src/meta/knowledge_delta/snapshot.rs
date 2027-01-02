use std::sync::OnceLock;

use crate::core::knowledge_delta::CutoffTable;

use super::catalog::Catalog;

/// Build the embedded cutoff snapshot once so each published value has a single source.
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
