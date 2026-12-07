use super::{ByteSource, CatalogCursor, NativeHeader43Facts, NativeUnknown, Span};

mod segment;

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    field: Option<usize>,
    header: NativeHeader43Facts,
) -> Result<(Span, u64), NativeUnknown> {
    let start = reader.at;
    reader.flag()?;
    let count = reader.u64()?;
    let mut total = 0u64;
    for _ in 0..count {
        let values = segment::count_values(reader, field, header)?;
        total = total.checked_add(values).ok_or(NativeUnknown::Overflow)?;
    }
    Ok((
        Span {
            start,
            end: reader.at,
        },
        total,
    ))
}
