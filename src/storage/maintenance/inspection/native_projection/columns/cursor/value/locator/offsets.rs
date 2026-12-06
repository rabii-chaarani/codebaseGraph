use super::{scalar, ByteSource, CatalogCursor, NativeDataScratch, NativeUnknown, StringSegment};

pub(super) fn read<S: ByteSource + ?Sized>(
    reader: &CatalogCursor<'_, S>,
    scratch: &mut NativeDataScratch,
    segment: StringSegment,
    ordinal: u64,
) -> Result<(u64, u64), NativeUnknown> {
    let index = scalar(reader.source, scratch, segment.index, 32, ordinal)?;
    if index >= segment.offsets.values {
        return Err(reader.fail(115));
    }
    let start = scalar(reader.source, scratch, segment.offsets, 64, index)?;
    let end = if index + 1 < segment.offsets.values {
        scalar(reader.source, scratch, segment.offsets, 64, index + 1)?
    } else {
        segment.data.values
    };
    if start > end || end > segment.data.values {
        return Err(reader.fail(116));
    }
    Ok((start, end))
}
