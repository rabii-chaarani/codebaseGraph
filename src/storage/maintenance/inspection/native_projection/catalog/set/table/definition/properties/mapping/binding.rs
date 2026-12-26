use super::{ByteSource, CatalogCursor, NativeUnknown, PropertyCell};

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    cells: &mut [PropertyCell],
    next_column: u32,
) -> Result<(u32, u32), NativeUnknown> {
    let property = reader.u32()?;
    let column = reader.u32()?;
    if cells
        .iter()
        .any(|cell| cell.mapped && cell.column == column)
    {
        return Err(reader.fail(u64::from(column)));
    }
    let Some(cell) = cells.iter_mut().find(|cell| cell.id == property) else {
        return Err(reader.fail(u64::from(property)));
    };
    if cell.mapped || column >= next_column {
        return Err(reader.fail(u64::from(column)));
    }
    cell.mapped = true;
    cell.column = column;
    Ok((property, column))
}
