use super::{ByteSource, CatalogCursor, CleanupMemory, NativeUnknown};
use crate::storage::maintenance::inspection::validation::Span;

mod payload;

pub(super) fn consume<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    memory: &CleanupMemory,
    raw: Span,
    datatype: (u8, u8),
    expected: (u8, u8),
) -> Result<(), NativeUnknown> {
    if !reader.matches(raw, b"NULL")? || (datatype != (0, 0) && datatype != expected) {
        return Err(reader.fail(74));
    }
    payload::skip(reader, memory, datatype.1)
}
