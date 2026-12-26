use super::super::ByteSource;
use super::state::Catalog;
use super::LegacyIssue;
use crate::storage::maintenance::inspection::native_projection::NativeCatalogEvent;

mod entries;
mod layout;
mod observed;
mod properties;
mod property;
mod table;

pub(in super::super) fn record(
    catalog: &mut Catalog,
    source: &dyn ByteSource,
    event: NativeCatalogEvent,
) -> Result<(), LegacyIssue> {
    match event {
        event @ NativeCatalogEvent::Property { .. } => properties::record(catalog, source, event),
        event => observed::record(catalog, source, event),
    }
}
