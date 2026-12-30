use super::{
    ByteSource, CatalogCursor, CatalogTableCell, CleanupMemory, NativeCatalogEvent, NativeUnknown,
    PropertyCell,
};

mod fields;

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    prior: &[PropertyCell],
    next_property: u32,
    table: &mut CatalogTableCell,
    memory: &CleanupMemory,
    emit: &mut impl FnMut(NativeCatalogEvent) -> Result<(), NativeUnknown>,
) -> Result<PropertyCell, NativeUnknown> {
    let id = reader.u32()?;
    if id >= next_property || prior.iter().any(|property| property.id == id) {
        return Err(reader.fail(u64::from(id)));
    }
    let field = fields::read(reader, memory)?;
    if reader.matches(field.name, b"id")? {
        table.record_id(id, field.logical, field.physical);
    }
    emit(NativeCatalogEvent::Property {
        table: table.id,
        id,
        name: field.name,
        logical: field.logical,
        physical: field.physical,
        default: field.default,
    })?;
    Ok(PropertyCell {
        id,
        mapped: false,
        column: u32::MAX,
    })
}
