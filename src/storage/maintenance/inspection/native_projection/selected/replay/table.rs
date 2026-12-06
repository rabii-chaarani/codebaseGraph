use super::super::super::CatalogCursor;
use super::row_context::RowContext;
use super::{group, ByteSource, NativeSelectedRow, NativeUnknown, SelectedMap};

mod trailer;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    groups: u64,
    selected: Option<SelectedMap>,
    context: &RowContext<'_, S>,
    check: &mut impl FnMut() -> Result<(), NativeUnknown>,
    emit: &mut impl FnMut(NativeSelectedRow) -> Result<(), NativeUnknown>,
    emitted: &mut u64,
) -> Result<(), NativeUnknown> {
    for _ in 0..groups {
        check()?;
        group::trace(reader, selected, context, check, emit, emitted)?;
    }
    reader.skip_table_statistics()?;
    trailer::skip_indexes(reader, context.memory)
}
