use super::super::super::{NativeHeader43Facts, NativePageRange};
use super::{NativeUnknown, StringSegment};

pub(in super::super::super) fn check_selected_segment_ranges(
    segment: StringSegment,
    header: NativeHeader43Facts,
) -> Result<(), NativeUnknown> {
    for metadata in [
        Some(segment.parent),
        segment.null,
        Some(segment.index),
        Some(segment.offsets),
        Some(segment.data),
    ]
    .into_iter()
    .flatten()
    {
        if metadata.pages == 0 {
            continue;
        }
        let start = u64::from(metadata.page);
        let end = start + u64::from(metadata.pages);
        if start == 0
            || overlaps(start, end, header.catalog)
            || overlaps(start, end, header.metadata)
        {
            return Err(NativeUnknown::InvalidRange);
        }
    }
    Ok(())
}

fn overlaps(start: u64, end: u64, range: NativePageRange) -> bool {
    let other = u64::from(range.start);
    start < other + u64::from(range.count) && other < end
}
