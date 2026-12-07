use super::{ByteSource, CatalogCursor, CleanupMemory, NativeCatalogEvent, NativeUnknown};

mod endpoints;
mod group;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    table: u64,
    memory: &CleanupMemory,
    emit: &mut impl FnMut(NativeCatalogEvent) -> Result<(), NativeUnknown>,
) -> Result<(), NativeUnknown> {
    emit(group::read(reader, table)?)?;
    let storage = reader.text(memory)?;
    if storage.start != storage.end || reader.flag()? {
        return Err(reader.fail(80));
    }
    endpoints::trace(reader, table, emit)?;
    if reader.byte()? != 0 {
        return Err(reader.fail(82));
    }
    Ok(())
}
