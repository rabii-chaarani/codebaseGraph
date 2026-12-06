use super::super::PROFILE_TABLES;
use super::{ByteSource, CatalogCursor, NativeCatalogEvent, NativeUnknown};

pub(super) mod entry;

pub(super) struct SetFrame {
    pub(super) next_id: u64,
    pub(super) count: u64,
}

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    number: u8,
    nodes: u64,
    emit: &mut impl FnMut(NativeCatalogEvent) -> Result<(), NativeUnknown>,
) -> Result<SetFrame, NativeUnknown> {
    let next_id = reader.u64()?;
    let count = reader.u64()?;
    emit(NativeCatalogEvent::Set {
        number,
        next_id,
        count,
    })?;
    let supported_count = match number {
        0 => count == PROFILE_TABLES as u64,
        3 => count == 1,
        4 => count <= nodes,
        _ => count == 0,
    };
    if !supported_count {
        return Err(reader.fail(count));
    }
    Ok(SetFrame { next_id, count })
}
