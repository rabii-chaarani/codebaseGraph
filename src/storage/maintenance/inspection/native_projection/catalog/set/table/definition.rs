use super::super::super::tables::CatalogTableCell;
use super::{ByteSource, CatalogCursor, CleanupMemory, NativeCatalogEvent, NativeUnknown};

mod node;
mod properties;
mod relationship;

pub(in crate::storage::maintenance::inspection::native_projection::catalog) use properties::SCRATCH_BYTES;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    table: &mut CatalogTableCell,
    memory: &CleanupMemory,
    emit: &mut impl FnMut(NativeCatalogEvent) -> Result<(), NativeUnknown>,
) -> Result<(), NativeUnknown> {
    emit(NativeCatalogEvent::Table {
        id: table.id,
        name: table.name,
        node: table.node,
    })?;
    properties::trace(reader, table, memory, emit)?;
    if table.node {
        node::validate(reader, memory)
    } else {
        relationship::trace(reader, table.id, memory, emit)
    }
}
