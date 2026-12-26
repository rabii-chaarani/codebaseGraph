use super::{ByteSource, CatalogCursor, CleanupMemory, NativeUnknown};

pub(super) fn validate<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    memory: &CleanupMemory,
) -> Result<(), NativeUnknown> {
    let primary = reader.text(memory)?;
    if !reader.matches(primary, b"id")? {
        return Err(reader.fail(76));
    }
    if reader.u64()? != 0 {
        return Err(reader.fail(77));
    }
    let storage = reader.text(memory)?;
    if storage.start != storage.end || reader.byte()? != 0 {
        return Err(reader.fail(78));
    }
    Ok(())
}
