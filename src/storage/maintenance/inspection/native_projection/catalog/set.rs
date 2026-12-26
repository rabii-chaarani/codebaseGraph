use super::{ByteSource, CatalogCursor, CleanupMemory, NativeCatalogEvent, NativeUnknown};

mod builtin;
mod entries;
mod frame;
mod index;
pub(super) mod table;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    number: u8,
    tables: &mut super::tables::Tables,
    memory: &CleanupMemory,
    emit: &mut impl FnMut(NativeCatalogEvent) -> Result<(), NativeUnknown>,
) -> Result<(), NativeUnknown> {
    let frame = frame::read(reader, number, tables.nodes, emit)?;
    match number {
        0 | 4 => entries::trace(reader, number, frame, tables, memory, emit),
        3 => builtin::trace(reader, frame.next_id, memory, emit),
        _ => Ok(()),
    }
}

trait CatalogSink: FnMut(NativeCatalogEvent) -> Result<(), NativeUnknown> {}
impl<F: FnMut(NativeCatalogEvent) -> Result<(), NativeUnknown>> CatalogSink for F {}
