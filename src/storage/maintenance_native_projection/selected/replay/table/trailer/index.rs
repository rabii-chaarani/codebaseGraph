use super::{ByteSource, CatalogCursor, CleanupMemory, NativeUnknown};

mod payload;

pub(super) use payload::skip_payload;

pub(super) fn skip_identity<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    memory: &CleanupMemory,
) -> Result<(), NativeUnknown> {
    reader.text(memory)?;
    reader.text(memory)?;
    reader.u64()?;
    let columns = reader.u64()?;
    for _ in 0..columns {
        reader.u32()?;
    }
    Ok(())
}
