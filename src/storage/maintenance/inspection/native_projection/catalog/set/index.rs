use super::super::tables::Tables;
use super::frame::entry;
use super::{ByteSource, CatalogCursor, CleanupMemory, NativeCatalogEvent, NativeUnknown};

mod record;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    entry: entry::Entry,
    tables: &mut Tables,
    memory: &CleanupMemory,
    emit: &mut impl super::CatalogSink,
) -> Result<(), NativeUnknown> {
    emit(record::read(reader, entry, &mut tables.cells, memory)?)?;
    tables.indexes += 1;
    Ok(())
}
