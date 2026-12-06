use super::definition::Definition;
use super::entry::Entry;
use super::{ByteSource, CatalogCursor, CatalogTableCell, NativeUnknown};

mod names;

pub(super) fn validate<S: ByteSource + ?Sized>(
    reader: &CatalogCursor<'_, S>,
    entry: &Entry,
    definition: &Definition,
    table: CatalogTableCell,
    tables: &[CatalogTableCell],
) -> Result<(), NativeUnknown> {
    if table.index != u64::MAX
        || tables.iter().any(|cell| cell.index == entry.id)
        || definition.property != table.primary
    {
        return Err(reader.fail(83));
    }
    names::validate(reader, entry.name, definition.name, table)
}
