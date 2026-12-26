use super::{ByteSource, CatalogCursor, NativePrimitiveMetadata, NativeUnknown};

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
) -> Result<NativePrimitiveMetadata, NativeUnknown> {
    let bytes = reader.array::<49>()?;
    Ok(NativePrimitiveMetadata {
        page: u32::from_le_bytes(bytes[..4].try_into().unwrap()),
        pages: u32::from_le_bytes(bytes[4..8].try_into().unwrap()),
        values: u64::from_le_bytes(bytes[8..16].try_into().unwrap()),
        min: bytes[16..32].try_into().unwrap(),
        max: bytes[32..48].try_into().unwrap(),
        compression: bytes[48],
    })
}
