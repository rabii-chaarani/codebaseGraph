use super::{ByteSource, CatalogCursor, NativePrimitiveMetadata, NativeUnknown};

mod child;

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    available: u64,
) -> Result<[NativePrimitiveMetadata; 3], NativeUnknown> {
    let index = child::read(reader, available, (28, 7))?;
    let offsets = child::read(reader, available, (27, 6))?;
    let data = child::read(reader, available, (30, 9))?;
    Ok([index, offsets, data])
}
