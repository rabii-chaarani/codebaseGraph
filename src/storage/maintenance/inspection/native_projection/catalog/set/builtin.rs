use super::frame::entry;
use super::{ByteSource, CatalogCursor, CleanupMemory, NativeCatalogEvent, NativeUnknown};

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    next_id: u64,
    memory: &CleanupMemory,
    emit: &mut impl FnMut(NativeCatalogEvent) -> Result<(), NativeUnknown>,
) -> Result<(), NativeUnknown> {
    let entry = entry::read(reader, next_id, memory)?;
    if entry.tag != 41
        || entry.id != 0
        || !reader.matches(entry.name, b"JSON")?
        || reader.primitive()? != (60, 21)
    {
        return Err(reader.fail(87));
    }
    emit(NativeCatalogEvent::BuiltinJsonType {
        id: entry.id,
        name: entry.name,
    })
}
