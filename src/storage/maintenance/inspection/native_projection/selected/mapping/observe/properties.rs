use super::{ByteSource, CatalogCursor, NativeUnknown, SelectedMap};
use crate::storage::maintenance::inspection::validation;

pub(super) fn bind<S: ByteSource + ?Sized>(
    matcher: &CatalogCursor<'_, S>,
    maps: &mut [SelectedMap; 4],
    table: u64,
    id: u32,
    name: validation::Span,
    datatype: (u8, u8),
) -> Result<(), NativeUnknown> {
    let Some(map) = maps.iter_mut().find(|map| map.table == table) else {
        return Ok(());
    };
    for (slot, expected) in map.kind.fields().into_iter().enumerate() {
        if matcher.matches(name, expected)? {
            let required = if slot == 4 { (60, 21) } else { (50, 20) };
            if datatype != required || map.properties[slot] != u32::MAX {
                return Err(NativeUnknown::UnsupportedLayout);
            }
            map.properties[slot] = id;
        }
    }
    Ok(())
}
