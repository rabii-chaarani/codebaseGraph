use super::super::super::tables::CatalogTableCell;
use super::{entry, ByteSource, CatalogCursor, CleanupMemory, NativeCatalogEvent, NativeUnknown};

mod binding;
mod definition;
mod owner;

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    entry: entry::Entry,
    tables: &mut [CatalogTableCell],
    memory: &CleanupMemory,
) -> Result<NativeCatalogEvent, NativeUnknown> {
    let owner = owner::read(reader, entry.tag, tables, memory)?;
    let definition = definition::read(reader, memory)?;
    let table = tables[owner.slot];
    binding::validate(reader, &entry, &definition, table, tables)?;
    if !table.generated_string_id && reader.matches(owner.kind, b"ART")? {
        return Err(reader.fail(42));
    }
    tables[owner.slot].index = entry.id;
    Ok(NativeCatalogEvent::Index {
        entry: entry.id,
        table: table.id,
        name: definition.name,
        kind: owner.kind,
        property: definition.property,
    })
}
