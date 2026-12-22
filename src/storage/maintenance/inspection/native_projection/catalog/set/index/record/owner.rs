use super::{ByteSource, CatalogCursor, CatalogTableCell, CleanupMemory, NativeUnknown};
use crate::storage::maintenance::inspection::validation::Span;

pub(super) struct Owner {
    pub(super) slot: usize,
    pub(super) kind: Span,
}

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    tag: u8,
    tables: &[CatalogTableCell],
    memory: &CleanupMemory,
) -> Result<Owner, NativeUnknown> {
    if tag != 42 {
        return Err(reader.fail(u64::from(tag)));
    }
    let kind = reader.text(memory)?;
    if !reader.matches(kind, b"HASH")? && !reader.matches(kind, b"ART")? {
        return Err(reader.fail(42));
    }
    let table = reader.u64()?;
    let slot = tables
        .iter()
        .position(|cell| cell.id == table && cell.node)
        .ok_or_else(|| reader.fail(table))?;
    Ok(Owner { slot, kind })
}
