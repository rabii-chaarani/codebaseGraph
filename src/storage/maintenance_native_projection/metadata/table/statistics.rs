use super::{ByteSource, CatalogCursor, NativeUnknown};

pub(super) fn skip<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
) -> Result<(), NativeUnknown> {
    let _cardinality = reader.u64()?;
    let stats = reader.u64()?;
    for _ in 0..stats {
        if reader.flag()? {
            reader.skip(64)?;
        }
    }
    Ok(())
}
