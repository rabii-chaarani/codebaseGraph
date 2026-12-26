use super::{deletion, ByteSource, CatalogCursor, NativeUnknown};

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
) -> Result<(), NativeUnknown> {
    let [insert, deleted] = reader.array()?;
    if !matches!(insert, 0 | 2) || deleted > 1 {
        return Err(reader.fail(95));
    }
    if deleted == 1 {
        return deletion::read(reader);
    }
    Ok(())
}
