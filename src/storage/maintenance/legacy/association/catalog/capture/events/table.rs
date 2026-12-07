use super::{ByteSource, Catalog, LegacyIssue};
use crate::storage::maintenance::legacy::association::catalog::schema::{
    tables::TABLE_NAMES, NODE_TABLES,
};
use crate::storage::maintenance::legacy::association::{raw_equal, Span};

pub(super) fn record(
    catalog: &mut Catalog,
    source: &dyn ByteSource,
    id: u64,
    name: Span,
    node: bool,
) -> Result<(), LegacyIssue> {
    for (index, expected) in TABLE_NAMES.iter().enumerate() {
        if !raw_equal(source, name, expected.as_bytes())? {
            continue;
        }
        let cell = &mut catalog.cells[index];
        if cell.seen || node != (index < NODE_TABLES) {
            return Err(LegacyIssue::Unknown);
        }
        cell.id = id;
        cell.seen = true;
        return Ok(());
    }
    Err(LegacyIssue::Unknown)
}

pub(super) fn index(catalog: &Catalog, id: u64) -> Result<usize, LegacyIssue> {
    catalog
        .cells
        .iter()
        .position(|cell| cell.seen && cell.id == id)
        .ok_or(LegacyIssue::Unknown)
}
