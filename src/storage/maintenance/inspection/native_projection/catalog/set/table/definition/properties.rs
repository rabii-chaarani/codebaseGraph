use super::{
    ByteSource, CatalogCursor, CatalogTableCell, CleanupMemory, NativeCatalogEvent, NativeUnknown,
};
use crate::storage::maintenance::inspection::native_projection::PROFILE_PROPERTIES;

mod definition;
mod limits;
mod mapping;

#[derive(Clone, Copy, Default)]
struct PropertyCell {
    id: u32,
    mapped: bool,
    column: u32,
}

pub(in crate::storage::maintenance::inspection::native_projection::catalog) const SCRATCH_BYTES:
    usize = std::mem::size_of::<[PropertyCell; PROFILE_PROPERTIES]>();

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    table: &mut CatalogTableCell,
    memory: &CleanupMemory,
    emit: &mut impl super::super::super::CatalogSink,
) -> Result<(), NativeUnknown> {
    let limits = limits::read(reader, memory)?;
    let mut cells = [PropertyCell::default(); PROFILE_PROPERTIES];
    for ordinal in 0..limits.definitions {
        cells[ordinal] = definition::trace(
            reader,
            &cells[..ordinal],
            limits.next_property,
            table,
            memory,
            emit,
        )?;
    }
    mapping::trace(
        reader,
        &mut cells[..limits.definitions],
        limits.next_column,
        table.id,
        emit,
    )?;
    table.generated_string_id &= cells[..limits.definitions]
        .iter()
        .any(|cell| (cell.id, cell.column) == (0, 0));
    Ok(())
}
