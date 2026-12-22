use super::{ByteSource, CatalogCursor, NativeUnknown};

#[derive(PartialEq, Eq)]
pub(super) struct Payload {
    pub(super) column: u32,
    pub(super) key_type: u8,
    pub(super) primary: bool,
    pub(super) builtin: bool,
    pub(super) storage_bytes: u64,
}

// Ladybug 0.19.0 stores the generated string primary key in column 0.
// Its ART record has a 16-byte opaque payload.
pub(super) const STRING_ART: Payload = Payload {
    column: 0,
    key_type: 20,
    primary: true,
    builtin: true,
    storage_bytes: 16,
};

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
