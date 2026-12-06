use super::{ByteSource, CatalogCursor, CleanupMemory, NativeMetadataEvent, NativeUnknown};

mod identity;
mod payload;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    table: u64,
    memory: &CleanupMemory,
    count: &mut u64,
    emit: &mut impl FnMut(NativeMetadataEvent) -> Result<(), NativeUnknown>,
) -> Result<(), NativeUnknown> {
    let indexes = reader.u64()?;
    *count = count.checked_add(indexes).ok_or(NativeUnknown::Overflow)?;
    for _ in 0..indexes {
        emit(read_index(reader, table, memory)?)?;
    }
    Ok(())
}

fn read_index<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    table: u64,
    memory: &CleanupMemory,
) -> Result<NativeMetadataEvent, NativeUnknown> {
    let (name, kind) = identity::read(reader, table, memory)?;
    let body = payload::read(reader)?;
    Ok(NativeMetadataEvent::Index {
        table,
        name,
        kind,
        column: body.column,
        key_type: body.key_type,
        primary: body.primary,
        builtin: body.builtin,
        storage_bytes: body.storage_bytes,
    })
}
