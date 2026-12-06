use super::{
    column, Address, ByteSource, CatalogCursor, NativeMetadataEvent, NativeUnknown,
    PROFILE_PROPERTIES,
};

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    address: Address,
    available: u64,
    chunks: &mut u64,
    emit: &mut impl FnMut(NativeMetadataEvent) -> Result<(), NativeUnknown>,
) -> Result<(), NativeUnknown> {
    let columns = reader.u64()?;
    if columns > PROFILE_PROPERTIES as u64 {
        return Err(reader.fail(columns));
    }
    let mut rows = None;
    for column in 0..columns {
        let total = column::trace(reader, address, column, available, chunks, emit)?;
        if rows.is_some_and(|n| n != total) {
            return Err(reader.fail(101));
        }
        rows = Some(total);
    }
    let start = reader.u64()?;
    reader.versions()?;
    emit(NativeMetadataEvent::Group {
        table: address.table,
        group: address.group,
        columns,
        rows: rows.unwrap_or(0),
        start,
    })
}
