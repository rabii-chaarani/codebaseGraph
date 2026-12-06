use super::{ByteSource, CatalogCursor, NativePrimitiveMetadata, NativeUnknown};

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    available: u64,
    expected: (u8, u8),
) -> Result<NativePrimitiveMetadata, NativeUnknown> {
    if reader.primitive()? != expected {
        return Err(reader.fail(111));
    }
    let metadata = reader.compression_metadata(available, false)?;
    reader.flag()?;
    if reader.flag()? {
        return Err(reader.fail(112));
    }
    Ok(metadata)
}
