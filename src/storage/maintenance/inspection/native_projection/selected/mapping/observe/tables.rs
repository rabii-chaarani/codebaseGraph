use super::{ByteSource, CatalogCursor, NativeUnknown, SelectedMap};
use crate::storage::maintenance::inspection::validation::Span;

pub(super) fn bind<S: ByteSource + ?Sized>(
    matcher: &CatalogCursor<'_, S>,
    maps: &mut [SelectedMap; 4],
    id: u64,
    name: Span,
) -> Result<(), NativeUnknown> {
    let names: [&[u8]; 4] = [b"Repository", b"SourceRoot", b"File", b"Contains"];
    for (map, expected) in maps.iter_mut().zip(names) {
        if matcher.matches(name, expected)? {
            if map.table != u64::MAX {
                return Err(NativeUnknown::UnsupportedLayout);
            }
            map.table = id;
        }
    }
    Ok(())
}
