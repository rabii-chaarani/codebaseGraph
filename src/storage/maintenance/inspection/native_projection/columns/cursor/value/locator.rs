use super::super::{CatalogCursor, StringSegment};
use super::{ByteSource, NativeDataScratch, NativeStringLocator, NativeUnknown};
use {
    crate::storage::maintenance::inspection::native_projection::scalar,
    crate::storage::maintenance::inspection::native_projection::unsigned_bounds,
};

mod offsets;

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &CatalogCursor<'_, S>,
    scratch: &mut NativeDataScratch,
    segment: StringSegment,
    ordinal: u64,
) -> Result<Option<NativeStringLocator>, NativeUnknown> {
    if let Some(null) = segment.null {
        if scalar(reader.source, scratch, null, 1, ordinal)? != 0 {
            return Ok(None);
        }
    }
    let (start, end) = offsets::read(reader, scratch, segment, ordinal)?;
    let (min, max) = unsigned_bounds(segment.data, 8)?;
    Ok(Some(NativeStringLocator {
        source: 0,
        compression: segment.data.compression,
        bits: 8,
        reserved: [0; 5],
        page: segment.data.page,
        pages: segment.data.pages,
        values: segment.data.values,
        min,
        max,
        start,
        length: end - start,
    }))
}
