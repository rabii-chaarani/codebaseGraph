use super::frame::{entry, SetFrame};
use super::{ByteSource, CatalogCursor, CleanupMemory, NativeCatalogEvent, NativeUnknown, Tables};

mod admit;
pub(in crate::storage::maintenance::inspection::native_projection::catalog) mod definition;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    set: SetFrame,
    tables: &mut Tables,
    memory: &CleanupMemory,
    emit: &mut impl FnMut(NativeCatalogEvent) -> Result<(), NativeUnknown>,
) -> Result<(), NativeUnknown> {
    for ordinal in 0..set.count as usize {
        let entry = entry::read(reader, set.next_id, memory)?;
        let table = admit::register(reader, tables, ordinal, entry)?;
        definition::trace(reader, table, memory, emit)?;
    }
    Ok(())
}
