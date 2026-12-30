use super::super::{ByteSource, CatalogCursor, CleanupMemory, NativeUnknown};
use super::{group, NativeMetadataEvent, NativeMetadataTraceFacts};

mod index;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    node: super::node_tables::Node,
    available: u64,
    memory: &CleanupMemory,
    facts: &mut NativeMetadataTraceFacts,
    emit: &mut impl FnMut(NativeMetadataEvent) -> Result<(), NativeUnknown>,
) -> Result<(), NativeUnknown> {
    let table = node.id;
    let groups = reader.u64()?;
    facts.groups = facts
        .groups
        .checked_add(groups)
        .ok_or(NativeUnknown::Overflow)?;
    emit(NativeMetadataEvent::Table { id: table, groups })?;
    for _ in 0..groups {
        group::trace(reader, table, available, &mut facts.chunks, emit)?;
    }
    reader.skip_table_statistics()?;
    index::trace(reader, node, memory, &mut facts.indexes, emit)
}
