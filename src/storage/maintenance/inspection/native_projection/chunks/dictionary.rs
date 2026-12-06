use super::{descriptor, ByteSource, CatalogCursor, NativePrimitiveMetadata, NativeUnknown};

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    available: u64,
    values: u64,
) -> Result<(), NativeUnknown> {
    let (index_l, index_p, index) = read_child(reader, available)?;
    let (offset_l, offset_p, _offset) = read_child(reader, available)?;
    let (data_l, data_p, _data) = read_child(reader, available)?;
    let types = [(index_l, index_p), (offset_l, offset_p), (data_l, data_p)];
    if types != [(28, 7), (27, 6), (30, 9)] || index.values != values {
        return Err(reader.fail(94));
    }
    Ok(())
}

fn read_child<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    available: u64,
) -> Result<(u8, u8, NativePrimitiveMetadata), NativeUnknown> {
    let child = descriptor::read(reader, available)?;
    if matches!(child.1, 20 | 21) {
        return Err(reader.fail(93));
    }
    Ok(child)
}
