use super::input::Rows;
use super::{ByteSource, CatalogCursor, NativeSelectedRow, NativeUnknown, RowContext};
use crate::storage::maintenance::inspection::native_projection::NativeSelectedTable;

mod open;
mod projection;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &CatalogCursor<'_, S>,
    frame: Rows,
    kind: NativeSelectedTable,
    context: &RowContext<'_, S>,
    output: &mut super::super::output::Output<'_>,
) -> Result<(), NativeUnknown> {
    let mut cursors = open::cursors(reader, context.source, &frame)?;
    for row in 0..frame.count {
        (output.check)()?;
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
            super::super::output::accept(output, row)?;
        }
    }
    Ok(())
}
