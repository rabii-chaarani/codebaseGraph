use super::{ByteSource, CatalogCursor, NativeUnknown};

mod vector;
mod visibility;

pub(super) struct VersionCursor<'a, S: ByteSource + ?Sized> {
    reader: CatalogCursor<'a, S>,
    vectors: u64,
    insert: bool,
    deletion: u8,
    same: u64,
}

impl<'a, S: ByteSource + ?Sized> VersionCursor<'a, S> {
    pub(super) fn new(source: &'a S, start: u64, end: u64) -> Result<Self, NativeUnknown> {
        let mut reader = CatalogCursor::new(source, start, end)?;
        let vectors = if reader.flag()? { reader.u64()? } else { 0 };
        // An omitted vector has the same state as an inserted row without
        // a deletion. Initialize the cursor for that implicit visible tail.
        Ok(Self {
            reader,
            vectors,
            insert: true,
            deletion: 0,
            same: 0,
        })
    }
}
