use super::{ByteSource, CatalogCursor, CleanupMemory, NativeUnknown};
use crate::storage::maintenance::inspection::validation::Span;

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    table: u64,
    expected: super::Index,
    memory: &CleanupMemory,
) -> Result<(Span, Span), NativeUnknown> {
    let name = reader.text(memory)?;
    let kind = reader.text(memory)?;
    if !reader.concat_matches(name, b"", expected.name, b"")?
        || !reader.concat_matches(kind, b"", expected.kind, b"")?
        || (reader.u64()?, reader.u64()?) != (table, 1)
    {
        return Err(reader.fail(102));
    }
    Ok((name, kind))
}
