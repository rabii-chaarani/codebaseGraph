use super::capture::state::{Catalog, TABLES};
use super::schema::{endpoints::ENDPOINTS, property_count, NODE_TABLES};
use super::LegacyIssue;

mod endpoints;

pub(super) fn complete(catalog: &Catalog, tables: u64, nodes: u64) -> Result<(), LegacyIssue> {
    if tables != TABLES as u64
        || nodes != NODE_TABLES as u64
        || catalog.endpoint_count != ENDPOINTS.len()
    {
        return Err(LegacyIssue::Unknown);
    }
    for (index, cell) in catalog.cells.iter().enumerate() {
        let mask = (1 << property_count(index)) - 1;
        if !cell.seen
            || cell.properties != mask
            || cell.columns != mask
            || cell.group != (index >= NODE_TABLES)
        {
            return Err(LegacyIssue::Unknown);
        }
    }
    endpoints::check(catalog)
}
