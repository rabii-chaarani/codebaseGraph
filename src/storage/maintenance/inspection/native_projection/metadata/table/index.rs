use super::super::node_tables::{Index, Node};
use super::{ByteSource, CatalogCursor, CleanupMemory, NativeMetadataEvent, NativeUnknown};

mod identity;
mod payload;
mod record;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    node: Node,
    memory: &CleanupMemory,
    count: &mut u64,
    emit: &mut impl FnMut(NativeMetadataEvent) -> Result<(), NativeUnknown>,
) -> Result<(), NativeUnknown> {
    let indexes = reader.u64()?;
    if indexes != u64::from(node.index.is_some()) {
        return Err(reader.fail(101));
    }
    if let Some(index) = node.index {
        *count = count.checked_add(1).ok_or(NativeUnknown::Overflow)?;
        emit(record::read_index(reader, node.id, index, memory)?)?;
    }
    Ok(())
}
