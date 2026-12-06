use super::{table, Catalog, LegacyIssue};
use crate::storage::maintenance::legacy::association::catalog::schema::NODE_TABLES;

pub(super) fn column(
    catalog: &mut Catalog,
    id: u64,
    property: u32,
    column: u32,
) -> Result<(), LegacyIssue> {
    let index = table::index(catalog, id)?;
    let cell = &mut catalog.cells[index];
    if property.checked_add(u32::from(index >= NODE_TABLES)) != Some(column)
        || property >= 18
        || cell.columns & (1 << property) != 0
    {
        return Err(LegacyIssue::Unknown);
    }
    cell.columns |= 1 << property;
    Ok(())
}

pub(super) fn group(
    catalog: &mut Catalog,
    id: u64,
    layout: (u8, u8, u8),
) -> Result<(), LegacyIssue> {
    let index = table::index(catalog, id)?;
    let cell = &mut catalog.cells[index];
    if index < NODE_TABLES || cell.group || layout != (0, 0, 2) {
        return Err(LegacyIssue::Unknown);
    }
    cell.group = true;
    Ok(())
}
