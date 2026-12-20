use super::super::tables::Tables;
use super::frame::entry;
use super::{ByteSource, CatalogCursor, CleanupMemory, NativeCatalogEvent, NativeUnknown};

mod admit;
pub(in crate::storage::maintenance::inspection::native_projection::catalog) mod definition;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    entry: entry::Entry,
    ordinal: usize,
    tables: &mut Tables,
    memory: &CleanupMemory,
    emit: &mut impl super::CatalogSink,
) -> Result<(), NativeUnknown> {
    let table = admit::register(reader, tables, ordinal, entry)?;
    definition::trace(reader, table, memory, emit)?;
    Ok(())
}
