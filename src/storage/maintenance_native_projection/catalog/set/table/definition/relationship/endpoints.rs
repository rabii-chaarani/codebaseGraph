use super::{ByteSource, CatalogCursor, NativeCatalogEvent, NativeUnknown};

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    table: u64,
    emit: &mut impl FnMut(NativeCatalogEvent) -> Result<(), NativeUnknown>,
) -> Result<(), NativeUnknown> {
    let count = reader.u64()?;
    for _ in 0..count {
        let bytes = reader.array::<24>()?;
        let source = u64::from_le_bytes(bytes[..8].try_into().unwrap());
        let target = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
        let inner = u64::from_le_bytes(bytes[16..24].try_into().unwrap());
        let source_flag = reader.flag()?;
        let target_flag = reader.flag()?;
        emit(NativeCatalogEvent::RelationshipEndpoint {
            table,
            source,
            target,
            inner,
            source_flag,
            target_flag,
        })?;
    }
    Ok(())
}
