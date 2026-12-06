use super::super::super::{CatalogCursor, NativeHeader43Facts};
use super::row_context::RowContext;
use super::{ByteSource, NativeSelectedRow, NativeUnknown, SelectedMap};

mod input;
mod rows;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    selected: Option<SelectedMap>,
    context: &RowContext<'_, S>,
    check: &mut impl FnMut() -> Result<(), NativeUnknown>,
    emit: &mut impl FnMut(NativeSelectedRow) -> Result<(), NativeUnknown>,
    emitted: &mut u64,
) -> Result<(), NativeUnknown> {
    let frame = input::read(reader, selected, context.header)?;
    if let (Some(frame), Some(map)) = (frame, selected) {
        rows::trace(reader, frame, map.kind, context, check, emit, emitted)?;
    }
    Ok(())
}
