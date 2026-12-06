use super::{ByteSource, CatalogCursor, NativeHeader43Facts, NativeUnknown, SelectedMap, Span};

mod column;

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    selected: Option<SelectedMap>,
    header: NativeHeader43Facts,
) -> Result<([Span; 5], u64), NativeUnknown> {
    let columns = reader.u64()?;
    let mut spans = [Span::default(); 5];
    let mut rows = 0;
    for column in 0..columns {
        let field =
            selected.and_then(|map| map.columns.iter().position(|&id| u64::from(id) == column));
        let (span, count) = column::read(reader, field, header)?;
        rows = count;
        if let Some(map) = selected {
            for (slot, id) in map.columns.into_iter().enumerate() {
                if u64::from(id) == column {
                    spans[slot] = span;
                }
            }
        }
    }
    Ok((spans, rows))
}
