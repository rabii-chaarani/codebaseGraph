use super::{Address, ByteSource, CatalogCursor, NativeMetadataEvent, NativeUnknown};

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    address: Address,
    column: u64,
    available: u64,
    chunks: &mut u64,
    emit: &mut impl FnMut(NativeMetadataEvent) -> Result<(), NativeUnknown>,
) -> Result<u64, NativeUnknown> {
    let _compression_enabled = reader.flag()?;
    let segments = reader.u64()?;
    let mut total = 0u64;
    for segment in 0..segments {
        let (logical, physical, metadata) = reader.chunk_data(available)?;
        total = total
            .checked_add(metadata.values)
            .ok_or(NativeUnknown::Overflow)?;
        *chunks = chunks.checked_add(1).ok_or(NativeUnknown::Overflow)?;
        emit(NativeMetadataEvent::Chunk {
            table: address.table,
            group: address.group,
            column,
            segment,
            logical,
            physical,
            metadata,
        })?;
    }
    Ok(total)
}
