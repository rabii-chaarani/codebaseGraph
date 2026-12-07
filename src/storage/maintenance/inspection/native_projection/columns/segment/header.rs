use super::{ByteSource, CatalogCursor, NativePrimitiveMetadata, NativeUnknown};

pub(super) struct Header {
    pub(super) datatype: (u8, u8),
    pub(super) parent: NativePrimitiveMetadata,
    pub(super) null: Option<NativePrimitiveMetadata>,
}

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    available: u64,
) -> Result<Header, NativeUnknown> {
    let datatype = reader.primitive()?;
    if !matches!(datatype, (50, 20) | (60, 21)) {
        return Err(reader.fail(110));
    }
    let parent = reader.compression_metadata(available, false)?;
    reader.flag()?;
    let null = if reader.flag()? {
        Some(reader.compression_metadata(available, false)?)
    } else {
        None
    };
    Ok(Header {
        datatype,
        parent,
        null,
    })
}
