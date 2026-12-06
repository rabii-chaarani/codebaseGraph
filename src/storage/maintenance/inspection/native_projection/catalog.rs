use super::{
    ByteSource, CatalogCursor, CleanupMemory, NativeCatalogEvent, NativeCatalogTraceFacts,
    NativeUnknown, PROFILE_TABLES,
};

mod input;
mod set;
mod tables;

/// Trace all supported catalog framing before accepting the emitted facts.
/// Callers charge retained events to the same memory account and discard them
/// if any later field or source read fails.
pub(crate) fn trace_native_catalog43<S: ByteSource + ?Sized>(
    source: &S,
    memory: &CleanupMemory,
    emit: &mut impl FnMut(NativeCatalogEvent) -> Result<(), NativeUnknown>,
) -> Result<NativeCatalogTraceFacts, NativeUnknown> {
    let (start, end) = input::locate(source, memory)?;
    let _reservation = input::reserve::<S>(memory)?;
    let mut reader = CatalogCursor::new(source, start, end)?;
    let mut tables = tables::Tables::new();
    for number in 0..10 {
        set::trace(&mut reader, number, &mut tables, memory, emit)?;
    }
    Ok(NativeCatalogTraceFacts {
        tables: PROFILE_TABLES as u64,
        nodes: tables.nodes,
        indexes: tables.indexes,
        consumed_bytes: reader.at - start,
    })
}
