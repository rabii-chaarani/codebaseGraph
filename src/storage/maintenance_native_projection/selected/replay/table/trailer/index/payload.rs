use super::{ByteSource, CatalogCursor, NativeUnknown};

pub(in super::super) fn skip_payload<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
) -> Result<(), NativeUnknown> {
    let bytes = reader.u64()?;
    reader.skip(bytes)?;
    reader.flag()?;
    reader.flag()?;
    let bytes = reader.u64()?;
    reader.skip(bytes)
}
