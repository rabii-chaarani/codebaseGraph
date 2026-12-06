use super::{ByteSource, CatalogCursor, NativeUnknown};

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
) -> Result<(), NativeUnknown> {
    let same = reader.u64()?;
    if same == u64::MAX {
        for _ in 0..2048 {
            let value = reader.u64()?;
            if value != u64::MAX && value >= (1u64 << 63) {
                return Err(reader.fail(96));
            }
        }
    } else if same >= (1u64 << 63) {
        return Err(reader.fail(97));
    }
    Ok(())
}
