use super::input::Rows;
use super::{ByteSource, CatalogCursor, NativeSelectedRow, NativeUnknown, RowContext};
use crate::storage::maintenance::inspection::native_projection::NativeSelectedTable;

mod accept;
mod open;
mod projection;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &CatalogCursor<'_, S>,
    frame: Rows,
    kind: NativeSelectedTable,
    context: &RowContext<'_, S>,
    check: &mut impl FnMut() -> Result<(), NativeUnknown>,
    emit: &mut impl FnMut(NativeSelectedRow) -> Result<(), NativeUnknown>,
    emitted: &mut u64,
) -> Result<(), NativeUnknown> {
    let mut cursors = open::cursors(reader, context.source, &frame)?;
    for row in 0..frame.count {
        check()?;
        if !cursors.versions.visible(row)? {
            continue;
        }
        if let Some(row) = projection::read(
            reader,
            &mut cursors.columns,
            kind,
            frame.start,
            row,
            context,
        )? {
            accept::emit(row, emit, emitted)?;
        }
    }
    Ok(())
}
