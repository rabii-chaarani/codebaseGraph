use super::{ByteSource, CatalogCursor, NativeUnknown};

pub(super) struct Payload {
    pub(super) column: u32,
    pub(super) key_type: u8,
    pub(super) primary: bool,
    pub(super) builtin: bool,
    pub(super) storage_bytes: u64,
}

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
) -> Result<Payload, NativeUnknown> {
    let column = reader.u32()?;
    if reader.u64()? != 1 {
        return Err(reader.fail(103));
    }
    let key_type = reader.byte()?;
    let primary = reader.flag()?;
    let builtin = reader.flag()?;
    let storage_bytes = reader.u64()?;
    reader.skip(storage_bytes)?;
    Ok(Payload {
        column,
        key_type,
        primary,
        builtin,
        storage_bytes,
    })
}
