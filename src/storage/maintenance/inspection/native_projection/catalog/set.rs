use super::tables::Tables;
use super::{ByteSource, CatalogCursor, CleanupMemory, NativeCatalogEvent, NativeUnknown};

mod builtin;
mod frame;
mod index;
pub(super) mod table;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    number: u8,
    tables: &mut Tables,
    memory: &CleanupMemory,
    emit: &mut impl FnMut(NativeCatalogEvent) -> Result<(), NativeUnknown>,
) -> Result<(), NativeUnknown> {
    let frame = frame::read(reader, number, tables.nodes, emit)?;
    match number {
        0 => table::trace(reader, frame, tables, memory, emit),
        3 => builtin::trace(reader, frame.next_id, memory, emit),
        4 => index::trace(reader, frame, tables, memory, emit),
        _ => Ok(()),
    }
}
