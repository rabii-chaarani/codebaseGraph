use super::super::super::NativeCatalogEvent;
use super::{ByteSource, CatalogCursor, NativeUnknown, SelectedMap};

mod columns;
mod properties;
mod tables;

pub(super) fn event<S: ByteSource + ?Sized>(
    matcher: &CatalogCursor<'_, S>,
    maps: &mut [SelectedMap; 4],
    event: NativeCatalogEvent,
) -> Result<(), NativeUnknown> {
    match event {
        NativeCatalogEvent::Table {
            id,
            name,
            node: true,
        } => tables::bind(matcher, maps, id, name),
        NativeCatalogEvent::Property {
            table,
            id,
            name,
            logical,
            physical,
            ..
        } => properties::bind(matcher, maps, table, id, name, (logical, physical)),
        NativeCatalogEvent::Column {
            table,
            property,
            column,
        } => {
            columns::bind(maps, table, property, column);
            Ok(())
        }
        _ => Ok(()),
    }
}
