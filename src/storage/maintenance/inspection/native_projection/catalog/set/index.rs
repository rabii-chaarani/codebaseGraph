use super::frame::{entry, SetFrame};
use super::{ByteSource, CatalogCursor, CleanupMemory, NativeCatalogEvent, NativeUnknown, Tables};

mod record;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    set: SetFrame,
    tables: &mut Tables,
    memory: &CleanupMemory,
    emit: &mut impl FnMut(NativeCatalogEvent) -> Result<(), NativeUnknown>,
) -> Result<(), NativeUnknown> {
    for _ in 0..set.count {
        let entry = entry::read(reader, set.next_id, memory)?;
        emit(record::read(reader, entry, &mut tables.cells, memory)?)?;
        tables.indexes += 1;
    }
    Ok(())
}
