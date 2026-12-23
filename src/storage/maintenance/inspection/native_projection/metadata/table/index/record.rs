use super::*;
pub(super) fn read_index<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    table: u64,
    expected: Index,
    memory: &CleanupMemory,
) -> Result<NativeMetadataEvent, NativeUnknown> {
    let (name, kind) = identity::read(reader, table, expected, memory)?;
    let body = payload::read(reader)?;
    if reader.matches(kind, b"ART")? && body != payload::STRING_ART {
        return Err(reader.fail(104));
    }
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
