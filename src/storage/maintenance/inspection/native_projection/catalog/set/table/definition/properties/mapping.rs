use super::{ByteSource, CatalogCursor, NativeCatalogEvent, NativeUnknown, PropertyCell};

mod binding;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    cells: &mut [PropertyCell],
    next_column: u32,
    table: u64,
    emit: &mut impl FnMut(NativeCatalogEvent) -> Result<(), NativeUnknown>,
) -> Result<(), NativeUnknown> {
    let count = reader.u64()?;
    if count != cells.len() as u64 {
        return Err(reader.fail(count));
    }
    for _ in 0..count {
        let (property, column) = binding::read(reader, cells, next_column)?;
        emit(NativeCatalogEvent::Column {
            table,
            property,
            column,
        })?;
    }
    Ok(())
}
