use super::{table, ByteSource, Catalog, LegacyIssue};
use crate::storage::maintenance::inspection::native_projection::NativeDefaultFacts;
use crate::storage::maintenance::legacy::association::catalog::schema;
use crate::storage::maintenance::legacy::association::{raw_equal, Span};

mod default;

pub(super) fn record(
    catalog: &mut Catalog,
    source: &dyn ByteSource,
    id: u64,
    property: u32,
    name: Span,
    types: (u8, u8),
    default: NativeDefaultFacts,
) -> Result<(), LegacyIssue> {
    let index = table::index(catalog, id)?;
    let property = property as usize;
    let (expected, logical, physical) = schema::property(index, property)?;
    let cell = &mut catalog.cells[index];
    if cell.properties & (1 << property) != 0
        || !raw_equal(source, name, expected)?
        || types != (logical, physical)
    {
        return Err(LegacyIssue::Unknown);
    }
    default::check(source, index, property, default)?;
    cell.properties |= 1 << property;
    Ok(())
}
