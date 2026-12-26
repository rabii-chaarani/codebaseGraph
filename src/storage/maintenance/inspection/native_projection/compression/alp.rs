use super::{ByteSource, CatalogCursor, NativeUnknown};

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
) -> Result<(), NativeUnknown> {
    reader.skip(10)?; // Exponent, factor, exception count and exception capacity.
    let bytes = reader.array::<33>()?;
    if !matches!(bytes[32], 0 | 1 | 3) {
        return Err(reader.fail(91));
    }
    Ok(())
}
