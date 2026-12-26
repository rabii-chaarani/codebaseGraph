use super::{
    ByteSource, CatalogCursor, NativeSelectedRow, NativeSelectedTable, NativeUnknown, RowContext,
};
use crate::storage::maintenance::inspection::native_projection::ColumnCursor;

mod contains;
mod fields;
mod key;

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &CatalogCursor<'_, S>,
    cursors: &mut [Option<ColumnCursor<'_, S>>; 5],
    kind: NativeSelectedTable,
    group_start: u64,
    row: u64,
    context: &RowContext<'_, S>,
) -> Result<Option<NativeSelectedRow>, NativeUnknown> {
    let mut fields = [None; 5];
    if kind == NativeSelectedTable::Contains {
        let Some(kind) = contains::read(reader, cursors[1].as_mut().unwrap(), row, context)? else {
            return Ok(None);
        };
        fields[1] = Some(kind);
    }
    fields::read(cursors, &mut fields, row, context)?;
    let canonical_key = key::read(reader, fields[4], context)?;
    let ordinal = group_start
        .checked_add(row)
        .ok_or(NativeUnknown::Overflow)?;
    Ok(Some(NativeSelectedRow {
        table: kind,
        ordinal,
        fields,
        canonical_key: Some(canonical_key),
    }))
}
