use super::super::CleanupMemory;
use super::{ByteSource, CatalogCursor, NativeUnknown};

mod index;

pub(super) fn skip_indexes<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    memory: &CleanupMemory,
) -> Result<(), NativeUnknown> {
    let count = reader.u64()?;
    for _ in 0..count {
        index::skip_identity(reader, memory)?;
        index::skip_payload(reader)?;
    }
    Ok(())
}
