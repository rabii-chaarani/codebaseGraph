use super::property;
use super::{ByteSource, Catalog, LegacyIssue, NativeCatalogEvent};

pub(super) fn record(
    catalog: &mut Catalog,
    source: &dyn ByteSource,
    event: NativeCatalogEvent,
) -> Result<(), LegacyIssue> {
    let NativeCatalogEvent::Property {
        table,
        id,
        name,
        logical,
        physical,
        default,
    } = event
    else {
        return Err(LegacyIssue::Unknown);
    };
    property::record(
        catalog,
        source,
        table,
        id,
        name,
        (logical, physical),
        default,
    )
}
