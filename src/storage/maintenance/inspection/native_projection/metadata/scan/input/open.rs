use super::super::super::super::{
    scan_native_header43, CleanupMemory, NativePageRange, INVALID_PAGE, PAGE_BYTES,
};
use super::{ByteSource, CatalogCursor, Frames, NativeUnknown, NodeTables};

impl<'a, S: ByteSource + ?Sized> Frames<'a, S> {
    pub(in crate::storage::maintenance::inspection::native_projection::metadata::scan) fn open(
        source: &'a S,
        memory: &CleanupMemory,
    ) -> Result<Self, NativeUnknown> {
        let nodes = NodeTables::read_catalog(source, memory)?;
        let header = scan_native_header43(source, memory)?;
        let mut reader = open_metadata(source, header.metadata)?;
        let start = reader.at;
        let tables = reader.u64()?;
        if tables != nodes.count as u64 {
            return Err(reader.fail(98));
        }
        Ok(Self {
            nodes,
            start,
            reader,
            tables,
            available: header.available_pages,
        })
    }
}

fn open_metadata<S: ByteSource + ?Sized>(
    source: &S,
    range: NativePageRange,
) -> Result<CatalogCursor<'_, S>, NativeUnknown> {
    if range.start == INVALID_PAGE {
        return Err(NativeUnknown::UnsupportedLayout);
    }
    let start = u64::from(range.start)
        .checked_mul(PAGE_BYTES)
        .ok_or(NativeUnknown::Overflow)?;
    let end = u64::from(range.count)
        .checked_mul(PAGE_BYTES)
        .and_then(|n| start.checked_add(n))
        .ok_or(NativeUnknown::Overflow)?;
    CatalogCursor::new(source, start, end)
}
