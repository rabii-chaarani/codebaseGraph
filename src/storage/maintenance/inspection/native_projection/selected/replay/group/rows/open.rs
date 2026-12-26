use super::{ByteSource, CatalogCursor, NativeUnknown, Rows};
use {
    crate::storage::maintenance::inspection::native_projection::ColumnCursor,
    crate::storage::maintenance::inspection::native_projection::VersionCursor,
};

pub(super) struct Cursors<'a, S: ByteSource + ?Sized> {
    pub(super) columns: [Option<ColumnCursor<'a, S>>; 5],
    pub(super) versions: VersionCursor<'a, S>,
}

pub(super) fn cursors<'a, S: ByteSource + ?Sized>(
    reader: &CatalogCursor<'_, S>,
    source: &'a S,
    frame: &Rows,
) -> Result<Cursors<'a, S>, NativeUnknown> {
    if frame.spans.iter().any(|span| span.start == span.end) {
        return Err(reader.fail(118));
    }
    let mut columns = std::array::from_fn(|_| None);
    for (slot, span) in columns.iter_mut().zip(frame.spans) {
        *slot = Some(ColumnCursor::new(source, span)?);
    }
    let versions = VersionCursor::new(source, frame.versions.start, frame.versions.end)?;
    Ok(Cursors { columns, versions })
}
