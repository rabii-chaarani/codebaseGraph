use super::{ByteSource, CatalogCursor, ColumnCursor, NativeUnknown, RowContext};
use {
    crate::storage::maintenance::inspection::native_projection::logical_matches,
    crate::storage::maintenance::inspection::native_projection::validate_logical_utf8,
    crate::storage::maintenance::inspection::native_projection::NativeStringLocator,
};

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &CatalogCursor<'_, S>,
    cursor: &mut ColumnCursor<'_, S>,
    row: u64,
    context: &RowContext<'_, S>,
) -> Result<Option<NativeStringLocator>, NativeUnknown> {
    let kind = cursor
        .value(row, context.header, &mut context.scratch.borrow_mut())?
        .ok_or_else(|| reader.fail(119))?;
    let logical = context.logical(kind);
    validate_logical_utf8(&logical, context.memory)?;
    if logical_matches(&logical, b"repository_source_root")?
        || logical_matches(&logical, b"source_root_file")?
    {
        return Ok(Some(kind));
    }
    Ok(None)
}
