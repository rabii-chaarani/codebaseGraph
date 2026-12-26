use super::{ByteSource, CatalogCursor, NativeUnknown};

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
) -> Result<((u8, u8), bool), NativeUnknown> {
    let datatype = reader.primitive()?;
    let is_null = reader.flag()?;
    if reader.u32()? != 0 {
        return Err(reader.fail(73));
    }
    Ok((datatype, is_null))
}
