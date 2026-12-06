use super::{ByteSource, CatalogCursor, CleanupMemory, NativeUnknown, PROFILE_PROPERTIES};

pub(super) struct Limits {
    pub(super) next_column: u32,
    pub(super) next_property: u32,
    pub(super) definitions: usize,
}

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    memory: &CleanupMemory,
) -> Result<Limits, NativeUnknown> {
    let comment = reader.text(memory)?;
    if comment.start != comment.end {
        return Err(reader.fail(75));
    }
    let bytes = reader.array::<16>()?;
    let next_column = u32::from_le_bytes(bytes[..4].try_into().unwrap());
    let next_property = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    let definitions = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
    if definitions > PROFILE_PROPERTIES as u64
        || next_property > PROFILE_PROPERTIES as u32
        || next_column > PROFILE_PROPERTIES as u32 + 1
    {
        return Err(reader.fail(definitions));
    }
    Ok(Limits {
        next_column,
        next_property,
        definitions: definitions as usize,
    })
}
