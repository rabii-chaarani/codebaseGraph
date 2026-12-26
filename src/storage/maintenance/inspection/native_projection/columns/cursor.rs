use super::super::{ByteSource, CatalogCursor, NativeUnknown};
use super::segment::StringSegment;
use crate::storage::maintenance::inspection::validation::Span;

mod positioned;
mod value;

pub(in super::super) struct ColumnCursor<'a, S: ByteSource + ?Sized> {
    reader: CatalogCursor<'a, S>,
    remaining: u64,
    end_row: u64,
    start_row: u64,
    current: Option<StringSegment>,
}

impl<'a, S: ByteSource + ?Sized> ColumnCursor<'a, S> {
    pub(in super::super) fn new(source: &'a S, span: Span) -> Result<Self, NativeUnknown> {
        let mut reader = CatalogCursor::new(source, span.start, span.end)?;
        // Start with an empty row interval. The first lookup opens a
        // segment from the already framed column span.
        reader.flag()?;
        let remaining = reader.u64()?;
        Ok(Self {
            reader,
            remaining,
            end_row: 0,
            start_row: 0,
            current: None,
        })
    }
}
