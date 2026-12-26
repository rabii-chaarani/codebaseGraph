use super::super::super::CatalogCursor;
use super::row_context::RowContext;
use super::{group, ByteSource, NativeUnknown, SelectedMap};

mod trailer;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    groups: u64,
    selected: Option<SelectedMap>,
    context: &RowContext<'_, S>,
    output: &mut super::output::Output<'_>,
) -> Result<(), NativeUnknown> {
    for _ in 0..groups {
        (output.check)()?;
        group::trace(reader, selected, context, output)?;
    }
    reader.skip_table_statistics()?;
    trailer::skip_indexes(reader, context.memory)
}
