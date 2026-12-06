use super::{ByteSource, CatalogCursor, NativeCatalogEvent, NativeUnknown};

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    table: u64,
) -> Result<NativeCatalogEvent, NativeUnknown> {
    let [source_multiplicity, target_multiplicity, direction] = reader.array()?;
    if source_multiplicity > 1 || target_multiplicity > 1 || direction > 2 {
        return Err(reader.fail(79));
    }
    Ok(NativeCatalogEvent::RelationshipGroup {
        table,
        source_multiplicity,
        target_multiplicity,
        direction,
    })
}
