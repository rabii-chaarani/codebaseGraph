use super::super::super::tables::CatalogTableCell;
use super::entry::Entry;
use super::{ByteSource, CatalogCursor, NativeUnknown, Tables};

pub(super) fn register<'t, S: ByteSource + ?Sized>(
    reader: &CatalogCursor<'_, S>,
    tables: &'t mut Tables,
    ordinal: usize,
    entry: Entry,
) -> Result<&'t mut CatalogTableCell, NativeUnknown> {
    if !matches!(entry.tag, 0 | 2) {
        return Err(reader.fail(u64::from(entry.tag)));
    }
    if tables.cells[..ordinal]
        .iter()
        .any(|table| table.id == entry.id)
    {
        return Err(reader.fail(entry.id));
    }
    let table = &mut tables.cells[ordinal];
    table.id = entry.id;
    table.name = entry.name;
    table.node = entry.tag == 0;
    tables.nodes += u64::from(table.node);
    Ok(table)
}
