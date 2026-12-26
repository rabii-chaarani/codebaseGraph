use super::super::{ByteSource, CatalogCursor, CleanupMemory, NativeUnknown};
use crate::storage::maintenance::inspection::validation::Span;

pub(in super::super) struct Entry {
    pub(in super::super) tag: u8,
    pub(in super::super) name: Span,
    pub(in super::super) id: u64,
}

pub(in super::super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    next_id: u64,
    memory: &CleanupMemory,
) -> Result<Entry, NativeUnknown> {
    let tag = reader.byte()?;
    let name = reader.text(memory)?;
    let id = reader.u64()?;
    let parent = reader.flag()?;
    if id >= next_id || parent {
        return Err(reader.fail(id));
    }
    Ok(Entry { tag, name, id })
}
