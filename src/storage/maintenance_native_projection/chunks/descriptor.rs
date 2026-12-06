use super::{ByteSource, CatalogCursor, NativePrimitiveMetadata, NativeUnknown};

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    available: u64,
) -> Result<(u8, u8, NativePrimitiveMetadata), NativeUnknown> {
    let (logical, physical) = reader.primitive()?;
    let metadata = reader.compression_metadata(available, physical == 11)?;
    let _compression_enabled = reader.flag()?;
    if reader.flag()? {
        let _null = reader.compression_metadata(available, false)?;
    }
    Ok((logical, physical, metadata))
}
