use super::super::tables::Tables;
use super::{
    frame, index, table, ByteSource, CatalogCursor, CatalogSink, CleanupMemory, NativeUnknown,
};
pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    number: u8,
    frame: frame::SetFrame,
    tables: &mut Tables,
    memory: &CleanupMemory,
    emit: &mut impl CatalogSink,
) -> Result<(), NativeUnknown> {
    for ordinal in 0..frame.count {
        let entry = frame::entry::read(reader, frame.next_id, memory)?;
        if number == 0 {
            table::trace(reader, entry, ordinal as usize, tables, memory, emit)?;
        } else {
            index::trace(reader, entry, tables, memory, emit)?;
        }
    }
    Ok(())
}
