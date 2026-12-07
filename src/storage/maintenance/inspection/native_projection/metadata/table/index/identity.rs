use super::{ByteSource, CatalogCursor, CleanupMemory, NativeUnknown};
use crate::storage::maintenance::inspection::validation::Span;

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    table: u64,
    memory: &CleanupMemory,
) -> Result<(Span, Span), NativeUnknown> {
    let name = reader.text(memory)?;
    let kind = reader.text(memory)?;
    if !reader.matches(kind, b"HASH")? || reader.u64()? != table || reader.u64()? != 1 {
        return Err(reader.fail(102));
    }
    Ok((name, kind))
}
