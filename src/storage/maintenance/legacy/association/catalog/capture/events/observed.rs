use super::{layout, table, ByteSource, Catalog, LegacyIssue, NativeCatalogEvent};

mod relationship;

pub(super) fn record(
    catalog: &mut Catalog,
    source: &dyn ByteSource,
    event: NativeCatalogEvent,
) -> Result<(), LegacyIssue> {
    match event {
        NativeCatalogEvent::Table { id, name, node } => {
            table::record(catalog, source, id, name, node)
        }
        NativeCatalogEvent::Column {
            table,
            property,
            column,
        } => layout::column(catalog, table, property, column),
        event => relationship::record(catalog, event),
    }
}
