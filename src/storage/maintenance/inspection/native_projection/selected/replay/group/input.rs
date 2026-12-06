use super::{ByteSource, CatalogCursor, NativeHeader43Facts, NativeUnknown, SelectedMap};
use crate::storage::maintenance::inspection::validation::Span;

mod columns;

pub(super) struct Rows {
    pub(super) start: u64,
    pub(super) count: u64,
    pub(super) spans: [Span; 5],
    pub(super) versions: Span,
}

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    selected: Option<SelectedMap>,
    header: NativeHeader43Facts,
) -> Result<Option<Rows>, NativeUnknown> {
    reader.u64()?;
    reader.flag()?;
    if reader.byte()? != 0 {
        return Err(reader.fail(117));
    }
    if !reader.flag()? {
        return Ok(None);
    }
    let (spans, count) = columns::read(reader, selected, header)?;
    let start = reader.u64()?;
    let version_start = reader.at;
    reader.versions()?;
    Ok(Some(Rows {
        start,
        count,
        spans,
        versions: Span {
            start: version_start,
            end: reader.at,
        },
    }))
}
