use super::{ByteSource, ColumnCursor, NativeUnknown, RowContext};
use {
    crate::storage::maintenance::inspection::native_projection::validate_logical_utf8,
    crate::storage::maintenance::inspection::native_projection::NativeStringLocator,
};

pub(super) fn read<S: ByteSource + ?Sized>(
    cursors: &mut [Option<ColumnCursor<'_, S>>; 5],
    fields: &mut [Option<NativeStringLocator>; 5],
    row: u64,
    context: &RowContext<'_, S>,
) -> Result<(), NativeUnknown> {
    for (field, cursor) in fields.iter_mut().zip(cursors) {
        if field.is_none() {
            *field = cursor.as_mut().unwrap().value(
                row,
                context.header,
                &mut context.scratch.borrow_mut(),
            )?;
        }
    }
    for &locator in fields.iter().flatten() {
        validate_logical_utf8(&context.logical(locator), context.memory)?;
    }
    Ok(())
}
