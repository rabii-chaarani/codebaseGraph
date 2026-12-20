use super::{ByteSource, CatalogCursor, CleanupMemory, NativeUnknown};
use crate::storage::maintenance::inspection::validation;

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    memory: &CleanupMemory,
) -> Result<validation::Span, NativeUnknown> {
    if reader.byte()? != 70 {
        return Err(reader.fail(70));
    }
    let alias = reader.text(memory)?;
    if alias.start != alias.end {
        return Err(reader.fail(71));
    }
    let raw = reader.text(memory)?;
    if reader.u64()? != 0 {
        return Err(reader.fail(72));
    }
    Ok(raw)
}
