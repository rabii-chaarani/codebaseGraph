use super::{ByteSource, CatalogCursor, NativeUnknown, RowContext};
use crate::storage::maintenance::inspection::validation::Span;
use {
    crate::storage::maintenance::inspection::native_projection::metadata_canonical_key,
    crate::storage::maintenance::inspection::native_projection::NativeStringLocator,
};

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &CatalogCursor<'_, S>,
    locator: Option<NativeStringLocator>,
    context: &RowContext<'_, S>,
) -> Result<Span, NativeUnknown> {
    let locator = locator.ok_or_else(|| reader.fail(120))?;
    metadata_canonical_key(&context.logical(locator), context.memory)?
        .ok_or_else(|| reader.fail(120))
}
